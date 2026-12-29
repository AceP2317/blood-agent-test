use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

/// Reads a CSV file and returns its data rows, without the header or blank lines.
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split(',').map(|f| f.trim()).collect())
}

fn read(name: &str) -> String {
    fs::read_to_string(name).unwrap_or_else(|e| panic!("cannot read {}: {}", name, e))
}

fn num(s: &str) -> i128 {
    s.parse().unwrap_or_else(|_| panic!("bad number: {:?}", s))
}

#[derive(Default)]
struct Parts<'a> {
    ids: HashMap<&'a str, usize>,
    names: Vec<&'a str>,
}

impl<'a> Parts<'a> {
    fn id(&mut self, name: &'a str) -> usize {
        if let Some(&i) = self.ids.get(name) {
            return i;
        }
        let i = self.names.len();
        self.ids.insert(name, i);
        self.names.push(name);
        i
    }
}

fn main() {
    let bom = read("bom.csv");
    let stock_text = read("stock.csv");
    let demand = read("demand.csv");

    let mut parts = Parts::default();
    let edges: Vec<(usize, usize, i128)> = rows(&bom)
        .map(|r| (parts.id(r[0]), parts.id(r[1]), num(r[2])))
        .collect();
    let stock_rows: Vec<(usize, i128)> = rows(&stock_text)
        .map(|r| (parts.id(r[0]), num(r[1])))
        .collect();
    let demand_rows: Vec<(usize, i128)> = rows(&demand)
        .map(|r| (parts.id(r[0]), num(r[1])))
        .collect();

    let n = parts.names.len();
    let mut children: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    let mut waiting = vec![0usize; n];
    for (p, c, q) in edges {
        children[p].push((c, q));
        waiting[c] += 1;
    }
    let mut stock = vec![0i128; n];
    for (p, q) in stock_rows {
        stock[p] += q;
    }
    let mut gross = vec![0i128; n];
    for (p, q) in demand_rows {
        gross[p] += q;
    }

    // Topological order: a part is handled only once all its parents are done,
    // so its gross need is complete before stock is taken.
    let mut net = vec![0i128; n];
    let mut ready: Vec<usize> = (0..n).filter(|&i| waiting[i] == 0).collect();
    while let Some(p) = ready.pop() {
        net[p] = (gross[p] - stock[p]).max(0);
        for &(c, q) in &children[p] {
            gross[c] += net[p] * q;
            waiting[c] -= 1;
            if waiting[c] == 0 {
                ready.push(c);
            }
        }
    }

    let mut order: Vec<usize> = (0..n).filter(|&i| gross[i] > 0).collect();
    order.sort_by_key(|&i| parts.names[i]);
    let mut out = String::new();
    for i in order {
        out.push_str(&format!(
            "{} gross {} stock {} net {}\n",
            parts.names[i],
            gross[i],
            gross[i] - net[i],
            net[i]
        ));
    }
    io::stdout().write_all(out.as_bytes()).unwrap();
}
