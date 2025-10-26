use clap::Parser;

use cli::{Cli, Commands};
use illumos::EveIllumos;
use pretty_bytes::pretty;
use sys::{AnyResult, EveSys};

mod cli;
mod color;
mod illumos;
mod pretty_bytes;
mod sys;
mod wrapper;

fn main() -> AnyResult<()> {
    let mut sys = EveSys::new();
    let mut eve = EveIllumos::new();

    let args = Cli::parse();
    match args.command {
        Some(Commands::User) => {
            sys.get_user_info()?;
            eve.print_colored_line("name", &sys.user.name);
            let shell = sys.user.shell.rsplit_once('/').unwrap_or(("", "unknown")).1;
            eve.print_colored_line("shell", shell);
        }

        Some(Commands::Host) => {
            sys.get_host_info()?;
            eve.print_colored_line("hostname", &sys.unix_ver.hostname);
            eve.print_colored_line("kernel", &sys.unix_ver.kversion);
            eve.print_colored_line("arch", &sys.unix_ver.arch);
        }

        Some(Commands::Os) => {
            sys.get_os_version()?;
            eve.print_colored_line("os", &sys.os_release);
        }

        Some(Commands::Zone) => {
            sys.get_current_zone()?;
            eve.print_colored_line("zone", &sys.current_zone);
        }

        Some(Commands::Cpu) => {
            sys.get_cpu_brand()?;
            sys.get_cpu_stat()?;
            eve.print_colored_line("cpu", &sys.cpu_brand);
            let cpu_stat_ = format!("({}/{})", sys.cpu_stat.used, sys.cpu_stat.total);
            eve.print_colored_line("stat", &cpu_stat_);
        }

        Some(Commands::Mem) => {
            sys.get_memory_usage()?;
            let mem_usage = format!(
                "used: {}, free: {}, total: {}",
                pretty(sys.memory.used as f32),
                pretty(sys.memory.free as f32),
                pretty(sys.memory.total as f32)
            );
            eve.print_colored_line("memory", &mem_usage);
        }

        Some(Commands::Up) => {
            sys.get_system_uptime()?;
            eve.print_colored_line("uptime", &sys.uptime);
        }

        Some(Commands::Load) => {
            sys.get_system_loadavg()?;
            let loadavg = format!(
                "{:.3}, {:.3}, {:.3}",
                sys.loadavg[0], sys.loadavg[1], sys.loadavg[2]
            );
            eve.print_colored_line("loadavg", &loadavg);
        }

        Some(Commands::Dns) => {
            sys.get_system_dns()?;
            eve.print_colored_line("dns", &sys.dns.join(", "));
        }

        Some(Commands::Swap) => {
            sys.get_swap_usage()?;
            let swap_usage = format!(
                "({}) used: {}, free: {}, total: {}",
                sys.swap.nswaps,
                pretty(sys.swap.used as f32),
                pretty(sys.swap.free as f32),
                pretty(sys.swap.total as f32)
            );
            eve.print_colored_line("swap", &swap_usage);
        }

        Some(Commands::Nthreads) => {
            sys.get_current_nthreads()?;
            let nthreads = sys.nthreads.to_string();
            eve.print_colored_line("nthreads", &nthreads);
        }

        Some(Commands::Termrc) => {
            sys.get_terminal_size()?;
            let term_size = format!("{} (row), {} (col)", sys.term_size.0, sys.term_size.1);
            eve.print_colored_line("term", &term_size);
        }

        None => {
            // Collect the information
            sys.get_memory_usage()?;
            sys.get_user_info()?;
            sys.get_os_version()?;
            sys.get_host_info()?;
            sys.get_current_zone()?;
            sys.get_cpu_brand()?;
            sys.get_system_uptime()?;
            sys.get_system_loadavg()?;
            sys.get_system_dns()?;
            sys.get_swap_usage()?;
            sys.get_cpu_stat()?;
            sys.get_current_nthreads()?;
            sys.get_terminal_size()?;

            // Format them
            eve.add_header(&sys.user.name, &sys.unix_ver.hostname);
            eve.add_os_release(&sys.os_release);
            eve.add_kernel_version(&sys.unix_ver.kversion);
            eve.add_current_zone(&sys.current_zone);
            eve.add_cpu_brand(&sys.cpu_brand);
            eve.add_memory_usage(&sys.memory);
            eve.add_swap_usage(&sys.swap);
            eve.add_system_uptime(&sys.uptime);
            eve.add_system_loadavg(&sys.loadavg);
            eve.add_system_dns(&sys.dns);
            eve.add_cpu_stat(&sys.cpu_stat);
            eve.add_current_nthreads(&sys.nthreads);
            eve.add_terminal_size(&sys.term_size);
            eve.add_colorful_block();

            // Display them alongside the ASCII logo
            eve.display_all();
        }
    }

    Ok(())
}
