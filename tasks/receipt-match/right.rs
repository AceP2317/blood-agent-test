// wrong: if q > 0 => if q != 0
use std::collections::BTreeMap;
use std::fs::read_to_string;

fn main() {
    let receipts = read_to_string("receipts.csv").unwrap();
    let invoices = read_to_string("invoices.csv").unwrap();
    let mut left: BTreeMap<(&str, i64), i64> = BTreeMap::new();
    for line in receipts.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        *left.entry((c[0], c[1].parse().unwrap())).or_insert(0) += c[2].parse::<i64>().unwrap();
    }
    let mut sums = [("matched", 0, 0), ("short", 0, 0), ("no receipt", 0, 0)];
    for line in invoices.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        let want: i64 = c[3].parse().unwrap();
        let have = left.entry((c[1], c[2].parse().unwrap())).or_insert(0);
        let k = if *have >= want {
            *have -= want;
            println!("{}: matched", c[0]);
            0
        } else if *have > 0 {
            println!("{}: short {}", c[0], want - *have);
            *have = 0;
            1
        } else {
            println!("{}: no receipt", c[0]);
            2
        };
        sums[k].1 += 1;
        sums[k].2 += c[4].parse::<i64>().unwrap();
    }
    for (name, n, cents) in sums {
        println!("{} {} {}.{:02}", name, n, cents / 100, cents % 100);
    }
    for ((po, line), q) in left {
        if q > 0 {
            println!("left {} {} {}", po, line, q);
        }
    }
}
