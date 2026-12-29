// wrong: (p.0, p.1) >= (b.0, b.1) => (p.0, p.1) > (b.0, b.1)
use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let prices = read_to_string("prices.csv").unwrap();
    let orders = read_to_string("orders.csv").unwrap();
    let mut by: HashMap<&str, Vec<(&str, i64, &str)>> = HashMap::new();
    for line in prices.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        by.entry(c[0]).or_default().push((c[1], c[2].parse().unwrap(), c[3]));
    }
    let (mut total, mut missing) = (0, 0);
    for line in orders.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        let qty: i64 = c[3].parse().unwrap();
        let mut best: Option<(&str, i64, &str)> = None;
        for p in by.get(c[1]).map(|v| v.as_slice()).unwrap_or(&[]) {
            if p.0 <= c[2] && p.1 <= qty && best.map_or(true, |b| (p.0, p.1) >= (b.0, b.1)) {
                best = Some(*p);
            }
        }
        match best {
            None => {
                missing += 1;
                println!("{},{},none,none", c[0], c[1]);
            }
            Some(p) => {
                let cents = p.2.replace('.', "").parse::<i64>().unwrap() * qty;
                total += cents;
                println!("{},{},{},{}.{:02}", c[0], c[1], p.2, cents / 100, cents % 100);
            }
        }
    }
    println!("total {}.{:02}\nunpriced {}", total / 100, total % 100, missing);
}
