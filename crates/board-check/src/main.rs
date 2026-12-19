//! `board-check normalize EXPORT` prints the snapshot of a planning board's export; `board-check
//! compare SNAPSHOT NEEDS` prints each difference between a snapshot, or an export, and the needs
//! the graph's query gives. Exit status: 0 none; 1 differences; 2 a malformed command or input.

use std::process::ExitCode;

const USAGE: &str = "usage: board-check normalize EXPORT
       board-check compare SNAPSHOT|EXPORT NEEDS";

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))
}

/// A snapshot read whole, or else an export normalized, as a fresh export from the board is.
fn board(path: &str) -> Result<serde_json::Value, String> {
    let text = read(path)?;
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(snapshot) if snapshot.get("elements").is_some() => Ok(snapshot),
        _ => board_check::normalize(&text),
    }
}

// @A snapshot printed or compared and the outcome told by its status,TRACE_MAIN_COMMANDS,trace,[],[DEC_BOARD_CHECKED_BY_A_WORKSPACE_TOOL, DEC_BOARD_SNAPSHOT_KEPT]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let outcome = match words.as_slice() {
        ["normalize", export] => read(export)
            .and_then(|text| board_check::normalize(&text))
            .and_then(|snapshot| {
                serde_json::to_string_pretty(&snapshot).map_err(|error| error.to_string())
            })
            .map(|text| {
                println!("{text}");
                true
            }),
        ["compare", snapshot, needs] => board(snapshot).and_then(|snapshot| {
            let query =
                serde_json::from_str(&read(needs)?).map_err(|error| format!("{needs}: {error}"))?;
            let said = board_check::compare(&snapshot, &query)?;
            for line in &said {
                println!("{line}");
            }
            Ok(said.is_empty())
        }),
        _ => Err(USAGE.to_owned()),
    };
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(problem) => {
            eprintln!("board-check: {problem}");
            ExitCode::from(2)
        }
    }
}
