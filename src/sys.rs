use crate::wrapper::{self, KStatOk, SYS_NMLN};
use crate::{
    from_raw_ptr, from_raw_ptr_str, from_raw_ptr_str_unsafe, from_raw_ptr_unsafe,
    from_str_to_raw_ptr_unsafe,
};
use anyhow::ensure;
use libc::{
    LGRP_CONTENT_ALL, LGRP_COOKIE_NONE, LGRP_MEM_SZ_FREE, LGRP_MEM_SZ_INSTALLED, LGRP_VIEW_OS,
};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{
    ffi::{CStr, CString},
    fs, mem, ptr,
};

pub type AnyResult<T> = anyhow::Result<T>;

#[derive(Debug)]
pub struct EveUser {
    pub name: String,
    pub shell: String,
}

#[derive(Debug)]
pub struct EveMemory {
    pub total: i64,
    pub free: i64,
    pub used: i64,
}

#[derive(Debug)]
pub struct EveUnixVer {
    pub hostname: String,
    pub kversion: String,
    pub arch: String,
}

#[derive(Debug)]
pub struct EveSwap {
    pub total: u64,
    pub free: u64,
    pub used: u64,
    pub nswaps: u32,
}

#[derive(Debug)]
pub struct EveCPUStat {
    pub used: u32,
    pub total: u32,
}

#[derive(Debug)]
pub struct EveSys {
    pub user: EveUser,
    pub memory: EveMemory,
    pub unix_ver: EveUnixVer,
    pub uptime: String,
    pub os_release: String,
    pub current_zone: String,
    pub cpu_brand: String,
    pub loadavg: [f64; 3],
    pub dns: Vec<String>,
    pub swap: EveSwap,
    pub cpu_stat: EveCPUStat,
    pub nthreads: u64,
    pub term_size: (u16, u16),
}

impl EveSys {
    pub fn new() -> Self {
        Self {
            user: EveUser {
                // According to useradd(1) traditionally it's 8 characters,
                // however, there are some workarounds.
                name: String::with_capacity(255),
                shell: String::with_capacity(1024),
            },
            memory: EveMemory {
                total: 0,
                free: 0,
                used: 0,
            },
            unix_ver: EveUnixVer {
                // Size is equal to _SYS_NMLN
                hostname: String::with_capacity(257),
                kversion: String::with_capacity(257),
                arch: String::with_capacity(257),
            },
            os_release: String::new(),
            current_zone: String::new(),
            cpu_brand: String::new(),
            uptime: String::new(),
            loadavg: [0.0; 3],
            dns: Vec::new(),
            swap: EveSwap {
                total: 0,
                free: 0,
                used: 0,
                nswaps: 0,
            },
            cpu_stat: EveCPUStat { used: 0, total: 0 },
            nthreads: 0,
            term_size: (0, 0),
        }
    }

    pub fn get_user_info(&mut self) -> AnyResult<()> {
        let pwd = unsafe { libc::getpwuid(libc::getuid()) };
        ensure!(!pwd.is_null(), "getpwuid() returned NULL");

        self.user.name = from_raw_ptr!((*pwd).pw_name);
        self.user.shell = from_raw_ptr!((*pwd).pw_shell);

        Ok(())
    }

    pub fn get_host_info(&mut self) -> AnyResult<()> {
        let mut uts_name = libc::utsname {
            sysname: [0; SYS_NMLN],
            nodename: [0; SYS_NMLN],
            release: [0; SYS_NMLN],
            version: [0; SYS_NMLN],
            machine: [0; SYS_NMLN]
        };
        ensure!(
            unsafe { libc::uname(&mut uts_name) } != -1,
            "uname() returned -1"
        );

        self.unix_ver.hostname = from_raw_ptr!(uts_name.nodename.as_ptr());
        self.unix_ver.kversion = from_raw_ptr!(uts_name.version.as_ptr());
        self.unix_ver.arch = from_raw_ptr!(uts_name.machine.as_ptr());
        Ok(())
    }

    pub fn get_os_version(&mut self) -> AnyResult<()> {
        let release = fs::read_to_string("/etc/os-release")?;
        for e in release.lines() {
            if e.starts_with("PRETTY_NAME=") {
                let release = e.split_once('=').unwrap().1.trim_matches('"');
                self.os_release = if let Some(release) = release.rsplit_once(' ') {
                    release.0
                } else {
                    release
                }
                .to_string();

                break;
            }
        }

        Ok(())
    }

