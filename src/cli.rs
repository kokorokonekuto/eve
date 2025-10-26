use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// User information
    User,
    /// Host information
    Host,
    /// OS information
    Os,
    /// What's the current zone
    Zone,
    /// CPU information
    Cpu,
    /// Memory information
    Mem,
    /// Uptime information
    Up,
    /// System load
    Load,
    /// List of DNS
    Dns,
    /// Swap information
    Swap,
    /// Number of threads
    Nthreads,
    /// Terminal rows and columns
    Termrc,
}
