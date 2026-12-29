use std::collections::HashMap;
use std::io::Write;

/// Replaces quoted names with `"*"` and then digit runs with `#`.
fn shape(msg: &[u8]) -> Vec<u8> {
    let mut quoted = Vec::with_capacity(msg.len());
    let mut rest = msg;
    while let Some(open) = rest.iter().position(|&b| b == b'"') {
        let after = &rest[open + 1..];
        match after.iter().position(|&b| b == b'"') {
            Some(close) => {
                quoted.extend_from_slice(&rest[..open]);
                quoted.extend_from_slice(b"\"*\"");
                rest = &after[close + 1..];
            }
            None => break,
        }
    }
    quoted.extend_from_slice(rest);

    let mut out = Vec::with_capacity(quoted.len());
    let mut in_digits = false;
    for &b in &quoted {
        if b.is_ascii_digit() {
            if !in_digits {
                out.push(b'#');
            }
            in_digits = true;
        } else {
            out.push(b);
            in_digits = false;
        }
    }
    out
}

fn main() {
    let data = std::fs::read("app.log").expect("cannot read app.log");
    let mut counts: HashMap<(Vec<u8>, &[u8]), u64> = HashMap::new();

    for line in data.split(|&b| b == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let mut parts = line.splitn(3, |&b| b == b' ');
        let _time = parts.next();
        let level = match parts.next() {
            Some(l) if l == b"WARN" || l == b"ERROR" => l,
            _ => continue,
        };
        let msg = parts.next().unwrap_or(b"");
        *counts.entry((shape(msg), level)).or_insert(0) += 1;
    }

    let mut groups: Vec<_> = counts.into_iter().collect();
    // Greatest count first, then shape, then level.
    groups.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut out = Vec::new();
    for ((shape, level), count) in groups.iter().take(5) {
        out.extend_from_slice(format!("{:>5} ", count).as_bytes());
        out.extend_from_slice(level);
        out.push(b' ');
        out.extend_from_slice(shape);
        out.push(b'\n');
    }
    std::io::stdout().write_all(&out).expect("cannot write output");
}
