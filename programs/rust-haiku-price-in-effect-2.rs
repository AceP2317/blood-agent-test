use std::collections::HashMap;
use std::fs;

// A price row: (from, min_qty, file index, price in cents).
// Tuple ordering is exactly the selection rule: latest `from`, then greatest
// `min_qty`, then last in the file (file index is unique, so it decides ties).
type PriceKey = (i64, i128, usize, i128);

fn parse_date(s: &str) -> i64 {
    let mut it = s.trim().split('-');
    let y: i64 = it.next().unwrap().trim().parse().unwrap();
    let m: i64 = it.next().unwrap().trim().parse().unwrap();
    let d: i64 = it.next().unwrap().trim().parse().unwrap();
    y * 10000 + m * 100 + d
}

// Parses a decimal price such as "3.00" into integer cents.
fn parse_cents(s: &str) -> i128 {
    let s = s.trim();
    let (neg, s) = if let Some(r) = s.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = s.strip_prefix('+') {
        (false, r)
    } else {
        (false, s)
    };
    let (ip, fp) = match s.find('.') {
        Some(p) => (&s[..p], &s[p + 1..]),
        None => (s, ""),
    };
    let int_val: i128 = if ip.is_empty() { 0 } else { ip.parse().unwrap() };
    let fb = fp.as_bytes();
    let mut frac: i128 = 0;
    for i in 0..2 {
        frac *= 10;
        if i < fb.len() {
            frac += (fb[i] - b'0') as i128;
        }
    }
    let v = int_val * 100 + frac;
    if neg {
        -v
    } else {
        v
    }
}

fn fmt_cents(v: i128) -> String {
    let sign = if v < 0 { "-" } else { "" };
    let a = v.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

// Non-empty lines after the header line.
fn data_lines(text: &str) -> Vec<&str> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .skip(1)
        .collect()
}

// Answers every order query for one part.
// rows: price rows of the part; queries: (date, qty, order index).
fn solve(rows: &mut Vec<PriceKey>, queries: &mut Vec<(i64, i128, usize)>, results: &mut [Option<i128>]) {
    rows.sort();
    queries.sort();

    // Compressed, sorted list of distinct min_qty values for this part.
    let mut mins: Vec<i128> = rows.iter().map(|r| r.1).collect();
    mins.sort();
    mins.dedup();
    let n = mins.len();

    // Fenwick tree for prefix maximum over min_qty positions.
    let mut tree: Vec<Option<PriceKey>> = vec![None; n + 1];

    let mut ptr = 0;
    for &(d, q, oi) in queries.iter() {
        // Insert every price row whose `from` is on or before this order's date.
        while ptr < rows.len() && rows[ptr].0 <= d {
            let r = rows[ptr];
            let cand = Some(r);
            let mut i = mins.binary_search(&r.1).unwrap() + 1;
            while i <= n {
                if cand > tree[i] {
                    tree[i] = cand;
                }
                i += i & i.wrapping_neg();
            }
            ptr += 1;
        }
        // Prefix of min_qty values that are at most the order's qty.
        let k = mins.partition_point(|&m| m <= q);
        let mut best: Option<PriceKey> = None;
        let mut i = k;
        while i > 0 {
            if tree[i] > best {
                best = tree[i];
            }
            i &= i - 1;
        }
        results[oi] = best.map(|r| r.3);
    }
}

fn main() {
    let prices_text = fs::read_to_string("prices.csv").expect("cannot read prices.csv");
    let orders_text = fs::read_to_string("orders.csv").expect("cannot read orders.csv");

    // Group price rows by part.
    let mut part_ids: HashMap<String, usize> = HashMap::new();
    let mut part_rows: Vec<Vec<PriceKey>> = Vec::new();
    for (idx, line) in data_lines(&prices_text).iter().enumerate() {
        let f: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
        let pid = match part_ids.get(f[0]) {
            Some(&p) => p,
            None => {
                let p = part_rows.len();
                part_ids.insert(f[0].to_string(), p);
                part_rows.push(Vec::new());
                p
            }
        };
        let from = parse_date(f[1]);
        let min_qty: i128 = f[2].parse().unwrap();
        let price = parse_cents(f[3]);
        part_rows[pid].push((from, min_qty, idx, price));
    }

    // Read orders and queue them under their part.
    let order_lines = data_lines(&orders_text);
    let n_orders = order_lines.len();
    let mut order_ids: Vec<String> = Vec::with_capacity(n_orders);
    let mut order_parts: Vec<String> = Vec::with_capacity(n_orders);
    let mut order_qtys: Vec<i128> = Vec::with_capacity(n_orders);
    let mut queries: Vec<Vec<(i64, i128, usize)>> = vec![Vec::new(); part_rows.len()];
    for (oi, line) in order_lines.iter().enumerate() {
        let f: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
        let qty: i128 = f[3].parse().unwrap();
        order_ids.push(f[0].to_string());
        order_parts.push(f[1].to_string());
        order_qtys.push(qty);
        if let Some(&pid) = part_ids.get(f[1]) {
            queries[pid].push((parse_date(f[2]), qty, oi));
        }
    }

    let mut results: Vec<Option<i128>> = vec![None; n_orders];
    for pid in 0..part_rows.len() {
        solve(&mut part_rows[pid], &mut queries[pid], &mut results);
    }

    let mut out = String::new();
    let mut total: i128 = 0;
    let mut unpriced: usize = 0;
    for oi in 0..n_orders {
        match results[oi] {
            Some(price) => {
                let ext = price * order_qtys[oi];
                total += ext;
                out.push_str(&format!(
                    "{},{},{},{}\n",
                    order_ids[oi],
                    order_parts[oi],
                    fmt_cents(price),
                    fmt_cents(ext)
                ));
            }
            None => {
                unpriced += 1;
                out.push_str(&format!("{},{},none,none\n", order_ids[oi], order_parts[oi]));
            }
        }
    }
    out.push_str(&format!("total {}\n", fmt_cents(total)));
    out.push_str(&format!("unpriced {}\n", unpriced));
    print!("{}", out);
}
