use clap::{Parser, Subcommand};
use std::io;

// Import command modules
mod commands;
use commands::{execute_normalize, execute_parse_core};

#[derive(Parser)]
#[command(name = "tt")]
#[command(about = "Triplettes command-line interface")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Parse and validate Core format
    ParseCore {
        /// Input file (or - for stdin)
        #[arg(default_value = "-")]
        input: String,
    },
    /// Normalize DSL to Core format  
    Norm {
        /// Input file (or - for stdin)
        #[arg(default_value = "-")]
        input: String,

        /// Root subject for config shorthand
        #[arg(long, default_value = "config")]
        root: String,

        /// Only accept | as delimiter in config shorthand
        #[arg(long)]
        strict_pipe: bool,
    },
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::ParseCore { input } => execute_parse_core(&input)?,
        Commands::Norm {
            input,
            root,
            strict_pipe,
        } => execute_normalize(&input, &root, strict_pipe)?,
    }

    Ok(())
}