    pub fn get_memory_usage(&mut self) -> AnyResult<()> {
        let lgrp_cookie = unsafe { libc::lgrp_init(LGRP_VIEW_OS) };
        ensure!(
            lgrp_cookie != LGRP_COOKIE_NONE,
            "lgrp_init() cannot initialize cookie"
        );
        let lgrp_nums = unsafe { libc::lgrp_nlgrps(lgrp_cookie) };
        ensure!(lgrp_nums != -1, "lgrp_nlgrps() return -1");

        for i in 0..=lgrp_nums {
            let lgrp_mem_total_sz = unsafe {
                libc::lgrp_mem_size(lgrp_cookie, i, LGRP_MEM_SZ_INSTALLED, LGRP_CONTENT_ALL)
            };
            let lgrp_mem_free_sz =
                unsafe { libc::lgrp_mem_size(lgrp_cookie, i, LGRP_MEM_SZ_FREE, LGRP_CONTENT_ALL) };

            if lgrp_mem_total_sz == -1 || lgrp_mem_free_sz == -1 {
                continue;
            }

            self.memory.free = lgrp_mem_free_sz;
            self.memory.total = lgrp_mem_total_sz;
            self.memory.used = lgrp_mem_total_sz - lgrp_mem_free_sz;
        }

        unsafe { libc::lgrp_fini(cookie) };
        Ok(())
    }

    pub fn get_current_zone(&mut self) -> AnyResult<()> {
        let zone_id = unsafe { wrapper::getzoneid() };
        let mut zone_name: [libc::c_char; 1024] = unsafe { std::mem::zeroed() };

        ensure!(
            unsafe { wrapper::getzonenamebyid(zone_id, zone_name.as_mut_ptr(), 1024) } != -1,
            "getzonenamebyid() returned -1"
        );

        // Convert the char array and store it, so we need to perform
        // an allocation as Rust uses UTF-8 character encoding.
        Ok(self.current_zone = from_raw_ptr!(zone_name.as_ptr()))
    }

    fn get_kstat_from_module(
        &self,
        ks_mod: &str,
        ks_name: &str,
        data_type: u8,
        key: &str,
    ) -> AnyResult<KStatOk> {
        // SAFETY: kstat_open() initializes kernel statistics library
        // and returns a handle to that.
        let kc = unsafe { wrapper::kstat_open() };
        ensure!(
            !kc.is_null(),
            "kstat_open() cannot initialize kernel statistics library"
        );
        // SAFETY: If kc isn't NULL, then the handle will always return
        // a chain.
        let mut kp = unsafe { (*kc).kc_chain };

        while !kp.is_null() {
            let __ks_name = from_raw_ptr_str!((*kp).ks_name.as_ptr());
            let __ks_mod = from_raw_ptr_str!((*kp).ks_module.as_ptr());
            if __ks_mod == ks_mod && __ks_name == ks_name {
                ensure!(
                    unsafe {
                        wrapper::kstat_read(kc, kp, ptr::null_mut() as *mut libc::c_void) > 0
                    },
                    "kstat_read() cannot read kernel statistics"
                );
                // SAFETY: Looks inside the linked list and extracts
                // required values from it. kstat_named_t holds named
                // data structure, that is used as key/value.
                unsafe {
                    if (*kp).ks_type == wrapper::KSTAT_TYPE_NAMED {
                        let mut n = (*kp).ks_ndata as u32;
                        let mut knp = (*kp).ks_data as *mut wrapper::kstat_named_t;
                        // This is just a safe-guard. It's not clear whether ks_data guaranteed
                        // to have valid data or not.
                        ensure!(
                            !knp.is_null(),
                            "cannot cast to kstat_named_t, as ks_data member is null."
                        );

                        while n > 0 {
                            if (*knp).data_type == data_type {
                                let vkey = from_raw_ptr_str_unsafe!((*knp).name.as_ptr());
                                if vkey == key {
                                    // data_type already returns an u8, so just reuse
                                    // it here.
                                    return match data_type {
                                        wrapper::KSTAT_DATA_CHAR => {
                                            Ok(KStatOk::Char((*knp).value.c))
                                        }
                                        wrapper::KSTAT_DATA_INT32 => {
                                            Ok(KStatOk::I32((*knp).value.i32_0))
                                        }
                                        wrapper::KSTAT_DATA_UINT32 => {
                                            Ok(KStatOk::U32((*knp).value.ui32))
                                        }
                                        wrapper::KSTAT_DATA_INT64 => {
                                            Ok(KStatOk::I64((*knp).value.i64_0))
                                        }
                                        wrapper::KSTAT_DATA_UINT64 => {
                                            Ok(KStatOk::U64((*knp).value.ui64))
                                        }
                                        wrapper::KSTAT_DATA_STRING => Ok(KStatOk::String(
                                            from_raw_ptr_unsafe!((*knp).value.str_0.addr.ptr),
                                        )),
                                        _ => panic!("invalid data type was provided"),
                                    };
                                }
                            }
                            n -= 1;
                            knp = knp.offset(1);
                        }
                    }
                }
            } // __ks_mod, __ks_name
            kp = unsafe { (*kp).ks_next };
        }

        Ok(KStatOk::None)
    }

