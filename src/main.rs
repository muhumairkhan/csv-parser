use std::env;

fn main() {
    let mut args = env::args();

    let config = csv_parser::Config::new(args);
    print!("{:?}", config);
}
