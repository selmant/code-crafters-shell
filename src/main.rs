#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        print!("$ ");
        std::io::stdout().flush().unwrap();

        let mut cmd_input = String::new();
        io::stdin().read_line(&mut cmd_input).unwrap();
        let cmd = Command::new(cmd_input.as_str());
        if cmd.execute().is_some() {
            break;
        }
    }
}

enum Command<'t> {
    Exit,
    Echo(&'t str),
    Unknown(&'t str),
}

impl<'t> Command<'t> {
    fn new(line: &'t str) -> Self {
        let split = line.split_once(' ');
        let (cmd, args) = split.unwrap_or_else(|| (line.trim(), ""));

        match cmd {
            "exit" => Self::Exit,
            "echo" => Self::Echo(args),
            _ => Self::Unknown(cmd),
        }
    }

    fn execute(&self) -> Option<u8> {
        match self {
            Command::Exit => return Some(0),
            Command::Echo(args) => println!("{}", args.trim()),
            Command::Unknown(cmd) => println!("{}: command not found", cmd),
        }

        std::io::stdout().flush().unwrap();
        None
    }
}