    pub fn get_cpu_brand(&mut self) -> AnyResult<()> {
        let brand = self.get_kstat_from_module(
            "cpu_info",
            "cpu_info1",
            wrapper::KSTAT_DATA_STRING,
            "brand",
        )?;

        // Associated type has always the same type as the original data
        // structure follows, so handling else case is unnecessary.
        if let KStatOk::String(mut cpu_brand) = brand {
            const UNUSED_CHARS: [&str; 11] = [
                "(R)",
                "(r)",
                "(TM)",
                "(tm)",
                "Processor",
                "Dual-Core",
                "Quad-Core",
                "Six-Core",
                "Hexa-Core",
                "Eight-Core",
                "Octa-Core",
            ];

            // For small number of characters where from > to, replace(...)
            // is generally fast, in release builds but always requires cloning
            // the string.
            UNUSED_CHARS
                .iter()
                .for_each(|e| cpu_brand = cpu_brand.replace(e, ""));

            // Remove any additional information
            cpu_brand = match cpu_brand.find('(') {
                Some(pos) => cpu_brand.split_at(pos).0.trim().to_string(),
                None => cpu_brand,
            };
            let ncores = self.get_kstat_from_module(
                "unix",
                "system_misc",
                wrapper::KSTAT_DATA_UINT32,
                "ncpus",
            )?;
            if let KStatOk::U32(ncpu_cores) = ncores {
                self.cpu_brand = format!(
                    "{} ({})",
                    cpu_brand.split_once('@').unwrap_or((&cpu_brand, "")).0,
                    ncpu_cores
                );
            }
        }
        Ok(())
    }

    pub fn get_system_uptime(&mut self) -> AnyResult<()> {
        let uptime = self.get_kstat_from_module(
            "unix",
            "system_misc",
            wrapper::KSTAT_DATA_UINT32,
            "boot_time",
        )?;

        if let KStatOk::U32(value) = uptime {
            let start = SystemTime::now();
            let current_epoch = start.duration_since(UNIX_EPOCH)?.as_secs();
            let diff = current_epoch - value as u64;

            let secs = diff % 86400 % 3600 % 60;
            let mins = diff % 86400 % 3600 / 60;
            let hours = diff % 86400 / 3600;
            let days = diff / 86400;

            if days > 0 {
                self.uptime = format!("{}d, {}h, {}m, {}s", days, hours, mins, secs);
            } else if days == 0 && hours > 0 {
                self.uptime = format!("{}h, {}m, {}s", hours, mins, secs);
            } else if days == 0 && hours == 0 && mins > 0 {
                self.uptime = format!("{}m, {}s", mins, secs);
            } else {
                self.uptime = format!("{}s", secs);
            }
        }
        Ok(())
    }

    pub fn get_system_loadavg(&mut self) -> AnyResult<()> {
        let mut loadavg = [0.0f64; 3];
        ensure!(
            unsafe { libc::getloadavg(loadavg.as_mut_ptr(), 3) } > 0,
            "getloadavg() returned -1"
        );
        Ok(self.loadavg = loadavg)
    }

    pub fn get_system_dns(&mut self) -> AnyResult<()> {
        let data = fs::read_to_string("/etc/resolv.conf")?;

        for dns in data.lines() {
            let dns = dns.trim_start_matches("nameserver").trim_start();
            self.dns.push(dns.to_string());
        }

        Ok(())
    }

