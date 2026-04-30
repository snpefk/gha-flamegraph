use std::io::Write;

use crate::profile::{Profile, StackTrace};
use anyhow::{Context, Result};
use inferno::flamegraph::{self, Options};

pub fn render_svg<W: Write>(profile: &Profile, title: &str, writer: W) -> Result<()> {
    let lines: Vec<String> = profile.traces.iter().map(render).collect();

    let mut opts = Options::default();
    opts.title = title.to_string();
    opts.count_name = "ms".to_string();

    flamegraph::from_lines(&mut opts, lines.iter().map(String::as_str), writer)
        .context("rendering flamegraph SVG")
}

fn render(stacktrace: &StackTrace) -> String {
    let frames: Vec<String> = stacktrace.stack.iter().map(|f| sanitize(f)).collect();
    format!("{} {}", frames.join(";"), stacktrace.millis)
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            ';' => ':',
            '\t' | '\n' | '\r' | ' ' => '_',
            other => other,
        })
        .collect()
}
