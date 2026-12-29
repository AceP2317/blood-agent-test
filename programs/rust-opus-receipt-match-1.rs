use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;

/// Splits one CSV row; a field that starts with a quote may contain commas.
fn split_row(row: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = row.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c != '"' {
                cur.push(c);
            } else if chars.peek() == Some(&'"') {
                chars.next();
                cur.push('"');
            } else {
                quoted = false;
            }
        } else if c == ',' {
            fields.push(std::mem::take(&mut cur));
        } else if c == '"' && cur.is_empty() {
            quoted = true;
        } else {
            cur.push(c);
        }
    }
    fields.push(cur);
    fields
}

/// Reads the data rows of a file, without the header and blank lines.
fn read_rows(name: &str, columns: usize) -> Vec<Vec<String>> {
    let bytes = std::fs::read(name).unwrap_or_else(|e| panic!("cannot read {}: {}", name, e));
    let text = String::from_utf8_lossy(&bytes);
    let rows: Vec<Vec<String>> = text
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(split_row)
        .collect();
    for r in &rows {
        assert!(r.len() >= columns, "bad row in {}: {:?}", name, r);
    }
    rows
}

fn num(s: &str) -> i128 {
    s.trim()
        .parse()
        .unwrap_or_else(|_| panic!("bad number: {:?}", s))
}

fn dollars(cents: i128) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let c = cents.abs();
    format!("{}{}.{:02}", sign, c / 100, c % 100)
}

fn main() {
    let mut left: BTreeMap<(String, i128), i128> = BTreeMap::new();
    for mut r in read_rows("receipts.csv", 3) {
        let (line, qty) = (num(&r[1]), num(&r[2]));
        *left.entry((r.swap_remove(0), line)).or_insert(0) += qty;
    }

    let mut out = String::new();
    // matched, short, no receipt: (count, cents)
    let mut totals = [(0u64, 0i128); 3];
    for mut r in read_rows("invoices.csv", 5) {
        let (line, qty, amount) = (num(&r[2]), num(&r[3]), num(&r[4]));
        let key = (std::mem::take(&mut r[1]), line);
        let id = &r[0];
        let kind = match left.get_mut(&key) {
            Some(q) if *q > 0 && *q >= qty => {
                *q -= qty;
                writeln!(out, "{}: matched", id).unwrap();
                0
            }
            Some(q) if *q > 0 => {
                writeln!(out, "{}: short {}", id, qty - *q).unwrap();
                *q = 0;
                1
            }
            _ => {
                writeln!(out, "{}: no receipt", id).unwrap();
                2
            }
        };
        totals[kind].0 += 1;
        totals[kind].1 += amount;
    }

    for (name, (count, cents)) in ["matched", "short", "no receipt"].iter().zip(totals) {
        writeln!(out, "{} {} {}", name, count, dollars(cents)).unwrap();
    }
    for ((po, line), q) in &left {
        if *q > 0 {
            writeln!(out, "left {} {} {}", po, line, q).unwrap();
        }
    }
    std::io::stdout()
        .write_all(out.as_bytes())
        .expect("cannot write output");
}
