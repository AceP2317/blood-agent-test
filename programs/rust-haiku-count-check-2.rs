use std::collections::{BTreeMap, HashMap};
use std::fs;

/// Reads a CSV file, skipping blank lines and the header row.
/// Each row is returned as trimmed fields.
fn read_rows(path: &str) -> Vec<Vec<String>> {
    let bytes = fs::read(path).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let fields: Vec<String> = line.split(',').map(|f| f.trim().to_string()).collect();
        if fields[0] == "part" {
            continue;
        }
        rows.push(fields);
    }
    rows
}

fn parse_int(s: &str) -> i128 {
    s.trim().parse::<i128>().unwrap_or(0)
}

/// Formats an amount in cents as dollars with exactly two decimal places.
fn fmt_cents(c: i128) -> String {
    let sign = if c < 0 { "-" } else { "" };
    let a = c.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

fn main() {
    // Book: (part, bin) -> (qty, unit_cost_cents)
    let mut book: HashMap<(String, String), (i128, i128)> = HashMap::new();
    for r in read_rows("book.csv") {
        if r.len() < 4 {
            continue;
        }
        book.insert(
            (r[0].clone(), r[1].clone()),
            (parse_int(&r[2]), parse_int(&r[3])),
        );
    }

    // Count: (part, bin) -> summed counted total. Every row creates an entry,
    // even with qty 0, so the keys are exactly the pairs that appear in count.csv.
    let mut counted: BTreeMap<(String, String), i128> = BTreeMap::new();
    for r in read_rows("count.csv") {
        if r.len() < 3 {
            continue;
        }
        *counted.entry((r[0].clone(), r[1].clone())).or_insert(0) += parse_int(&r[2]);
    }

    // (abs value, part, bin, book, counted, difference, value in cents)
    let mut known: Vec<(i128, String, String, i128, i128, i128, i128)> = Vec::new();
    // (part, bin, counted)
    let mut unknown: Vec<(String, String, i128)> = Vec::new();

    for ((part, bin), &c) in &counted {
        let key = (part.clone(), bin.clone());
        match book.get(&key) {
            Some(&(q, cost)) => {
                let d = c - q;
                if d == 0 {
                    continue;
                }
                let v = d * cost;
                known.push((v.abs(), part.clone(), bin.clone(), q, c, d, v));
            }
            None => {
                if c == 0 {
                    continue;
                }
                unknown.push((part.clone(), bin.clone(), c));
            }
        }
    }

    // Greatest absolute value first; ties by part, then bin.
    known.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });

    let mut out = String::new();
    let mut net: i128 = 0;
    for (_, part, bin, q, c, d, v) in &known {
        net += v;
        out.push_str(&format!(
            "{},{},{},{},{},{}\n",
            part,
            bin,
            q,
            c,
            d,
            fmt_cents(*v)
        ));
    }

    // `unknown` is already in ascending (part, bin) order because it came from a BTreeMap.
    for (part, bin, c) in &unknown {
        out.push_str(&format!("{},{},0,{},{},?\n", part, bin, c, c));
    }

    let uncounted = book
        .keys()
        .filter(|k| !counted.contains_key(*k))
        .count();

    out.push_str(&format!("net {}\n", fmt_cents(net)));
    out.push_str(&format!("uncounted {}\n", uncounted));

    print!("{}", out);
}
