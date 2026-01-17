use clap::Parser;
use kvs::cli::{Cli, Command};

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Get { key } => {
            unimplemented!("unimplemented")
        }
        Command::Set { key, val } => {
            unimplemented!("unimplemented")
        }
        Command::Remove { key } => {
            unimplemented!("unimplemented")
        }
    }
}
