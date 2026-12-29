use std::fs;
use std::io::{self, Write};
use std::process;

struct Row {
    part: String,
    desc: String,
    on_hand: i128,
    daily_use: i128,
}

/// Splits one CSV line into fields. A field that starts with a double quote
/// runs to the closing quote; a doubled quote inside stands for one quote.
/// Unquoted fields run to the next comma.
fn split_fields(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut fields: Vec<String> = Vec::new();
    let mut i = 0usize;
    loop {
        let mut s = String::new();
        if i < n && chars[i] == '"' {
            i += 1;
            while i < n {
                if chars[i] == '"' {
                    if i + 1 < n && chars[i + 1] == '"' {
                        s.push('"');
                        i += 2;
                    } else {
                        i += 1;
                        break;
                    }
                } else {
                    s.push(chars[i]);
                    i += 1;
                }
            }
            // Skip anything between the closing quote and the next comma.
            while i < n && chars[i] != ',' {
                i += 1;
            }
        } else {
            while i < n && chars[i] != ',' {
                s.push(chars[i]);
                i += 1;
            }
        }
        fields.push(s);
        if i >= n {
            break;
        }
        // chars[i] is a comma; move past it.
        i += 1;
    }
    fields
}

fn parse_num(s: &str) -> i128 {
    s.trim().parse::<i128>().unwrap_or(0)
}

fn main() {
    let bytes = match fs::read("stock.csv") {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read stock.csv: {}", e);
            process::exit(1);
        }
    };
    let text_cow = String::from_utf8_lossy(&bytes);
    let mut text: &str = &text_cow;
    if let Some(t) = text.strip_prefix('\u{feff}') {
        text = t;
    }

    let mut lines = text.lines();
    // Skip the header line.
    let _ = lines.next();

    let mut rows: Vec<Row> = Vec::new();
    let mut total: usize = 0;

    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let f = split_fields(line);
        if f.len() < 4 {
            continue;
        }
        let len = f.len();
        let part = f[0].trim().to_string();
        let desc = if len == 4 {
            f[1].clone()
        } else {
            // Only reached if the description was left unquoted and held commas.
            f[1..len - 2].join(",")
        };
        let on_hand = parse_num(&f[len - 2]);
        let daily_use = parse_num(&f[len - 1]);
        total += 1;

        if daily_use <= 0 {
            continue;
        }
        let on_hand = if on_hand < 0 { 0 } else { on_hand };
        // Cover is on_hand / daily_use; it is under 10 when on_hand < 10 * daily_use.
        if on_hand < 10 * daily_use {
            rows.push(Row {
                part,
                desc,
                on_hand,
                daily_use,
            });
        }
    }

    // Least cover first, compared exactly by cross-multiplying; ties by part.
    rows.sort_by(|a, b| {
        let l = a.on_hand * b.daily_use;
        let r = b.on_hand * a.daily_use;
        l.cmp(&r).then_with(|| a.part.cmp(&b.part))
    });

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for r in &rows {
        // Truncate (not round) to one decimal place using integer division.
        let q = r.on_hand * 10 / r.daily_use;
        let _ = writeln!(out, "{}|{}|{}.{}", r.part, r.desc, q / 10, q % 10);
    }
    let _ = writeln!(out, "{} of {} parts under 10 days", rows.len(), total);
    let _ = out.flush();
}
