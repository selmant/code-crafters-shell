use std::io::BufRead;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    print!("$ ");
    let stdin = io::stdin();
    let iterator = stdin.lock().lines();
    for line in iterator {
        print!("{0}: : command not found", line.unwrap());
        print!("$ ")
    }
    io::stdout().flush().unwrap();
}
