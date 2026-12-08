use std::env;
use std::fs::File;
use std::io::{self, BufReader};
use std::process;

use ember::repl::start;

fn main() {
    let args: Vec<String> = env::args().collect();
    let stdout = io::stdout();
    let writer = stdout.lock();

    let result = if args.len() == 1 {
        let stdin = io::stdin();
        let reader = BufReader::new(stdin.lock());
        start(reader, writer, false)
    } else {
        let filename = &args[1];
        match File::open(filename) {
            Ok(file) => {
                let reader = BufReader::new(file);
                start(reader, writer, true)
            }
            Err(err) => Err(format!("failed to open '{filename}': {err}")),
        }
    };

    if let Err(err) = result {
        eprintln!("error: {err}");
        process::exit(1);
    }
}
