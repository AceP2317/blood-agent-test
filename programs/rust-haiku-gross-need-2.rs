use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;

fn intern(ids: &mut HashMap<String, usize>, names: &mut Vec<String>, s: &str) -> usize {
    if let Some(&i) = ids.get(s) {
        return i;
    }
    let i = names.len();
    names.push(s.to_string());
    ids.insert(s.to_string(), i);
    i
}

fn main() {
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut names: Vec<String> = Vec::new();
    let mut edges: HashMap<(usize, usize), i128> = HashMap::new();
    let mut parents: HashSet<usize> = HashSet::new();

    // bom.csv: parent,child,qty (duplicate pairs are summed)
    let bom = fs::read_to_string("bom.csv").unwrap_or_default();
    for line in bom.lines() {
        let f: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
        if f.len() < 3 {
            continue;
        }
        let qty: i128 = match f[2].parse() {
            Ok(v) => v,
            Err(_) => continue, // header or junk
        };
        let p = intern(&mut ids, &mut names, f[0]);
        let c = intern(&mut ids, &mut names, f[1]);
        parents.insert(p);
        *edges.entry((p, c)).or_insert(0) += qty;
    }

    // demand.csv: part,qty (duplicate parts are summed)
    let demand = fs::read_to_string("demand.csv").unwrap_or_default();
    let mut dem: Vec<(usize, i128)> = Vec::new();
    for line in demand.lines() {
        let f: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
        if f.len() < 2 {
            continue;
        }
        let qty: i128 = match f[1].parse() {
            Ok(v) => v,
            Err(_) => continue, // header or junk
        };
        let p = intern(&mut ids, &mut names, f[0]);
        dem.push((p, qty));
    }

    let n = names.len();
    let mut adj: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    let mut indeg = vec![0usize; n];
    for (&(p, c), &q) in &edges {
        adj[p].push((c, q));
        indeg[c] += 1;
    }

    // Topological order (Kahn). The graph is a DAG.
    let mut order: Vec<usize> = Vec::with_capacity(n);
    for i in 0..n {
        if indeg[i] == 0 {
            order.push(i);
        }
    }
    let mut head = 0;
    while head < order.len() {
        let u = order[head];
        head += 1;
        for &(v, _) in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                order.push(v);
            }
        }
    }

    // cnt[v]: total units of v needed across all paths.
    // level[v]: longest number of steps from a demanded part (-1 = not reached).
    let mut cnt: Vec<i128> = vec![0; n];
    let mut level: Vec<i64> = vec![-1; n];
    for &(p, q) in &dem {
        cnt[p] += q;
        level[p] = 0;
    }
    for &u in &order {
        let cu = cnt[u];
        let lu = level[u];
        for &(v, q) in &adj[u] {
            cnt[v] += cu * q;
            if lu >= 0 && level[v] < lu + 1 {
                level[v] = lu + 1;
            }
        }
    }

    // Purchased parts (never a parent) that the demand reaches, sorted by name.
    let mut out: Vec<(&str, i128, i64)> = Vec::new();
    for id in 0..n {
        if !parents.contains(&id) && level[id] >= 0 {
            out.push((names[id].as_str(), cnt[id], level[id]));
        }
    }
    out.sort_by(|a, b| a.0.cmp(b.0));

    let mut s = String::new();
    for (name, q, l) in out {
        let _ = writeln!(s, "{},{},{}", name, q, l);
    }
    print!("{}", s);
}
