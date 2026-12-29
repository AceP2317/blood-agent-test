use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

/// Turns a message into its shape:
/// 1. each double quote, the next double quote and everything between them
///    become `"*"` (an unmatched quote stays as it is);
/// 2. every unbroken run of digits becomes a single `#`.
fn shape(msg: &[u8]) -> Vec<u8> {
    let n = msg.len();
    let mut quoted: Vec<u8> = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        if msg[i] == b'"' {
            match msg[i + 1..].iter().position(|&c| c == b'"') {
                Some(off) => {
                    let j = i + 1 + off;
                    quoted.extend_from_slice(b"\"*\"");
                    i = j + 1;
                }
                None => {
                    quoted.push(b'"');
                    i += 1;
                }
            }
        } else {
            quoted.push(msg[i]);
            i += 1;
        }
    }

    let mut res: Vec<u8> = Vec::with_capacity(quoted.len());
    let mut in_digits = false;
    for &c in &quoted {
        if c.is_ascii_digit() {
            if !in_digits {
                res.push(b'#');
                in_digits = true;
            }
        } else {
            res.push(c);
            in_digits = false;
        }
    }
    res
}

struct Group {
    count: u64,
    shape: Vec<u8>,
    level: Vec<u8>,
}

fn main() {
    let data = fs::read("app.log").unwrap_or_default();

    let mut counts: HashMap<(Vec<u8>, Vec<u8>), u64> = HashMap::new();

    for raw in data.split(|&b| b == b'\n') {
        let line: &[u8] = if raw.last() == Some(&b'\r') {
            &raw[..raw.len() - 1]
        } else {
            raw
        };

        // Format: YYYY-MM-DDTHH:MM:SS LEVEL message
        let mut parts = line.splitn(3, |&b| b == b' ');
        let _timestamp = parts.next();
        let level = match parts.next() {
            Some(l) => l,
            None => continue,
        };
        if level == b"INFO" {
            continue;
        }
        let msg: &[u8] = parts.next().unwrap_or(&[]);

        let key = (level.to_vec(), shape(msg));
        *counts.entry(key).or_insert(0) += 1;
    }

    let mut groups: Vec<Group> = counts
        .into_iter()
        .map(|((level, shape), count)| Group { count, shape, level })
        .collect();

    groups.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.shape.cmp(&b.shape))
            .then_with(|| a.level.cmp(&b.level))
    });

    let mut out: Vec<u8> = Vec::new();
    for g in groups.iter().take(5) {
        out.extend_from_slice(format!("{:>5} ", g.count).as_bytes());
        out.extend_from_slice(&g.level);
        out.push(b' ');
        out.extend_from_slice(&g.shape);
        out.push(b'\n');
    }

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    let _ = handle.write_all(&out);
    let _ = handle.flush();
}
