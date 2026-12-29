use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

/// Returns the id of a part, creating a new one the first time it is seen.
fn intern<'a>(name: &'a str, ids: &mut HashMap<&'a str, usize>, names: &mut Vec<&'a str>) -> usize {
    *ids.entry(name).or_insert_with(|| {
        names.push(name);
        names.len() - 1
    })
}

/// The data rows of a CSV file: header and blank lines are skipped.
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split(',').collect())
}

fn parse_qty(field: &str) -> i128 {
    field.trim().parse().expect("bad quantity")
}

fn main() {
    let bom = fs::read_to_string("bom.csv").expect("cannot read bom.csv");
    let demand = fs::read_to_string("demand.csv").expect("cannot read demand.csv");

    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut names: Vec<&str> = Vec::new();

    let mut edges: Vec<(usize, usize, i128)> = Vec::new();
    for f in rows(&bom) {
        let p = intern(f[0], &mut ids, &mut names);
        let c = intern(f[1], &mut ids, &mut names);
        edges.push((p, c, parse_qty(f[2])));
    }
    let mut wanted: Vec<(usize, i128)> = Vec::new();
    for f in rows(&demand) {
        let p = intern(f[0], &mut ids, &mut names);
        wanted.push((p, parse_qty(f[1])));
    }

    let n = names.len();
    let mut children: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    let mut pending = vec![0usize; n];
    for &(p, c, q) in &edges {
        children[p].push((c, q));
        pending[c] += 1;
    }

    let mut total = vec![0i128; n];
    // None means the demand does not reach the part.
    let mut level: Vec<Option<u32>> = vec![None; n];
    for &(p, q) in &wanted {
        total[p] += q;
        level[p] = Some(0);
    }

    // Topological order: a part is handled only once all its parents are done.
    let mut ready: Vec<usize> = (0..n).filter(|&i| pending[i] == 0).collect();
    while let Some(p) = ready.pop() {
        for &(c, q) in &children[p] {
            if let Some(l) = level[p] {
                total[c] += total[p] * q;
                level[c] = level[c].max(Some(l + 1));
            }
            pending[c] -= 1;
            if pending[c] == 0 {
                ready.push(c);
            }
        }
    }

    let mut result: Vec<(&str, i128, u32)> = (0..n)
        .filter(|&i| children[i].is_empty())
        .filter_map(|i| level[i].map(|l| (names[i], total[i], l)))
        .collect();
    result.sort_unstable();

    let mut out = String::new();
    for (name, qty, l) in result {
        out.push_str(&format!("{},{},{}\n", name, qty, l));
    }
    io::stdout().write_all(out.as_bytes()).expect("cannot write output");
}
