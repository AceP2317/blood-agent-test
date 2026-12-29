use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

const BLOCK: usize = 128;

struct Row {
    from: String,
    min_qty: i128,
    index: usize,
    cents: i128,
}

/// The price rows of one part, sorted so that the preferred row comes last.
struct Part {
    rows: Vec<Row>,
    /// Smallest `min_qty` in each block of BLOCK rows, to skip whole blocks.
    block_min: Vec<i128>,
}

impl Part {
    fn new(mut rows: Vec<Row>) -> Part {
        rows.sort_by(|a, b| {
            (a.from.as_str(), a.min_qty, a.index).cmp(&(b.from.as_str(), b.min_qty, b.index))
        });
        let block_min = rows
            .chunks(BLOCK)
            .map(|c| c.iter().map(|r| r.min_qty).min().unwrap())
            .collect();
        Part { rows, block_min }
    }

    fn price(&self, date: &str, qty: i128) -> Option<i128> {
        let mut end = self.rows.partition_point(|r| r.from.as_str() <= date);
        while end > 0 {
            let block = (end - 1) / BLOCK;
            let start = block * BLOCK;
            if self.block_min[block] <= qty {
                let found = self.rows[start..end].iter().rev().find(|r| r.min_qty <= qty);
                if let Some(r) = found {
                    return Some(r.cents);
                }
            }
            end = start;
        }
        None
    }
}

fn parse_cents(s: &str) -> i128 {
    let (negative, digits) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s),
    };
    let (whole, frac) = digits.split_once('.').expect("price without decimals");
    assert!(frac.len() == 2, "price must have two decimals");
    let whole: i128 = whole.parse().expect("bad price");
    let frac: i128 = frac.parse().expect("bad price");
    let cents = whole * 100 + frac;
    if negative {
        -cents
    } else {
        cents
    }
}

fn format_cents(v: i128) -> String {
    let sign = if v < 0 { "-" } else { "" };
    let a = v.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

/// The four fields of every data row, without the header and blank lines.
fn records(text: &str) -> impl Iterator<Item = [&str; 4]> {
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let mut f = l.split(',').map(str::trim);
            let mut next = || f.next().expect("missing field");
            [next(), next(), next(), next()]
        })
}

fn main() {
    let prices = fs::read_to_string("prices.csv").expect("cannot read prices.csv");
    let orders = fs::read_to_string("orders.csv").expect("cannot read orders.csv");

    let mut grouped: HashMap<&str, Vec<Row>> = HashMap::new();
    for (index, [part, from, min_qty, price]) in records(&prices).enumerate() {
        grouped.entry(part).or_default().push(Row {
            from: from.to_string(),
            min_qty: min_qty.parse().expect("bad min_qty"),
            index,
            cents: parse_cents(price),
        });
    }
    let parts: HashMap<&str, Part> = grouped
        .into_iter()
        .map(|(name, rows)| (name, Part::new(rows)))
        .collect();

    let mut out = String::new();
    let mut total: i128 = 0;
    let mut unpriced = 0usize;
    for [order, part, date, qty] in records(&orders) {
        let qty: i128 = qty.parse().expect("bad qty");
        match parts.get(part).and_then(|p| p.price(date, qty)) {
            Some(cents) => {
                let extended = cents * qty;
                total += extended;
                out.push_str(&format!(
                    "{},{},{},{}\n",
                    order,
                    part,
                    format_cents(cents),
                    format_cents(extended)
                ));
            }
            None => {
                unpriced += 1;
                out.push_str(&format!("{},{},none,none\n", order, part));
            }
        }
    }
    out.push_str(&format!("total {}\nunpriced {}\n", format_cents(total), unpriced));
    io::stdout().write_all(out.as_bytes()).expect("cannot write output");
}
