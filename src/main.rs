use std::env;
use std::process;

fn main() {
    let mut args = env::args();

    let config = csv_parser::Config::new(args).unwrap_or_else(|e| {
        eprintln!("Problem parsing arguments: {e}");
        process::exit(1)
    });

    let result = csv_parser::parse_by_column(&config).unwrap_or_else(|e| {
        eprintln!("Problem reading contents: {e}");
        process::exit(1)
    });
}
