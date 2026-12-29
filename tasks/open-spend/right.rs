// wrong: (t + 50) / 100 => t / 100
use std::collections::HashMap;
use std::fs::read_to_string;

fn price(t: &str) -> i64 {
    let (whole, part) = t.split_once('.').unwrap_or((t, ""));
    whole.parse::<i64>().unwrap() * 10000 + format!("{:0<4}", part).parse::<i64>().unwrap()
}

fn money(t: i64) -> String {
    let c = (t + 50) / 100;
    format!("{}.{:02}", c / 100, c % 100)
}

fn main() {
    let text = read_to_string("lines.csv").unwrap();
    let mut by: HashMap<&str, (i64, i64)> = HashMap::new();
    for line in text.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        let c: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
        if c[5] == "open" {
            let e = by.entry(c[2]).or_insert((0, 0));
            e.0 += 1;
            e.1 += c[3].parse::<i64>().unwrap() * price(c[4]);
        }
    }
    let mut v: Vec<(&str, i64, i64)> = by.into_iter().map(|(k, (n, t))| (k, n, t)).collect();
    v.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(b.0)));
    for (k, n, t) in &v {
        println!("{},{},{}", k, n, money(*t));
    }
    println!("TOTAL,{},{}", v.iter().map(|x| x.1).sum::<i64>(), money(v.iter().map(|x| x.2).sum()));
}
