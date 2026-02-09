#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        std::io::stdout().flush().unwrap();

        let mut cmd_input = String::new();
        io::stdin().read_line(&mut cmd_input).unwrap();

        if Command::execute_line(&cmd_input).is_some() {
            break;
        }
    }
}

enum Command<'t> {
    Exit,
    Echo(&'t str),
    Type(&'t str),
    Unknown(&'t str),
}

impl<'t> Command<'t> {
    fn new(line: &'t str) -> Self {
        let split = line.split_once(' ');
        let (cmd, args) = split
            .map(|(k, v)| (k.trim(), v.trim()))
            .unwrap_or((line.trim(), ""));

        match cmd {
            "exit" => Self::Exit,
            "echo" => Self::Echo(args),
            "type" => Self::Type(args),
            _ => Self::Unknown(cmd),
        }
    }

    fn execute_line(line: &'t str) -> Option<u8> {
        Self::new(line).execute()
    }

    fn execute(&self) -> Option<u8> {
        match self {
            Command::Exit => return Some(0),
            Command::Echo(args) => println!("{}", args),
            //TODO: bug here, should only use first part.
            Command::Type(inner_cmd) => match Command::new(inner_cmd) {
                Command::Unknown(_) => {
                    println!("{}: not found", inner_cmd);
                }
                _ => println!("{} is a shell builtin", inner_cmd),
            },
            Command::Unknown(cmd) => println!("{}: command not found", cmd),
        }

        std::io::stdout().flush().unwrap();
        None
    }
}
