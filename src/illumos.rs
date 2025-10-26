use crate::{
    color::Color,
    pretty_bytes,
    sys::{EveCPUStat, EveMemory, EveSwap},
};

pub struct EveIllumos {
    pub elems: Vec<String>,
}

const ILLUMOS_LOGO: &str = "
\x1b[1;93m' Tw\x1b[0m                                                   \u{200e}
\x1b[1;93m `h||hn\x1b[0;93mN\x1b[0m
\x1b[1;93m  \\P\x1b[1;93m|||I\x1b[1;91mN\x1b[0m
\x1b[1;93m   `P|||\x1b[1;91mIK,\x1b[0m
\x1b[1;93m    `%wb$\x1b[1;91mIPK,\x1b[0m
\x1b[1;93m      .*b|I\x1b[1;91mPPKp\x1b[0m                        \u{200e}
\x1b[1;93m       `TP@|\x1b[1;91mKPPKp\x1b[0m                      \u{200e}
\x1b[1;93m        `%wwI@K\x1b[1;91mPPPKw          ,pKKKKm>.\x1b[0m\u{200e}
\x1b[1;93m           \"Tb@|\x1b[1;91mKPPPPKp      pPPPK\"\x1b[0m    \u{200e}
\x1b[1;93m            \"TK@@@@K\x1b[1;91mPPPPKp,,bPPK\x1b[0m       \u{200e}
\x1b[1;93m             -wppP$$\x1b[1;91m$PPPPPPPPPP\x1b[1;93mb\x1b[0m       \u{200e}
\x1b[1;93m                ,,pbP\x1b[1;91m$PPPPPPPP\x1b[1;93mPP\x1b[0m       \u{200e}
\x1b[1;93m                  ,,\x1b[1;91mpPPPPPPPPP\x1b[1;93mPP\x1b[0m       \u{200e}
\x1b[1;91m                    ,pKKPPPPPP\x1b[1;93mPL\x1b[0m       \u{200e}
\x1b[1;91m                    -<4PPPPPPP\x1b[1;93mP\x1b[0m        \u{200e}
\x1b[1;91m                       PPPPPP\x1b[1;93m`\x1b[0m         \u{200e}
\x1b[1;91m                     /KPPPM/\x1b[0m           \u{200e}
\x1b[1;91m                  ,pKPPPM`\x1b[0m             \u{200e}
\x1b[1;91m              ,,pKK$PPM\x1b[0m                \u{200e}
\x1b[1;91m          '\"\"\"``,qK9K`\x1b[0m                 \u{200e}
\x1b[1;91m           ,p#M\"`,#\"\x1b[0m                   \u{200e}
\x1b[1;91m         ``   ,pM`\x1b[0m                     \u{200e}
\x1b[1;91m             '`\x1b[0m                        \u{200e}";

impl EveIllumos {
    pub fn new() -> Self {
        Self { elems: Vec::new() }
    }

    pub fn add_header(&mut self, username: &str, hostname: &str) {
        let user_host = format!(
            "{}{}{}{}@{}{}{}",
            Color::DarkOrange.as_str(),
            username,
            Color::End.as_str(),
            Color::DarkWhite.as_str(),
            Color::DarkGreen.as_str(),
            hostname,
            Color::End.as_str(),
        );
        self.elems.push(user_host);
        self.elems
            .push("-".repeat(username.len() + hostname.len() + 1));
    }

    pub fn add_os_release(&mut self, release: &str) {
        self.elems.push(format!(
            "{}{:>1}{} {}",
            Color::DarkOrange.as_str(),
            "OS",
            Color::End.as_str(),
            release
        ));
    }

    pub fn add_kernel_version(&mut self, version: &str) {
        self.elems.push(format!(
            "{}Kernel{} {}",
            Color::DarkOrange.as_str(),
            Color::End.as_str(),
            version
        ));
    }

    pub fn add_current_zone(&mut self, zonename: &str) {
        self.elems.push(format!(
            "{}{:>1}{} {}",
            Color::DarkOrange.as_str(),
            "Zone",
            Color::End.as_str(),
            zonename
        ));
    }

    pub fn add_cpu_brand(&mut self, brand: &str) {
        self.elems.push(format!(
            "{}{:>1}{} {}",
            Color::DarkOrange.as_str(),
            "CPU",
            Color::End.as_str(),
            brand
        ));
    }

    pub fn add_system_uptime(&mut self, uptime: &str) {
        self.elems.push(format!(
            "{}{:>1}{} {}",
            Color::DarkOrange.as_str(),
            "Uptime",
            Color::End.as_str(),
            uptime
        ));
    }

    pub fn add_system_loadavg(&mut self, loadavg: &[f64; 3]) {
        self.elems.push(format!(
            "{}{:>1}{} {:.3}, {:.3}, {:.3}",
            Color::DarkOrange.as_str(),
            "Load",
            Color::End.as_str(),
            loadavg[0] as u64,
            loadavg[1],
            loadavg[2],
        ));
    }

    pub fn add_system_dns(&mut self, dns: &[String]) {
        self.elems.push(format!(
            "{}{:>1}{} {}",
            Color::DarkOrange.as_str(),
            "DNS",
            Color::End.as_str(),
            dns.join(", ")
        ));
    }

    pub fn add_memory_usage(&mut self, mem: &EveMemory) {
        self.elems.push(format!(
            "{}{:>1}{} {}/{}",
            Color::DarkOrange.as_str(),
            "Memory",
            Color::End.as_str(),
            pretty_bytes::pretty(mem.used as f32),
            pretty_bytes::pretty(mem.total as f32)
        ));
    }

    pub fn add_swap_usage(&mut self, swap: &EveSwap) {
        self.elems.push(format!(
            "{}{:>1}{} {}/{} ({})",
            Color::DarkOrange.as_str(),
            "Swap",
            Color::End.as_str(),
            pretty_bytes::pretty(swap.used as f32),
            pretty_bytes::pretty(swap.total as f32),
            swap.nswaps
        ));
    }

    pub fn add_colorful_block(&mut self) {
        let block = "\u{2588}\u{2588}\u{2588}";
        self.elems.push("".to_string());
        self.elems.push("".to_string());
        self.elems.push(format!(
            "{}{block}{}{block}{}{block}{}{block}{}{block}{}{block}{}{block}{}{block}{}",
            Color::SetColor(0, 30).as_str(),
            Color::SetColor(0, 31).as_str(),
            Color::SetColor(0, 32).as_str(),
            Color::SetColor(0, 33).as_str(),
            Color::SetColor(0, 34).as_str(),
            Color::SetColor(0, 35).as_str(),
            Color::SetColor(0, 36).as_str(),
            Color::SetColor(0, 37).as_str(),
            Color::End.as_str()
        ));
        self.elems.push(format!(
            "{}{block}{}{block}{}{block}{}{block}{}{block}{}{block}{}{block}{}{block}{}",
            Color::SetColor(0, 90).as_str(),
            Color::SetColor(0, 91).as_str(),
            Color::SetColor(0, 92).as_str(),
            Color::SetColor(0, 93).as_str(),
            Color::SetColor(0, 94).as_str(),
            Color::SetColor(0, 95).as_str(),
            Color::SetColor(0, 96).as_str(),
            Color::SetColor(0, 97).as_str(),
            Color::End.as_str()
        ));
    }

    pub fn add_cpu_stat(&mut self, cpu_stat: &EveCPUStat) {
        self.elems.push(format!(
            "{}{:<1}{} {}/{}",
            Color::DarkOrange.as_str(),
            "CStat",
            Color::End.as_str(),
            cpu_stat.used,
            cpu_stat.total
        ));
    }

    pub fn add_current_nthreads(&mut self, nthreads: &u64) {
        self.elems.push(format!(
            "{}{:<1}{} {}",
            Color::DarkOrange.as_str(),
            "Threads",
            Color::End.as_str(),
            nthreads
        ));
    }

    pub fn add_terminal_size(&mut self, size: &(u16, u16)) {
        self.elems.push(format!(
            "{}{:<1}{} {} (row), {} (col)",
            Color::DarkOrange.as_str(),
            "TSize",
            Color::End.as_str(),
            size.0,
            size.1
        ));
    }

    pub fn print_colored_line(&self, key: &str, data: &str) {
        println!(
            "{}*{}*{} {}",
            Color::DarkOrange.as_str(),
            key,
            Color::End.as_str(),
            data
        );
    }

    pub fn display_all(&self) {
        let mut idx = 0;
        let mut info_after = 0;
        // We assume logo has the number of lines that's >= self.elems
        debug_assert!(ILLUMOS_LOGO.lines().count() >= self.elems.len());
        for logo_line in ILLUMOS_LOGO.lines() {
            if info_after < 6 {
                println!("{}", logo_line);
                info_after += 1;
            } else {
                println!("{} {}", logo_line, self.elems[idx]);
                idx += 1;
            }
        }
    }
}
