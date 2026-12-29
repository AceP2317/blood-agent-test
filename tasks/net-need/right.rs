// wrong: net * q => gross * q
use std::collections::{BTreeMap, HashMap};
use std::fs::read_to_string;

fn main() {
    let read = |name: &str| read_to_string(name).unwrap();
    let (bom, stock, demand) = (read("bom.csv"), read("stock.csv"), read("demand.csv"));
    let mut children: HashMap<&str, Vec<(&str, i64)>> = HashMap::new();
    let mut waiting: HashMap<&str, usize> = HashMap::new();
    for line in bom.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        children.entry(c[0]).or_default().push((c[1], c[2].parse().unwrap()));
        *waiting.entry(c[1]).or_insert(0) += 1;
        waiting.entry(c[0]).or_insert(0);
    }
    let shelf: HashMap<&str, i64> = stock.lines().skip(1).map(|l| l.split_once(',').unwrap()).map(|(p, q)| (p, q.parse().unwrap())).collect();
    let mut need: BTreeMap<&str, i64> = BTreeMap::new();
    for line in demand.lines().skip(1) {
        let (p, q) = line.split_once(',').unwrap();
        *need.entry(p).or_insert(0) += q.parse::<i64>().unwrap();
        waiting.entry(p).or_insert(0);
    }
    let mut ready: Vec<&str> = waiting.iter().filter(|(_, n)| **n == 0).map(|(p, _)| *p).collect();
    while let Some(p) = ready.pop() {
        let gross = *need.get(p).unwrap_or(&0);
        let net = (gross - shelf.get(p).unwrap_or(&0)).max(0);
        for (c, q) in children.get(p).map(|v| v.as_slice()).unwrap_or(&[]) {
            *need.entry(c).or_insert(0) += net * q;
            let w = waiting.get_mut(c).unwrap();
            *w -= 1;
            if *w == 0 {
                ready.push(c);
            }
        }
    }
    for (p, gross) in need.iter().filter(|(_, g)| **g > 0) {
        let taken = (*gross).min(*shelf.get(p).unwrap_or(&0));
        println!("{} gross {} stock {} net {}", p, gross, taken, gross - taken);
    }
}
