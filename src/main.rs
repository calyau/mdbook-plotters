use clap::{Parser, Subcommand};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "mdbook-plotters", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    Supports { renderer: String },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Some(Command::Supports { renderer }) => {
            if renderer == "html" {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        None => match mdbook_plotters::run(std::io::stdin().lock()) {
            Ok(book) => match serde_json::to_writer(std::io::stdout().lock(), &book) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("mdbook-plotters: {error}");
                    ExitCode::FAILURE
                }
            },
            Err(error) => {
                eprintln!("mdbook-plotters: {error:#}");
                ExitCode::FAILURE
            }
        },
    }
}
