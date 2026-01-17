use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about, version, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Get {
        key: String,
    },
    Set {
        key: String,
        val: String,
    },
    #[command(name = "rm")]
    Remove {
        key: String,
    },
}
