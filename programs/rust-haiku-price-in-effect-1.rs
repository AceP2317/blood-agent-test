use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

struct PriceRow {
    part: String,
    from: String,
    min_qty: i64,
    cents: i64,
}

struct Order {
    id: String,
    part: String,
    date: String,
    qty: i64,
}

fn read_rows(path: &str) -> Vec<Vec<String>> {
    let bytes = fs::read(path).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let mut rows = Vec::new();
    let mut header_seen = false;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if !header_seen {
            header_seen = true;
            continue;
        }
        rows.push(line.split(',').map(|f| f.trim().to_string()).collect());
    }
    rows
}

fn field(r: &[String], i: usize) -> &str {
    r.get(i).map(|s| s.as_str()).unwrap_or("")
}

fn parse_int(s: &str) -> i64 {
    s.trim().parse().unwrap_or(0)
}

/// Parses a price such as "2.50" into integer cents.
fn parse_money(s: &str) -> i64 {
    let s = s.trim();
    let (neg, body) = if let Some(rest) = s.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = s.strip_prefix('+') {
        (false, rest)
    } else {
        (false, s)
    };
    let (ip, fp) = match body.find('.') {
        Some(i) => (&body[..i], &body[i + 1..]),
        None => (body, ""),
    };
    let whole: i64 = if ip.is_empty() { 0 } else { ip.parse().unwrap_or(0) };
    let mut frac = String::new();
    for ch in fp.chars().take(2) {
        frac.push(ch);
    }
    while frac.len() < 2 {
        frac.push('0');
    }
    let f: i64 = frac.parse().unwrap_or(0);
    let v = whole * 100 + f;
    if neg {
        -v
    } else {
        v
    }
}

fn format_money(c: i128) -> String {
    let sign = if c < 0 { "-" } else { "" };
    let a = c.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

/// True if price row `a` has a larger key (from, min_qty, file index) than row `b`.
fn beats(rows: &[PriceRow], a: usize, b: usize) -> bool {
    (rows[a].from.as_str(), rows[a].min_qty, a) > (rows[b].from.as_str(), rows[b].min_qty, b)
}

/// Fenwick tree (prefix max) update at 1-based position `i`.
fn fen_insert(tree: &mut [Option<usize>], mut i: usize, r: usize, rows: &[PriceRow]) {
    while i < tree.len() {
        match tree[i] {
            Some(c) if !beats(rows, r, c) => {}
            _ => tree[i] = Some(r),
        }
        i += i & i.wrapping_neg();
    }
}

/// Best row among positions 1..=p.
fn fen_query(tree: &[Option<usize>], mut i: usize, rows: &[PriceRow]) -> Option<usize> {
    let mut best: Option<usize> = None;
    while i > 0 {
        if let Some(c) = tree[i] {
            match best {
                Some(b) if !beats(rows, c, b) => {}
                _ => best = Some(c),
            }
        }
        i -= i & i.wrapping_neg();
    }
    best
}

fn main() {
    let price_raw = read_rows("prices.csv");
    let order_raw = read_rows("orders.csv");

    let prices: Vec<PriceRow> = price_raw
        .iter()
        .map(|r| PriceRow {
            part: field(r, 0).to_string(),
            from: field(r, 1).to_string(),
            min_qty: parse_int(field(r, 2)),
            cents: parse_money(field(r, 3)),
        })
        .collect();

    let orders: Vec<Order> = order_raw
        .iter()
        .map(|r| Order {
            id: field(r, 0).to_string(),
            part: field(r, 1).to_string(),
            date: field(r, 2).to_string(),
            qty: parse_int(field(r, 3)),
        })
        .collect();

    let mut price_groups: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, p) in prices.iter().enumerate() {
        price_groups.entry(p.part.as_str()).or_default().push(i);
    }
    let mut order_groups: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, o) in orders.iter().enumerate() {
        order_groups.entry(o.part.as_str()).or_default().push(i);
    }

    // Price chosen for each order (index into prices), if any.
    let mut chosen: Vec<Option<usize>> = vec![None; orders.len()];

    for (part, mut pidx) in price_groups {
        let mut oidx = match order_groups.remove(part) {
            Some(v) => v,
            None => continue,
        };
        pidx.sort_by(|&a, &b| prices[a].from.cmp(&prices[b].from));
        oidx.sort_by(|&a, &b| orders[a].date.cmp(&orders[b].date));

        let mut ms: Vec<i64> = pidx.iter().map(|&i| prices[i].min_qty).collect();
        ms.sort();
        ms.dedup();

        let mut tree: Vec<Option<usize>> = vec![None; ms.len() + 1];
        let mut ptr = 0usize;
        for &o in &oidx {
            let ord = &orders[o];
            // Insert all rows whose `from` is on or before this order's date.
            while ptr < pidx.len() && prices[pidx[ptr]].from.as_str() <= ord.date.as_str() {
                let r = pidx[ptr];
                let pos = ms.binary_search(&prices[r].min_qty).unwrap() + 1;
                fen_insert(&mut tree, pos, r, &prices);
                ptr += 1;
            }
            // Rows with min_qty <= qty form a prefix of the sorted distinct min_qty values.
            let p = ms.partition_point(|&m| m <= ord.qty);
            chosen[o] = fen_query(&tree, p, &prices);
        }
    }

    let mut out = String::new();
    let mut total: i128 = 0;
    let mut unpriced: u64 = 0;
    for (o, ord) in orders.iter().enumerate() {
        match chosen[o] {
            Some(pi) => {
                let cents = prices[pi].cents;
                let ext = cents as i128 * ord.qty as i128;
                total += ext;
                out.push_str(&format!(
                    "{},{},{},{}\n",
                    ord.id,
                    ord.part,
                    format_money(cents as i128),
                    format_money(ext)
                ));
            }
            None => {
                unpriced += 1;
                out.push_str(&format!("{},{},none,none\n", ord.id, ord.part));
            }
        }
    }
    out.push_str(&format!("total {}\n", format_money(total)));
    out.push_str(&format!("unpriced {}\n", unpriced));

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    let _ = handle.write_all(out.as_bytes());
    let _ = handle.flush();
}
