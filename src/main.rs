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
    Supports {
        renderer: String,
    },
    /// Publish an EPUB to a new file.
    FinalizeEpub {
        input: std::path::PathBuf,
        output: std::path::PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Some(Command::Supports { renderer }) => {
            if matches!(renderer.as_str(), "html" | "epub") {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some(Command::FinalizeEpub { input, output }) => {
            match mdbook_plotters::finalize_epub(&input, &output) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("mdbook-plotters: {error:#}");
                    ExitCode::FAILURE
                }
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
