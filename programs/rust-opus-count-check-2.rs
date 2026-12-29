use std::cmp::Reverse;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;

fn num(s: &str) -> i128 {
    s.trim().parse().expect("bad number")
}

fn dollars(cents: i128) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let a = cents.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

/// Data rows of a file, without the header and blank lines.
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split(',').collect())
}

fn main() {
    let book_text = fs::read_to_string("book.csv").expect("cannot read book.csv");
    let count_text = fs::read_to_string("count.csv").expect("cannot read count.csv");

    let mut book: HashMap<(&str, &str), (i128, i128)> = HashMap::new();
    for f in rows(&book_text) {
        book.insert((f[0], f[1]), (num(f[2]), num(f[3])));
    }
    let mut counts: HashMap<(&str, &str), i128> = HashMap::new();
    for f in rows(&count_text) {
        *counts.entry((f[0], f[1])).or_insert(0) += num(f[2]);
    }

    let uncounted = book.keys().filter(|k| !counts.contains_key(*k)).count();

    // (part and bin, book, counted, value in cents if known)
    let mut lines = Vec::new();
    let mut net: i128 = 0;
    for (&key, &counted) in &counts {
        let (qty, cost) = match book.get(&key) {
            Some(&(q, c)) => (q, Some(c)),
            None => (0, None),
        };
        let diff = counted - qty;
        if diff == 0 {
            continue;
        }
        let value = cost.map(|c| c * diff);
        net += value.unwrap_or(0);
        lines.push((key, qty, counted, value));
    }
    lines.sort_by_key(|&(key, _, _, value)| {
        (value.is_none(), Reverse(value.unwrap_or(0).abs()), key)
    });

    let mut out = String::new();
    for ((part, bin), qty, counted, value) in lines {
        let v = value.map_or_else(|| "?".to_string(), dollars);
        writeln!(out, "{},{},{},{},{},{}", part, bin, qty, counted, counted - qty, v).unwrap();
    }
    writeln!(out, "net {}", dollars(net)).unwrap();
    writeln!(out, "uncounted {}", uncounted).unwrap();
    std::io::stdout()
        .write_all(out.as_bytes())
        .expect("cannot write output");
}
