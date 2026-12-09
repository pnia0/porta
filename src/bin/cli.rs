use std::path::PathBuf;
use std::fs;
use std::env;
use clap::{Parser};
use porta::Aliases;
use serde::Deserialize;
use std::process::{ExitCode, Termination};

static CONFIG_PATH: &str = "porta/config.toml";

#[derive(Debug, Clone, Deserialize)]
struct Config {
    aliases: porta::Aliases
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    command: String,

    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    args: Vec<String>
}

enum AppExit {
    Code(u8),
    Error(String, u8),
}

impl Termination for AppExit {
    fn report(self) -> ExitCode {
        let code = match self {
            Self::Code(code) => code,
            Self::Error(msg, code) => {
                eprintln!("error: {msg}");
                code
            }
        };
        ExitCode::from(code)
    }
}

impl From<String> for AppExit {
    fn from(err: String) -> Self {
        return Self::Error(err, 3);
    }
}

impl From<std::io::Error> for AppExit {
    fn from(err: std::io::Error) -> Self {
        return Self::Error(err.to_string(), 2);
    }
}

fn main() -> impl Termination {
    let args = Args::parse();

    if let Err(err) = run(&args) {
        return err;
    }

    return AppExit::Code(0);
}

fn run(args: &Args) -> Result<(), AppExit> {
    let aliases = read_aliases_from_file(get_config_path())?;

    porta::launch(&args.command, &args.args, &aliases)?;

    return Ok(());
}

fn read_aliases_from_file(path: PathBuf) -> Result<Aliases, String> {
    let content: String = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Aliases::new()),
        Err(e) => return Err(e.to_string())
    };

    let config: Config = toml::from_str(&content).map_err(|e| e.to_string())?;

    return Ok(config.aliases)
}

fn get_config_path() -> PathBuf {
    if let Ok(path) = env::var("PORTA_CONFIG") {
        return PathBuf::from(path)
    }
    dirs::config_dir()
        .unwrap_or_default()
        .join(CONFIG_PATH)
}
