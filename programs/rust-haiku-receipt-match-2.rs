use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

fn read_input(name: &str) -> String {
    let text = fs::read_to_string(name)
        .unwrap_or_else(|e| panic!("cannot read {}: {}", name, e));
    text.trim_start_matches('\u{feff}').to_string()
}

fn fmt_cents(c: i64) -> String {
    let sign = if c < 0 { "-" } else { "" };
    let a = c.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

fn cmp_line(a: &str, b: &str) -> std::cmp::Ordering {
    match (a.parse::<i64>(), b.parse::<i64>()) {
        (Ok(x), Ok(y)) => x.cmp(&y),
        _ => a.cmp(b),
    }
}

fn main() {
    // Quantity received per (po, line), summed over all receipt rows.
    let receipts = read_input("receipts.csv");
    let mut left: HashMap<(String, String), i64> = HashMap::new();
    for row in receipts.lines().skip(1) {
        let row = row.trim();
        if row.is_empty() {
            continue;
        }
        let f: Vec<&str> = row.split(',').map(|s| s.trim()).collect();
        if f.len() < 3 {
            continue;
        }
        let qty: i64 = f[2]
            .parse()
            .unwrap_or_else(|_| panic!("bad receipt qty: {}", row));
        *left
            .entry((f[0].to_string(), f[1].to_string()))
            .or_insert(0) += qty;
    }

    let invoices = read_input("invoices.csv");
    let mut out = String::new();

    // Per status: (count, total cents)
    let mut matched = (0i64, 0i64);
    let mut short = (0i64, 0i64);
    let mut no_receipt = (0i64, 0i64);

    for row in invoices.lines().skip(1) {
        let row = row.trim();
        if row.is_empty() {
            continue;
        }
        let f: Vec<&str> = row.split(',').map(|s| s.trim()).collect();
        if f.len() < 5 {
            continue;
        }
        let invoice = f[0];
        let key = (f[1].to_string(), f[2].to_string());
        let qty: i64 = f[3]
            .parse()
            .unwrap_or_else(|_| panic!("bad invoice qty: {}", row));
        let amount: i64 = f[4]
            .parse()
            .unwrap_or_else(|_| panic!("bad invoice amount: {}", row));

        let avail = left.get(&key).cloned().unwrap_or(0);
        let status;
        if avail <= 0 {
            status = "no receipt".to_string();
            no_receipt.0 += 1;
            no_receipt.1 += amount;
        } else if avail >= qty {
            status = "matched".to_string();
            left.insert(key, avail - qty);
            matched.0 += 1;
            matched.1 += amount;
        } else {
            status = format!("short {}", qty - avail);
            left.insert(key, 0);
            short.0 += 1;
            short.1 += amount;
        }
        out.push_str(&format!("{}: {}\n", invoice, status));
    }

    out.push_str(&format!("matched {} {}\n", matched.0, fmt_cents(matched.1)));
    out.push_str(&format!("short {} {}\n", short.0, fmt_cents(short.1)));
    out.push_str(&format!(
        "no receipt {} {}\n",
        no_receipt.0,
        fmt_cents(no_receipt.1)
    ));

    let mut rest: Vec<(String, String, i64)> = left
        .into_iter()
        .filter(|(_, q)| *q > 0)
        .map(|((po, line), q)| (po, line, q))
        .collect();
    rest.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| cmp_line(&a.1, &b.1)));
    for (po, line, q) in rest {
        out.push_str(&format!("left {} {} {}\n", po, line, q));
    }

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
    handle.flush().unwrap();
}
