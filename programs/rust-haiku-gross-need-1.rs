use std::collections::HashMap;
use std::fs;

/// Reads a CSV file, skipping the header line and any blank lines.
/// Returns each row as a vector of trimmed fields. A missing file yields no rows.
fn read_rows(path: &str) -> Vec<Vec<String>> {
    let bytes = fs::read(path).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    let mut rows = Vec::new();
    let mut header_skipped = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if !header_skipped {
            header_skipped = true;
            continue;
        }
        rows.push(line.split(',').map(|s| s.trim().to_string()).collect());
    }
    rows
}

/// Returns the index for a part name, registering it if it is new.
fn get_id(map: &mut HashMap<String, usize>, names: &mut Vec<String>, s: &str) -> usize {
    if let Some(&i) = map.get(s) {
        return i;
    }
    let i = names.len();
    names.push(s.to_string());
    map.insert(s.to_string(), i);
    i
}

fn main() {
    let bom = read_rows("bom.csv");
    let dem = read_rows("demand.csv");

    let mut map: HashMap<String, usize> = HashMap::new();
    let mut names: Vec<String> = Vec::new();

    // BOM edges: (parent, child, qty). Duplicate pairs stay as separate edges,
    // which is equivalent to adding their quantities.
    let mut edges: Vec<(usize, usize, i128)> = Vec::with_capacity(bom.len());
    for r in &bom {
        if r.len() < 3 {
            continue;
        }
        let p = get_id(&mut map, &mut names, &r[0]);
        let c = get_id(&mut map, &mut names, &r[1]);
        let q: i128 = r[2].parse().unwrap_or(0);
        edges.push((p, c, q));
    }

    // Demand: total requested per part (duplicates add up).
    let mut demand: Vec<(usize, i128)> = Vec::with_capacity(dem.len());
    for r in &dem {
        if r.len() < 2 {
            continue;
        }
        let p = get_id(&mut map, &mut names, &r[0]);
        let q: i128 = r[1].parse().unwrap_or(0);
        demand.push((p, q));
    }

    let n = names.len();
    let mut adj: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    let mut indeg = vec![0usize; n];
    let mut is_parent = vec![false; n];
    for &(p, c, q) in &edges {
        adj[p].push((c, q));
        indeg[c] += 1;
        is_parent[p] = true;
    }

    // Topological order (Kahn's algorithm). The graph is acyclic.
    let mut order: Vec<usize> = Vec::with_capacity(n);
    let mut stack: Vec<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    while let Some(u) = stack.pop() {
        order.push(u);
        for &(c, _) in &adj[u] {
            indeg[c] -= 1;
            if indeg[c] == 0 {
                stack.push(c);
            }
        }
    }

    // total[x]: number of x needed over all paths from the demand.
    // level[x]: longest number of steps from any demand part to x (-1 = not reached).
    let mut total = vec![0i128; n];
    let mut level = vec![-1i64; n];
    for &(p, q) in &demand {
        total[p] += q;
        level[p] = 0;
    }

    // Every parent comes before its child in `order`, so each part's total
    // is final by the time it is processed.
    for &u in &order {
        let tu = total[u];
        let lu = level[u];
        for &(c, q) in &adj[u] {
            total[c] += tu * q;
            if lu >= 0 && lu + 1 > level[c] {
                level[c] = lu + 1;
            }
        }
    }

    // Output purchased parts that the demand reaches, sorted by part name.
    let mut out: Vec<usize> = (0..n)
        .filter(|&i| !is_parent[i] && level[i] >= 0)
        .collect();
    out.sort_by(|&a, &b| names[a].cmp(&names[b]));

    let mut s = String::new();
    for i in out {
        s.push_str(&format!("{},{},{}\n", names[i], total[i], level[i]));
    }
    print!("{}", s);
}
