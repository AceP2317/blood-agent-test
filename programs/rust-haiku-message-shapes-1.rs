use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

/// Turns a message into its shape:
/// 1. each double quote, the next double quote and everything between become `"*"`
///    (a quote with no later quote stays as it is);
/// 2. each unbroken run of digits becomes a single `#`.
fn shape(msg: &[u8]) -> Vec<u8> {
    let mut step1: Vec<u8> = Vec::with_capacity(msg.len());
    let mut i = 0;
    while i < msg.len() {
        if msg[i] == b'"' {
            if let Some(off) = msg[i + 1..].iter().position(|&c| c == b'"') {
                step1.extend_from_slice(b"\"*\"");
                i = i + 1 + off + 1;
                continue;
            }
        }
        step1.push(msg[i]);
        i += 1;
    }

    let mut out: Vec<u8> = Vec::with_capacity(step1.len());
    let mut in_digits = false;
    for &c in &step1 {
        if c.is_ascii_digit() {
            if !in_digits {
                out.push(b'#');
                in_digits = true;
            }
        } else {
            out.push(c);
            in_digits = false;
        }
    }
    out
}

fn main() {
    let data = fs::read("app.log").unwrap_or_default();

    // key: (shape, level) -> count
    let mut counts: HashMap<(Vec<u8>, Vec<u8>), usize> = HashMap::new();

    for raw in data.split(|&b| b == b'\n') {
        let line = match raw.last() {
            Some(b'\r') => &raw[..raw.len() - 1],
            _ => raw,
        };

        // "YYYY-MM-DDTHH:MM:SS LEVEL message"
        let sp1 = match line.iter().position(|&b| b == b' ') {
            Some(p) => p,
            None => continue,
        };
        let rest = &line[sp1 + 1..];
        let (level, msg): (&[u8], &[u8]) = match rest.iter().position(|&b| b == b' ') {
            Some(p) => (&rest[..p], &rest[p + 1..]),
            None => (rest, &[]),
        };

        if level.is_empty() || level == b"INFO" {
            continue;
        }

        let key = (shape(msg), level.to_vec());
        *counts.entry(key).or_insert(0) += 1;
    }

    let mut entries: Vec<((Vec<u8>, Vec<u8>), usize)> = counts.into_iter().collect();
    entries.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| a.0 .0.cmp(&b.0 .0))
            .then_with(|| a.0 .1.cmp(&b.0 .1))
    });

    let stdout = io::stdout();
    let mut out = stdout.lock();
    for ((sh, level), count) in entries.iter().take(5) {
        let mut line: Vec<u8> = format!("{:>5} ", count).into_bytes();
        line.extend_from_slice(level);
        line.push(b' ');
        line.extend_from_slice(sh);
        line.push(b'\n');
        let _ = out.write_all(&line);
    }
    let _ = out.flush();
}
