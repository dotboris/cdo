use anyhow::{Context, Result};
use clap::Parser;
use std::{env, os::unix::process::CommandExt, path::PathBuf, process::Command};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[arg(help = "The directory to run the command in")]
    directory: PathBuf,

    // The command and its arguments share one list so that clap stops looking for
    // its own flags as soon as it has read the command
    #[arg(
        trailing_var_arg = true,
        required = true,
        help = "The command to run and the arguments to pass to it"
    )]
    command: Vec<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    env::set_current_dir(&cli.directory)
        .with_context(|| format!("Failed to change directory to {}", cli.directory.display()))?;

    let (command, args) = (&cli.command[0], &cli.command[1..]);
    let error = Command::new(command).args(args).exec();
    Err(error).with_context(|| {
        format!(
            "Failed to execute {} with arguments {:?} in directory {}",
            command,
            args,
            cli.directory.display()
        )
    })
}

#[test]
fn verify_cli() {
    use clap::CommandFactory;
    Cli::command().debug_assert()
}
