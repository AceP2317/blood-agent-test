use std::collections::HashMap;
use std::fs;

type Key = (String, String);

/// Reads a CSV file, skipping the header line and blank lines.
/// Each row is returned as trimmed fields.
fn rows(path: &str) -> Vec<Vec<String>> {
    let bytes = fs::read(path).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    let mut out = Vec::new();
    let mut header_seen = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if !header_seen {
            header_seen = true;
            continue;
        }
        out.push(line.split(',').map(|f| f.trim().to_string()).collect());
    }
    out
}

/// Formats an amount given in cents as dollars with exactly two decimals.
fn fmt_cents(v: i128) -> String {
    let sign = if v < 0 { "-" } else { "" };
    let a = v.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

fn main() {
    // part,bin -> (book qty, unit cost in cents)
    let mut book: HashMap<Key, (i128, i128)> = HashMap::new();
    for r in rows("book.csv") {
        if r.len() < 4 {
            continue;
        }
        let q: i128 = r[2].parse().unwrap_or(0);
        let c: i128 = r[3].parse().unwrap_or(0);
        book.insert((r[0].clone(), r[1].clone()), (q, c));
    }

    // part,bin -> counted total (all stages added together)
    let mut counts: HashMap<Key, i128> = HashMap::new();
    for r in rows("count.csv") {
        if r.len() < 3 {
            continue;
        }
        let q: i128 = r[2].parse().unwrap_or(0);
        *counts.entry((r[0].clone(), r[1].clone())).or_insert(0) += q;
    }

    // (value in cents, key, book qty, counted, difference)
    let mut known: Vec<(i128, Key, i128, i128, i128)> = Vec::new();
    // (key, counted) for pairs with no known cost
    let mut unknown: Vec<(Key, i128)> = Vec::new();

    for (key, &counted) in counts.iter() {
        match book.get(key) {
            Some(&(bq, cost)) => {
                let diff = counted - bq;
                if diff != 0 {
                    known.push((diff * cost, key.clone(), bq, counted, diff));
                }
            }
            None => {
                if counted != 0 {
                    unknown.push((key.clone(), counted));
                }
            }
        }
    }

    // Greatest absolute value first; ties by part, then bin.
    known.sort_by(|a, b| {
        b.0.abs()
            .cmp(&a.0.abs())
            .then_with(|| a.1.cmp(&b.1))
    });
    // Unknown-value pairs by part, then bin.
    unknown.sort_by(|a, b| a.0.cmp(&b.0));

    let mut out = String::new();
    let mut net: i128 = 0;

    for (value, key, bq, counted, diff) in &known {
        net += value;
        out.push_str(&format!(
            "{},{},{},{},{},{}\n",
            key.0,
            key.1,
            bq,
            counted,
            diff,
            fmt_cents(*value)
        ));
    }

    for (key, counted) in &unknown {
        out.push_str(&format!(
            "{},{},0,{},{},?\n",
            key.0, key.1, counted, counted
        ));
    }

    out.push_str(&format!("net {}\n", fmt_cents(net)));

    let uncounted = book.keys().filter(|k| !counts.contains_key(*k)).count();
    out.push_str(&format!("uncounted {}\n", uncounted));

    print!("{}", out);
}
