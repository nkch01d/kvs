use clap::{Parser, Subcommand};

/// CLI for interacting with the KV store.
///
/// # Examples
/// ```
/// use clap::Parser;
/// use kvs::cli::Cli;
///
/// let cli = Cli::parse_from(["kvs", "get", "alpha"]);
/// assert!(matches!(cli.command, kvs::cli::Command::Get { .. }));
/// ```
#[derive(Parser)]
#[command(about, version, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    /// Subcommand to execute.
    #[command(subcommand)]
    pub command: Command,
}

/// Supported CLI subcommands.
///
/// # Examples
/// ```
/// use kvs::cli::Command;
///
/// let cmd = Command::Set {
///     key: "a".to_string(),
///     val: "b".to_string(),
/// };
///
/// match cmd {
///     Command::Set { key, val } => {
///         assert_eq!(key, "a");
///         assert_eq!(val, "b");
///     }
///     _ => unreachable!(),
/// }
/// ```
#[derive(Subcommand)]
pub enum Command {
    /// Retrieve the value for a key.
    Get {
        /// Key to look up.
        key: String,
    },
    /// Set a value for a key.
    Set {
        /// Key to insert or update.
        key: String,
        /// Value to store.
        val: String,
    },
    #[command(name = "rm")]
    /// Remove a key and its value.
    Remove {
        /// Key to delete.
        key: String,
    },
}
