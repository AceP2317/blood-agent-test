use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;

/// Reads a CSV file and returns its data rows, without the header.
fn rows(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split(',').map(|f| f.trim()).collect())
        .collect()
}

fn parse_cents(s: &str) -> i128 {
    let (neg, body) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s),
    };
    let (whole, frac) = body.split_once('.').unwrap_or((body, "00"));
    let whole: i128 = if whole.is_empty() { 0 } else { whole.parse().expect("bad price") };
    let frac: i128 = frac.parse().expect("bad price");
    let v = whole * 100 + frac;
    if neg { -v } else { v }
}

fn money(v: i128) -> String {
    let sign = if v < 0 { "-" } else { "" };
    let a = v.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

struct Price<'a> {
    from: &'a str,
    min_qty: i128,
    cents: i128,
}

fn main() {
    let prices_text = std::fs::read_to_string("prices.csv").expect("cannot read prices.csv");
    let orders_text = std::fs::read_to_string("orders.csv").expect("cannot read orders.csv");

    let mut prices: HashMap<&str, Vec<Price>> = HashMap::new();
    for r in rows(&prices_text) {
        prices.entry(r[0]).or_default().push(Price {
            from: r[1],
            min_qty: r[2].parse().expect("bad min_qty"),
            cents: parse_cents(r[3]),
        });
    }
    // Lowest to highest priority; the stable sort keeps file order for ties.
    for list in prices.values_mut() {
        list.sort_by(|a, b| a.from.cmp(b.from).then(a.min_qty.cmp(&b.min_qty)));
    }

    let orders = rows(&orders_text);
    let qtys: Vec<i128> = orders.iter().map(|o| o[3].parse().expect("bad qty")).collect();

    let mut by_part: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, o) in orders.iter().enumerate() {
        by_part.entry(o[1]).or_default().push(i);
    }

    // For each part, go through its orders by date, adding prices as they come
    // into effect. A new row beats every earlier row whose min_qty is not
    // smaller, so those are dropped and the stack stays increasing in min_qty.
    let mut found: Vec<Option<i128>> = vec![None; orders.len()];
    for (part, mut idx) in by_part {
        let Some(list) = prices.get(part) else { continue };
        idx.sort_by_key(|&i| orders[i][2]);
        let mut stack: Vec<&Price> = Vec::new();
        let mut next = 0;
        for i in idx {
            while next < list.len() && list[next].from <= orders[i][2] {
                let p = &list[next];
                while stack.last().map_or(false, |t| t.min_qty >= p.min_qty) {
                    stack.pop();
                }
                stack.push(p);
                next += 1;
            }
            let n = stack.partition_point(|p| p.min_qty <= qtys[i]);
            if n > 0 {
                found[i] = Some(stack[n - 1].cents);
            }
        }
    }

    let mut out = String::new();
    let mut total: i128 = 0;
    let mut unpriced = 0usize;
    for (i, o) in orders.iter().enumerate() {
        match found[i] {
            Some(c) => {
                let ext = c * qtys[i];
                total += ext;
                writeln!(out, "{},{},{},{}", o[0], o[1], money(c), money(ext)).unwrap();
            }
            None => {
                unpriced += 1;
                writeln!(out, "{},{},none,none", o[0], o[1]).unwrap();
            }
        }
    }
    writeln!(out, "total {}", money(total)).unwrap();
    writeln!(out, "unpriced {}", unpriced).unwrap();
    std::io::stdout().write_all(out.as_bytes()).expect("cannot write output");
}
