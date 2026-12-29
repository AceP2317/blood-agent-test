// wrong: if c < 0 { "-" } else { "" }, c.abs() / 100 => "", c / 100
use std::collections::BTreeMap;
use std::fs::read_to_string;

fn money(c: i64) -> String {
    format!("{}{}.{:02}", if c < 0 { "-" } else { "" }, c.abs() / 100, c.abs() % 100)
}

fn main() {
    let book = read_to_string("book.csv").unwrap();
    let count = read_to_string("count.csv").unwrap();
    // part and bin -> book quantity, unit cost, counted quantity
    let mut t: BTreeMap<(&str, &str), (i64, Option<i64>, Option<i64>)> = BTreeMap::new();
    for line in book.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        t.insert((c[0], c[1]), (c[2].parse().unwrap(), Some(c[3].parse().unwrap()), None));
    }
    for line in count.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        let e = t.entry((c[0], c[1])).or_insert((0, None, None));
        e.2 = Some(e.2.unwrap_or(0) + c[2].parse::<i64>().unwrap());
    }
    let (mut known, mut unknown, mut net, mut missed) = (Vec::new(), Vec::new(), 0, 0);
    for ((p, b), (q, cost, counted)) in &t {
        match (counted, cost) {
            (None, _) => missed += 1,
            (Some(n), _) if n == q => {}
            (Some(n), Some(c)) => {
                let v = (n - q) * c;
                net += v;
                known.push((v, format!("{},{},{},{},{},{}", p, b, q, n, n - q, money(v))));
            }
            (Some(n), None) => unknown.push(format!("{},{},0,{},{},?", p, b, n, n)),
        }
    }
    known.sort_by_key(|x| -x.0.abs());
    for (_, line) in &known {
        println!("{}", line);
    }
    for line in &unknown {
        println!("{}", line);
    }
    println!("net {}\nuncounted {}", money(net), missed);
}
