use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};

/// Splits one CSV record, honouring double-quoted fields.
fn split(row: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = row.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c != '"' {
                field.push(c);
            } else if chars.peek() == Some(&'"') {
                chars.next();
                field.push('"');
            } else {
                quoted = false;
            }
        } else if c == '"' && field.is_empty() {
            quoted = true;
        } else if c == ',' {
            fields.push(std::mem::take(&mut field));
        } else {
            field.push(c);
        }
    }
    fields.push(field);
    fields
}

/// Reads the data rows of a file, without the header and blank lines.
fn rows(name: &str) -> io::Result<Vec<Vec<String>>> {
    let bytes = fs::read(name)?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(text
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(split)
        .collect())
}

fn num(s: &str) -> i128 {
    s.trim()
        .parse()
        .unwrap_or_else(|_| panic!("not a whole number: {:?}", s))
}

fn dollars(cents: i128) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let c = cents.abs();
    format!("{}{}.{:02}", sign, c / 100, c % 100)
}

fn main() -> io::Result<()> {
    let mut left: BTreeMap<(String, i128), i128> = BTreeMap::new();
    for r in rows("receipts.csv")? {
        *left.entry((r[0].clone(), num(&r[1]))).or_insert(0) += num(&r[2]);
    }

    let mut out = String::new();
    let names = ["matched", "short", "no receipt"];
    let mut totals = [(0u64, 0i128); 3];
    for r in rows("invoices.csv")? {
        let qty = num(&r[3]);
        let mut none = 0;
        let have = left
            .get_mut(&(r[1].clone(), num(&r[2])))
            .unwrap_or(&mut none);
        let kind = if *have <= 0 {
            out.push_str(&format!("{}: no receipt\n", r[0]));
            2
        } else if *have >= qty {
            *have -= qty;
            out.push_str(&format!("{}: matched\n", r[0]));
            0
        } else {
            out.push_str(&format!("{}: short {}\n", r[0], qty - *have));
            *have = 0;
            1
        };
        totals[kind].0 += 1;
        totals[kind].1 += num(&r[4]);
    }

    for (name, (count, cents)) in names.iter().zip(totals) {
        out.push_str(&format!("{} {} {}\n", name, count, dollars(cents)));
    }
    for ((po, line), qty) in &left {
        if *qty > 0 {
            out.push_str(&format!("left {} {} {}\n", po, line, qty));
        }
    }
    io::stdout().write_all(out.as_bytes())
}
