use clap::Parser;
use layton::Puzzle;
use std::{io, path::PathBuf};

#[derive(Debug, clap::Parser)]
struct Cli {
    path: PathBuf,
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    let puzzle = Puzzle::open(&cli.path)?;
    println!("{}", serde_json::to_string_pretty(&puzzle)?);

    Ok(())
}
