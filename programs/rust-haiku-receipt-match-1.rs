use std::collections::HashMap;
use std::fs;

fn cents_str(c: i64) -> String {
    let sign = if c < 0 { "-" } else { "" };
    let a = c.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

fn read_rows(path: &str) -> Vec<Vec<String>> {
    let raw = fs::read_to_string(path).unwrap_or_default();
    let text = raw.trim_start_matches('\u{feff}');
    text.lines()
        .skip(1)
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.split(',').map(|s| s.trim().to_string()).collect())
        .collect()
}

fn main() {
    // Quantity received per (po, line), summed over all receipt rows.
    let mut remaining: HashMap<(String, String), i64> = HashMap::new();
    for r in read_rows("receipts.csv") {
        if r.len() < 3 {
            continue;
        }
        let q: i64 = r[2].parse().unwrap_or(0);
        *remaining
            .entry((r[0].clone(), r[1].clone()))
            .or_insert(0) += q;
    }

    let mut out = String::new();

    let mut matched = (0i64, 0i64);
    let mut short = (0i64, 0i64);
    let mut no_receipt = (0i64, 0i64);

    for r in read_rows("invoices.csv") {
        if r.len() < 5 {
            continue;
        }
        let invoice = &r[0];
        let key = (r[1].clone(), r[2].clone());
        let qty: i64 = r[3].parse().unwrap_or(0);
        let amount: i64 = r[4].parse().unwrap_or(0);

        let left = remaining.get(&key).copied().unwrap_or(0);

        if left <= 0 {
            out.push_str(&format!("{}: no receipt\n", invoice));
            no_receipt.0 += 1;
            no_receipt.1 += amount;
        } else if left >= qty {
            out.push_str(&format!("{}: matched\n", invoice));
            remaining.insert(key, left - qty);
            matched.0 += 1;
            matched.1 += amount;
        } else {
            out.push_str(&format!("{}: short {}\n", invoice, qty - left));
            remaining.insert(key, 0);
            short.0 += 1;
            short.1 += amount;
        }
    }

    out.push_str(&format!("matched {} {}\n", matched.0, cents_str(matched.1)));
    out.push_str(&format!("short {} {}\n", short.0, cents_str(short.1)));
    out.push_str(&format!(
        "no receipt {} {}\n",
        no_receipt.0,
        cents_str(no_receipt.1)
    ));

    let mut left: Vec<(String, String, i64)> = remaining
        .into_iter()
        .filter(|(_, v)| *v > 0)
        .map(|((po, line), v)| (po, line, v))
        .collect();
    left.sort_by(|a, b| {
        let na = a.1.parse::<i64>().ok();
        let nb = b.1.parse::<i64>().ok();
        a.0.cmp(&b.0)
            .then(na.cmp(&nb))
            .then(a.1.cmp(&b.1))
    });
    for (po, line, qty) in left {
        out.push_str(&format!("left {} {} {}\n", po, line, qty));
    }

    print!("{}", out);
}
