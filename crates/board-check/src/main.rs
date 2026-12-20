//! `normalize EXPORT` prints a board's snapshot; `compare SNAPSHOT NEEDS` each difference from its
//! needs; `built NEEDS STRUCTURE [--complete] [--root DIR]` each from the workflow built as.
//! Exit status: 0 none; 1 differences; 2 a malformed command or input.

use std::process::ExitCode;

const USAGE: &str = "usage: board-check normalize EXPORT
       board-check compare SNAPSHOT|EXPORT NEEDS
       board-check built NEEDS STRUCTURE [--complete] [--root DIR]";

/// A JSON file read, an empty one as nothing.
fn json(path: &str) -> Result<serde_json::Value, String> {
    let text = read(path)?;
    if text.trim().is_empty() {
        return Ok(serde_json::Value::Null);
    }
    serde_json::from_str(&text).map_err(|error| format!("{path}: {error}"))
}

/// Each refusal of the built workflow printed, then each phase waiting for its section; `flags`
/// `--complete`, and `--root` the top manifest's folder its scripts are read from.
fn built(needs: &str, structure: &str, flags: &[&str]) -> Result<bool, String> {
    let (mut complete, mut root) = (false, std::path::PathBuf::from("."));
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        match *flag {
            "--complete" => complete = true,
            "--root" => root = flags.next().ok_or(USAGE)?.into(),
            _ => return Err(USAGE.to_owned()),
        }
    }
    let script = |path: &str| std::fs::read_to_string(root.join(path)).ok();
    let report =
        board_check::built::compare_built(&json(needs)?, &json(structure)?, complete, &script)?;
    for line in report.refused.iter().chain(&report.waiting) {
        println!("{line}");
    }
    Ok(report.refused.is_empty())
}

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

// @A snapshot printed or compared and the outcome told by its status,TRACE_MAIN_COMMANDS,trace,[],[DEC_BOARD_CHECKED_BY_A_WORKSPACE_TOOL, DEC_BOARD_SNAPSHOT_KEPT, DEC_BUILT_CHECKED_BY_THE_BOARD_TOOL]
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
        ["built", needs, structure, flags @ ..] => built(needs, structure, flags),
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
