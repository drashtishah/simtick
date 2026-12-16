#![forbid(unsafe_code)]
mod cli;
use clap::{Parser, error::ErrorKind};
use std::{
    io::{self, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let args = match cli::Cli::try_parse() {
        Ok(c) => c,
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            e.exit()
        }
        Err(e) => {
            let error = simtick::Error::new(
                "usage",
                "command",
                e.to_string(),
                "Use simtick --help or simtick capabilities",
            );
            eprintln!("{}", serde_json::json!({"error":error}));
            return ExitCode::from(2);
        }
    };
    match args.execute() {
        Ok(value) => {
            let mut out = io::stdout().lock();
            match out.write_all(&value).and_then(|()| out.flush()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(e) => {
                    let error = simtick::Error::new(
                        "stdout",
                        "stdout",
                        e.to_string(),
                        "Check destination space and permissions. Use status to find a run that finished before the output failed.",
                    );
                    eprintln!("{}", serde_json::json!({"error":error}));
                    ExitCode::FAILURE
                }
            }
        }
        Err(error) => {
            eprintln!("{}", serde_json::json!({"error":error}));
            ExitCode::FAILURE
        }
    }
}
