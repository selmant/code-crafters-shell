#[allow(unused_imports)]
use std::io::{self, Write};
use std::{
    os::unix::fs::PermissionsExt, os::unix::process::CommandExt, path::PathBuf, sync::LazyLock,
};

use anyhow::Context;

static SYSTEM_PATH: LazyLock<Vec<PathBuf>> = LazyLock::new(|| match std::env::var_os("PATH") {
    Some(paths) => std::env::split_paths(&paths).collect(),
    None => Vec::new(),
});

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
    Pwd(),
    Cd(&'t str),
    Unknown(&'t str, &'t str),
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
            "pwd" => Self::Pwd(),
            "cd" => Self::Cd(args),
            _ => Self::Unknown(cmd, args),
        }
    }

    fn execute_line(line: &'t str) -> Option<u8> {
        Self::new(line).execute()
    }

    fn execute(&self) -> Option<u8> {
        match self {
            Command::Exit => return Some(0),
            Command::Echo(args) => println!("{}", args),
            Command::Type(inner_cmd) => match Command::new(inner_cmd) {
                Command::Unknown(_, _) => match Command::os_command(inner_cmd) {
                    Some(cmd) => println!("{} is {}", inner_cmd, cmd.to_str().unwrap()),
                    None => println!("{}: not found", inner_cmd),
                },
                _ => println!("{} is a shell builtin", inner_cmd),
            },
            Command::Unknown(cmd, args) => match Command::os_command(cmd) {
                Some(os_cmd) => {
                    let output = std::process::Command::new(os_cmd)
                        .arg0(cmd)
                        .args(args.split_ascii_whitespace())
                        .output()
                        .unwrap();
                    print!("{}", String::from_utf8_lossy(&output.stdout));
                }
                None => println!("{}: command not found", cmd),
            },
            Command::Pwd() => println!("{}", std::env::current_dir().unwrap().to_str().unwrap()),
            Command::Cd(path) => Command::cd(path),
        }

        std::io::stdout().flush().unwrap();
        None
    }

    fn cd(path: &str) {
        match path == "~" {
            true => {
                std::env::set_current_dir(std::env::home_dir().unwrap()).unwrap();
            }
            false => match std::fs::metadata(path).is_ok_and(|a| a.is_dir()) {
                false => println!("cd: {}: No such file or directory", path),
                true => std::env::set_current_dir(path).unwrap(),
            },
        }
    }

    fn os_command(cmd: &str) -> Option<PathBuf> {
        for path in SYSTEM_PATH.iter() {
            let dir = std::fs::read_dir(path).unwrap();
            for entry in dir {
                let dir_entry = entry.as_ref().unwrap();
                if dir_entry.file_name() != cmd {
                    continue;
                }
                let m = dir_entry.metadata().unwrap();
                if m.permissions().mode() & 0o111 != 0 {
                    return Some(dir_entry.path());
                }
            }
        }
        None
    }
}
