use std::io::{self, Write};
use std::{
    os::unix::fs::PermissionsExt, os::unix::process::CommandExt, path::PathBuf, sync::LazyLock,
};
use thiserror::Error;

static SYSTEM_PATH: LazyLock<Vec<PathBuf>> = LazyLock::new(|| {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).collect())
        .unwrap_or_default()
});

fn main() -> ShellResult<()> {
    loop {
        print!("$ ");
        std::io::stdout().flush()?;

        let mut cmd_input = String::new();
        io::stdin().read_line(&mut cmd_input)?;
        Command::execute_line(&cmd_input)?;
    }
}

enum Command<'t> {
    Exit,
    Echo(&'t str),
    Type(&'t str),
    Pwd,
    Cd(&'t str),
    System(std::path::PathBuf, &'t str, &'t str),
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
            "pwd" => Self::Pwd,
            "cd" => Self::Cd(args),
            _ => match Self::os_command(cmd) {
                Some(path) => Self::System(path, cmd, args),
                None => Self::Unknown(cmd),
            },
        }
    }

    fn execute_line(line: &'t str) -> ShellResult<ExitStatus> {
        Self::new(line).execute()
    }

    fn execute(&self) -> ShellResult<ExitStatus> {
        let result = match self {
            Command::Exit => Ok(ExitStatus::Exit(0)),
            Command::Echo(args) => Self::handle_echo(args),
            Command::Type(inner_cmd) => Self::handle_type(inner_cmd),
            Command::Pwd => Self::handle_pwd(),
            Command::Cd(path) => Self::handle_cd(path),
            Command::System(path, command_name, args) => {
                Self::handle_system_command(path.to_path_buf(), command_name, args)
            }
            Command::Unknown(cmd) => Self::handle_unknown(cmd),
        };
        std::io::stdout().flush()?;
        result
    }

    fn handle_echo(args: &str) -> ShellResult<ExitStatus> {
        println!("{}", args);
        Ok(ExitStatus::Continue)
    }

    fn handle_type(inner_cmd: &'t str) -> ShellResult<ExitStatus> {
        match Self::new(inner_cmd) {
            Command::Unknown(_) => match Self::os_command(inner_cmd) {
                Some(cmd) => println!("{} is {}", inner_cmd, cmd.display()),
                None => println!("{}: not found", inner_cmd),
            },
            _ => println!("{} is a shell builtin", inner_cmd),
        }
        Ok(ExitStatus::Continue)
    }

    fn handle_pwd() -> ShellResult<ExitStatus> {
        println!("{}", std::env::current_dir()?.display());
        Ok(ExitStatus::Continue)
    }

    fn handle_unknown(cmd: &str) -> ShellResult<ExitStatus> {
        println!("{}: command not found", cmd);
        Ok(ExitStatus::Continue)
    }

    fn handle_cd(path: &str) -> ShellResult<ExitStatus> {
        if path == "~" {
            std::env::set_current_dir(std::env::var("HOME")?)?;
        } else if std::fs::metadata(path).is_ok_and(|a| a.is_dir()) {
            std::env::set_current_dir(path)?;
        } else {
            println!("cd: {}: No such file or directory", path);
        }
        Ok(ExitStatus::Continue)
    }

    fn os_command(cmd: &str) -> Option<PathBuf> {
        SYSTEM_PATH
            .iter()
            .map(|dir| std::path::Path::new(dir).join(cmd))
            .find(|path| {
                path.metadata()
                    .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            })
    }

    fn handle_system_command(
        path: PathBuf,
        command_name: &str,
        args: &str,
    ) -> ShellResult<ExitStatus> {
        let output = std::process::Command::new(path)
            .arg0(command_name)
            .args(args.split_ascii_whitespace())
            .output()?;

        print!("{}", String::from_utf8_lossy(&output.stdout));
        Ok(ExitStatus::Continue)
    }
}

#[derive(Error, Debug)]
enum ShellError {
    #[error("IO error")]
    Io(#[from] std::io::Error),
    #[error("ENV error")]
    Env(#[from] std::env::VarError),
    #[error("unknown error")]
    Unknown,
}

enum ExitStatus {
    Continue,
    Exit(u8),
}

type ShellResult<T> = Result<T, ShellError>;
