use std::io::{self, BufReader};
use std::env;

mod token;
mod lexer;
mod repl;
mod parser;
mod ast;
mod object;
mod evaluator;

use repl::start;

fn main() {

    // get the args from the command line
    let args: Vec<String> = env::args().collect();

    let stdout = io::stdout();
    let writer = stdout.lock();

    if args.len() == 1 {
        let stdin = io::stdin();
        // to add "read_line" for the stdin
        let reader = BufReader::new(stdin.lock()); 
        start(reader, writer, false);
        return;
    }

    let filename = &args[1];
    let rfile = std::fs::File::open(filename).expect("Error opening file");
    let reader = BufReader::new(rfile);
    
    start(reader, writer, true);


}
