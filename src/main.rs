mod cli;
pub mod path;

fn main() -> Result<(), String> {
    cli::run()
}
