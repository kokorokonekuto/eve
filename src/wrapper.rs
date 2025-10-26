#![allow(non_camel_case_types, unused)]

// Raw extern functions from libc
unsafe extern "C" {
    // NOTE: For 64-bit systems, getzoneid() returns a int,
    // where in 32-bit systems it's a long. Same applied in
    // id argument in getzonenamebyid().
    pub fn getzoneid() -> libc::c_int;
    pub fn getzonenamebyid(
        id: libc::c_int,
        buf: *mut libc::c_char,
        buflen: libc::size_t,
    ) -> libc::ssize_t;

    pub fn kstat_open() -> *mut kstat_ctl;
    pub fn kstat_close(kc: *mut kstat_ctl) -> libc::c_int;
    pub fn kstat_read(kc: *mut kstat_ctl, ksp: *mut kstat, buf: *mut libc::c_void) -> libc::c_int;
    pub fn kstat_lookup(
        kc: *mut kstat_ctl,
        ks_module: *const libc::c_char,
        ks_instance: libc::c_int,
        ks_name: *const libc::c_char,
    ) -> *mut kstat_t;
    pub fn swapctl(cmd: libc::c_int, arg: *mut libc::c_void) -> libc::c_int;
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct swapent {
    pub ste_path: *mut libc::c_char,
    pub ste_start: libc::c_long,
    pub ste_length: libc::c_long,
    pub ste_pages: libc::c_long,
    pub ste_free: libc::c_long,
    pub ste_flags: libc::c_int,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct swaptable {
    pub swt_n: libc::c_int,
    pub swt_ent: [swapent; 1],
}

// Utility type, and isn't related to library functions.
pub enum KStatOk {
    Char([libc::c_char; 16]),
    I32(i32),
    U32(u32),
    I64(i64),
    U64(u64),
    String(String),
    None,
}

pub const KSTAT_DATA_CHAR: libc::c_uchar = 0;
pub const KSTAT_DATA_INT32: libc::c_uchar = 1;
pub const KSTAT_DATA_UINT32: libc::c_uchar = 2;
pub const KSTAT_DATA_INT64: libc::c_uchar = 3;
pub const KSTAT_DATA_UINT64: libc::c_uchar = 4;
pub const KSTAT_DATA_STRING: libc::c_uchar = 9;

pub const KSTAT_TYPE_NAMED: libc::c_uchar = 1; /* name/value pair */

// swapctl
pub const SC_ADD: libc::c_int = 1;
pub const SC_LIST: libc::c_int = 2;
pub const SC_REMOVE: libc::c_int = 3;
pub const SC_GETNSWP: libc::c_int = 4;

// Size of utsname elements.
pub const SYS_NMLN: usize = 257;

#[derive(Copy, Clone)]
#[repr(C)]
// TODO: Add comment
pub struct kstat {
    ks_crtime: libc::c_longlong,          // creation time (from gethrtime())
    pub ks_next: *mut kstat,              // kstat chain linkage
    pub ks_kid: libc::c_int,              // unique kstat ID
    pub ks_module: [libc::c_char; 31],    // provider module name
    ks_resv: libc::c_uchar,               // reserved, current just padding
    ks_instance: libc::c_int,             // provider module's instance
    pub ks_name: [libc::c_char; 31],      // kstat name
    pub ks_type: libc::c_uchar,           // kstat data type
    ks_class: [libc::c_char; 31],         // kstat class
    ks_flags: libc::c_uchar,              // kstat flags
    pub ks_data: *mut libc::c_void,       // kstat type-specific data
    pub ks_ndata: libc::c_uint,           // # of type-specific data records
    ks_data_size: libc::size_t,           // total size of the kstat data section
    ks_snaptime: libc::c_longlong,        // time of last data snapshot

    // As they're unused, it's fine if they're just NULL pointers. We just need
    // a struct with proper size.
    ks_update: Option<unsafe extern "C" fn(*mut kstat, libc::c_int) -> libc::c_int>,
    ks_private: *mut libc::c_void,
    ks_snapshot: Option<unsafe extern "C" fn(*mut kstat, *mut libc::c_void, libc::c_int) -> libc::c_int>,
    ks_lock: *mut libc::c_void,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct kstat_ctl {
    kc_chain_id: libc::c_int,
    pub kc_chain: *mut kstat,
    kc_kd: libc::c_int,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct kstat_named {
    pub name: [libc::c_char; 31],
    pub data_type: libc::c_uchar,
    pub value: union_kstat_named,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union union_kstat_named {
    pub c: [libc::c_char; 16],
    pub str_0: str_ptr,
    pub i32_0: libc::c_int,
    pub ui32: libc::c_uint,
    pub i64_0: libc::c_longlong,
    pub ui64: libc::c_ulonglong,
    pub l: libc::c_int,
    pub ul: libc::c_uint,
    pub ll: libc::c_longlong,
    pub ull: libc::c_ulonglong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct str_ptr {
    pub addr: addr_ptr,
    len: libc::c_uint,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union addr_ptr {
    pub ptr: *mut libc::c_char,
}

#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct cpu_stat {
    __cpu_stat_lock: [libc::c_uint; 2], /* 32-bit kstat compat. */
    pub cpu_sysinfo: cpu_sysinfo,
    cpu_syswait: cpu_syswait,
    cpu_vminfo: cpu_vminfo,
}

pub const CPU_IDLE: libc::size_t = 0;
pub const CPU_USER: libc::size_t = 1;
pub const CPU_KERNEL: libc::size_t = 2;
pub const CPU_WAIT: libc::size_t = 3;
pub const CPU_STATES: libc::size_t = 4;

pub const W_IO: libc::size_t = 0;
pub const W_SWAP: libc::size_t = 1;
pub const W_PIO: libc::size_t = 2;
pub const W_STATES: libc::size_t = 3;

/// Directly ported from the C header.
/// kstat library will set values for each members in the structure,
/// thus keeping it.
/// Dummy structure for cpu_stat
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct cpu_sysinfo {
    pub cpu: [libc::c_uint; CPU_STATES], // CPU utilization			
    wait: [libc::c_uint; W_STATES],      // CPU wait time breakdown		
    /*
     * The two stats lwrite and bwrite are used by sar(1) to
     * generate the write cache hit percentage (%wcache value).
     *
     * The value is calculated as follows (unless lwrite < 0.5 and
     * then %wcache is coded to 100%):
     *
     *	(lwrite - bwrite)/lwrite * 100.0
     *
     * This calculation assumes that when a physical write occurs
     * (bwrite incremented), that a logical write (lwrite
     * incremented) has also occured. Note that a logical write
     * (lwrite incremented) my occur on its own.
     *
     * Similar for lread/bread and %rcache.
     */
    bread: libc::c_uint,          // physical block reads
    bwrite: libc::c_uint,         // physical block writes (sync+async)
    lread: libc::c_uint,          // logical block reads
    lwrite: libc::c_uint,         // logical block writes
    phread: libc::c_uint,         // raw I/O reads
    phwrite: libc::c_uint,
    pswitch: libc::c_uint,        // context switches
    trap: libc::c_uint,           // traps
    intr: libc::c_uint,           // device interrupts
    syscall: libc::c_uint,        // system calls
    sysread: libc::c_uint,        // read() + readv() system calls
    syswrite: libc::c_uint,       // write() + writev() system calls
    sysfork: libc::c_uint,        // forks
    sysvfork: libc::c_uint,       // vforks
    sysexec: libc::c_uint,        // execs
    readch: libc::c_uint,         // bytes read by rdwr()
    writech: libc::c_uint,        // bytes written by rdwr()
    rcvint: libc::c_uint,         // XXX: UNUSED
    xmtint: libc::c_uint,         // XXX: UNUSED
    mdmint: libc::c_uint,         // XXX: UNUSED
    rawch: libc::c_uint,          // terminal input characters
    canch: libc::c_uint,          // chars handled in canonical mode
    outch: libc::c_uint,          // terminal output characters
    msg: libc::c_uint,            // msg count (msgrcv()+msgsnd() calls)
    sema: libc::c_uint,           // semaphore ops count (semop() calls)
    namei: libc::c_uint,          // pathname lookups
    ufsiget: libc::c_uint,        // ufs_iget() calls
    ufsdirblk: libc::c_uint,      // directory blocks read
    ufsipage: libc::c_uint,       // inodes taken with attached pages
    ufsinopage: libc::c_uint,     // inodes taked with no attached pages
    inodeovf: libc::c_uint,       // inode table overflows
    fileovf: libc::c_uint,        // file table overflows
    procovf: libc::c_uint,        // proc table overflows
    intrthread: libc::c_uint,     // interrupts as threads (below clock)
    intrblk: libc::c_uint,        // intrs blkd/prempted/released (swtch)
    idlethread: libc::c_uint,     // times idle thread scheduled
    inv_swtch: libc::c_uint,      // involuntary context switches
    nthreads: libc::c_uint,       // thread_create()s
    cpumigrate: libc::c_uint,     // cpu migrations by threads
    xcalls: libc::c_uint,         // xcalls to other cpus
    mutex_adenters: libc::c_uint, // failed mutex enters (adaptive)
    rw_rdfails: libc::c_uint,     // rw reader failures
    rw_wrfails: libc::c_uint,     // rw writer failures
    modload: libc::c_uint,        // times loadable module loaded
    modunload: libc::c_uint,      // times loadable module unloaded
    bawrite: libc::c_uint,        // physical block writes (async)
    // Following are gathered only under #ifdef STATISTICS in source
    rw_enters: libc::c_uint,   // tries to acquire rw lock
    win_uo_cnt: libc::c_uint,  // reg window user overflows
    win_uu_cnt: libc::c_uint,  // reg window user underflows
    win_so_cnt: libc::c_uint,  // reg window system overflows
    win_su_cnt: libc::c_uint,  // reg window system underflows
    win_suo_cnt: libc::c_uint, // reg window system user overflows
}

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct cpu_syswait {
    iowait: libc::c_int, /* procs waiting for block I/O		*/
    swap: libc::c_int,   /* XXX: UNUSED				*/
    physio: libc::c_int, /* XXX: UNUSED 				*/
}

/// Dummy struct
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct cpu_vminfo {
    pgrec: libc::c_uint,        /* page reclaims (includes pageout)	*/
    pgfrec: libc::c_uint,       /* page reclaims from free list		*/
    pgin: libc::c_uint,         /* pageins				*/
    pgpgin: libc::c_uint,       /* pages paged in			*/
    pgout: libc::c_uint,        /* pageouts				*/
    pgpgout: libc::c_uint,      /* pages paged out			*/
    swapin: libc::c_uint,       /* swapins				*/
    pgswapin: libc::c_uint,     /* pages swapped in			*/
    swapout: libc::c_uint,      /* swapouts				*/
    pgswapout: libc::c_uint,    /* pages swapped out			*/
    zfod: libc::c_uint,         /* pages zero filled on demand		*/
    dfree: libc::c_uint,        /* pages freed by daemon or auto	*/
    scan: libc::c_uint,         /* pages examined by pageout daemon	*/
    rev: libc::c_uint,          /* revolutions of the page daemon hand	*/
    hat_fault: libc::c_uint,    /* minor page faults via hat_fault()	*/
    as_fault: libc::c_uint,     /* minor page faults via as_fault()	*/
    maj_fault: libc::c_uint,    /* major page faults			*/
    cow_fault: libc::c_uint,    /* copy-on-write faults			*/
    prot_fault: libc::c_uint,   /* protection faults			*/
    softlock: libc::c_uint,     /* faults due to software locking req	*/
    kernel_asflt: libc::c_uint, /* as_fault()s in kernel addr space	*/
    pgrrun: libc::c_uint,       /* times pager scheduled		*/
    execpgin: libc::c_uint,     /* executable pages paged in		*/
    execpgout: libc::c_uint,    /* executable pages paged out		*/
    execfree: libc::c_uint,     /* executable pages freed		*/
    anonpgin: libc::c_uint,     /* anon pages paged in			*/
    anonpgout: libc::c_uint,    /* anon pages paged out			*/
    anonfree: libc::c_uint,     /* anon pages freed			*/
    fspgin: libc::c_uint,       /* fs pages paged in			*/
    fspgout: libc::c_uint,      /* fs pages paged out			*/
    fsfree: libc::c_uint,       /* fs pages free			*/
}

pub type swaptbl_t = swaptable;
pub type kstat_t = kstat;
pub type kstat_named_t = kstat_named;
pub type cpu_stat_t = cpu_stat;

#[macro_export]
macro_rules! from_raw_ptr_str {
    ($elem:expr) => {
        unsafe { CStr::from_ptr($elem).to_str()? }
    };
}

#[macro_export]
macro_rules! from_raw_ptr {
    ($elem:expr) => {
        from_raw_ptr_str!($elem).to_string()
    };
}

#[macro_export]
macro_rules! from_raw_ptr_unsafe {
    ($elem:expr) => {
        CStr::from_ptr($elem).to_str()?.to_string()
    };
}

#[macro_export]
macro_rules! from_raw_ptr_str_unsafe {
    ($elem:expr) => {
        CStr::from_ptr($elem).to_str()?
    };
}

#[macro_export]
macro_rules! from_str_to_raw_ptr_unsafe {
    ($elem:expr) => {
        CString::new($elem)?.as_ptr()
    };
}
