use skim::prelude::*;
use std::io::Cursor;
use std::process::{Command, Stdio};

fn get_sessions() -> Vec<String> {
    let output = Command::new("zellij")
        .args(["list-sessions"])
        .output()
        .expect("failed to run zellij list-sessions");

    let stdout = String::from_utf8_lossy(&output.stdout);

    stdout
        .lines()
        .filter_map(|line| {
            // strip ansi codes and extract session name (first word)
            let clean = strip_ansi(line);
            let name = clean.split_whitespace().next()?;
            Some(name.to_string())
        })
        .collect()
}

fn strip_ansi(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // skip until 'm'
            while let Some(&next) = chars.peek() {
                chars.next();
                if next == 'm' {
                    break;
                }
            }
        } else {
            result.push(c);
        }
    }

    result
}

fn main() {
    let sessions = get_sessions();

    if sessions.is_empty() {
        eprintln!("no zellij sessions found");
        std::process::exit(1);
    }

    let input = sessions.join("\n");

    let options = SkimOptionsBuilder::default()
        .height(Some("50%"))
        .multi(false)
        .reverse(true)
        .prompt(Some("session> "))
        .build()
        .unwrap();

    let item_reader = SkimItemReader::default();
    let items = item_reader.of_bufread(Cursor::new(input));

    let selected = Skim::run_with(&options, Some(items))
        .filter(|out| !out.is_abort)
        .map(|out| out.selected_items)
        .unwrap_or_default();

    if let Some(item) = selected.first() {
        let session_name = item.output().to_string();

        Command::new("zellij")
            .args(["attach", &session_name])
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .expect("failed to attach to session");
    }
}
