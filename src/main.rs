mod cli;
pub mod path;
pub mod config;

fn main() -> Result<(), String> {
    cli::run()
}
