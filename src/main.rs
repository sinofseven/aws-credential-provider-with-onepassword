mod cli;
pub mod config;
pub mod path;

fn main() -> Result<(), String> {
    cli::run()
}
