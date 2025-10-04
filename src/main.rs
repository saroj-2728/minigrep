use std::env;
use std::process;

fn main() {
    let args = minigrep::Args::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Error parsing arguments: {}", err); // epintln!() macro to print to standard error stream, println!() to print to standard output stream
        eprintln!("\nUsage: minigrep 'search-query' 'file-path'");
        process::exit(1);
    });

    if let Err(e) = minigrep::run(args) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}