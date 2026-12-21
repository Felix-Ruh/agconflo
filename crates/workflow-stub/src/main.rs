//! `github FOLDER` answers as api.github.com on port 443, `web FOLDER` as sites on port 80 and as a
//! SearXNG on 8080, each from what FOLDER holds and logging there what it was asked. It runs until
//! it is stopped. Exit status: 1 it cannot start; 2 a malformed command.

mod github;
mod http;
mod tls;
mod web;

use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: workflow-stub github FOLDER
       workflow-stub web FOLDER";

// @What a workflow reaches outside itself stood in for,TRACE_MAIN_STANDS_IN,trace,[],[DEC_COMMANDS_PROVED_AT_GITHUBS_NAME, DEC_NO_PYTHON_IN_THE_REPOSITORY]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let served = match args[..] {
        ["github", folder] => github::serve(Path::new(folder)),
        ["web", folder] => web::serve(Path::new(folder)),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("workflow-stub: {problem}");
            ExitCode::from(1)
        }
    }
}