    pub fn get_swap_usage(&mut self) -> AnyResult<()> {
        let nswaps = unsafe { wrapper::swapctl(wrapper::SC_GETNSWP, ptr::null_mut()) } as usize;
        ensure!(nswaps > 0, "wrapper::swapctl() returned {}", nswaps);

        const MAXSWAP_PATH: usize = 80;
        let len = nswaps
            .wrapping_mul(mem::size_of::<wrapper::swapent>())
            .wrapping_add(mem::size_of::<wrapper::swaptable>());

        let ptr = unsafe { libc::malloc(len) } as *mut wrapper::swaptbl_t;
        ensure!(!ptr.is_null(), "libc::malloc() cannot allocate memory");

        // Allocating the path size, where swap device is located is necessary
        // (even they're not being read/write anywhere in here).
        let strtab = unsafe { libc::malloc((nswaps + 1) * 80 as usize) as *mut libc::c_char };
        ensure!(!strtab.is_null(), "libc::malloc() cannot allocate memory");
        for i in 0..=nswaps {
            let ref_ptr =
                unsafe { (*ptr).swt_ent.as_ptr().add(i as usize) as *mut wrapper::swapent };
            unsafe { (*ref_ptr).ste_path = strtab.add((i * MAXSWAP_PATH) as usize) };
        }

        unsafe { (*ptr).swt_n = nswaps as i32 + 1 };
        let ret = unsafe { wrapper::swapctl(wrapper::SC_LIST, ptr as *mut libc::c_void) };
        ensure!(ret > 0, "wrapper::swapctl() returned {}", ret);

        let page_size = unsafe { libc::getpagesize() };
        for i in 0..nswaps {
            let swap_total = unsafe {
                (*((*ptr).swt_ent).as_ptr().add(i as usize)).ste_pages * page_size as i64
            } as u64;
            if swap_total > 0 {
                self.swap.total += swap_total;
            }
            let ste_free =
                unsafe { (*((*ptr).swt_ent).as_ptr().add(i as usize)).ste_free * page_size as i64 }
                    as u64;
            self.swap.used += self.swap.total - ste_free;

            if self.swap.total > 0 && self.swap.used > 0 {
                self.swap.free += self.swap.total - self.swap.used;
            }
        }

        Ok(self.swap.nswaps = nswaps as u32)
    }

    // This shows the raw values
    pub fn get_cpu_stat(&mut self) -> AnyResult<()> {
        let kc = unsafe { wrapper::kstat_open() };
        ensure!(!kc.is_null(), "kstat_open() returned NULL");

        let mut i = 0i32;
        loop {
            // name:   heap, nthreads
            let ks = unsafe {
                wrapper::kstat_lookup(
                    kc,
                    b"cpu_stat\0" as *const u8 as *const libc::c_char,
                    i,
                    ptr::null(),
                )
            };
            let mut cpu_stat = wrapper::cpu_stat_t::default();
            if ks.is_null() {
                break;
            }
            let ks_read = unsafe {
                wrapper::kstat_read(
                    kc,
                    ks,
                    &mut cpu_stat as *mut wrapper::cpu_stat_t as *mut libc::c_void,
                )
            };
            if ks_read < 0 {
                break;
            }
            self.cpu_stat.used = cpu_stat.cpu_sysinfo.cpu[wrapper::CPU_USER]
                + cpu_stat.cpu_sysinfo.cpu[wrapper::CPU_KERNEL];
            self.cpu_stat.total = cpu_stat.cpu_sysinfo.cpu[wrapper::CPU_IDLE]
                + cpu_stat.cpu_sysinfo.cpu[wrapper::CPU_WAIT];

            // To avoid infinite loop
            match i.checked_add(1) {
                Some(v) => i += v,
                None => panic!("possibly an infinite loop: index overflowed"),
            }
        }

        unsafe { wrapper::kstat_close(kc) };
        Ok(())
    }

    pub fn get_current_nthreads(&mut self) -> AnyResult<()> {
        let nthreads =
            self.get_kstat_from_module("cpu", "sys", wrapper::KSTAT_DATA_UINT64, "nthreads")?;
        if let KStatOk::U64(nthreads) = nthreads {
            self.nthreads = nthreads;
        }

        Ok(())
    }

    pub fn get_terminal_size(&mut self) -> AnyResult<()> {
        let mut winsize = libc::winsize {
            ws_row: 0,
            ws_col: 0,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        let fd = unsafe {
            libc::open(
                from_str_to_raw_ptr_unsafe!("/dev/tty"),
                libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC,
            )
        };
        ensure!(fd != -1, "/dev/tty fd is -1");
        ensure!(
            unsafe { libc::ioctl(fd, libc::TIOCGWINSZ, &mut winsize) } != -1,
            "ioctl() failed, returned -1"
        );

        unsafe { libc::close(fd) };
        Ok(self.term_size = (winsize.ws_row, winsize.ws_col))
    }
}
