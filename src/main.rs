mod catalog;
mod cli;
mod config;
mod doctor;
mod generator;
mod paths;
mod process;
mod server;
mod ui;

use clap::Parser;

fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();
    cli::run(cli)
}
