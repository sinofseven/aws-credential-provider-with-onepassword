mod cli;
mod config;
mod credentials;
mod onepassword;

fn main() -> Result<(), String> {
    cli::run()
}
