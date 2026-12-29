use std::collections::HashMap;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::io::{self, Write};

/// Reads a CSV file, skipping the header line and blank lines.
/// Returns an empty list if the file cannot be read.
fn read_rows(path: &str) -> Vec<Vec<String>> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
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

struct Interner {
    map: HashMap<String, usize>,
    names: Vec<String>,
}

impl Interner {
    fn new() -> Self {
        Interner {
            map: HashMap::new(),
            names: Vec::new(),
        }
    }

    fn id(&mut self, s: &str) -> usize {
        if let Some(&i) = self.map.get(s) {
            return i;
        }
        let i = self.names.len();
        self.map.insert(s.to_string(), i);
        self.names.push(s.to_string());
        i
    }
}

fn parse_qty(s: &str) -> i128 {
    s.parse::<i128>().unwrap_or(0)
}

fn main() {
    let bom = read_rows("bom.csv");
    let stock_rows = read_rows("stock.csv");
    let demand_rows = read_rows("demand.csv");

    let mut it = Interner::new();

    // Edges: (parent, child, qty)
    let mut edges: Vec<(usize, usize, i128)> = Vec::with_capacity(bom.len());
    for r in &bom {
        if r.len() < 3 {
            continue;
        }
        let p = it.id(&r[0]);
        let c = it.id(&r[1]);
        edges.push((p, c, parse_qty(&r[2])));
    }

    let mut stock_entries: Vec<(usize, i128)> = Vec::with_capacity(stock_rows.len());
    for r in &stock_rows {
        if r.len() < 2 {
            continue;
        }
        let p = it.id(&r[0]);
        stock_entries.push((p, parse_qty(&r[1])));
    }

    let mut demand_entries: Vec<(usize, i128)> = Vec::with_capacity(demand_rows.len());
    for r in &demand_rows {
        if r.len() < 2 {
            continue;
        }
        let p = it.id(&r[0]);
        demand_entries.push((p, parse_qty(&r[1])));
    }

    let n = it.names.len();
    let mut children: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    let mut indeg = vec![0usize; n];
    for &(p, c, q) in &edges {
        children[p].push((c, q));
        indeg[c] += 1;
    }

    let mut stock = vec![0i128; n];
    for &(p, s) in &stock_entries {
        stock[p] += s;
    }

    let mut demand = vec![0i128; n];
    for &(p, q) in &demand_entries {
        demand[p] += q;
    }

    // contrib[c] accumulates, over all parents, net(parent) * qty.
    let mut contrib = vec![0i128; n];
    let mut gross = vec![0i128; n];
    let mut net = vec![0i128; n];

    // Kahn's algorithm: a part is processed only after all of its parents,
    // so its gross need is complete when it is reached.
    let mut queue: Vec<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut head = 0;
    while head < queue.len() {
        let u = queue[head];
        head += 1;
        let g = demand[u] + contrib[u];
        let nn = (g - stock[u]).max(0);
        gross[u] = g;
        net[u] = nn;
        for &(c, q) in &children[u] {
            contrib[c] += nn * q;
            indeg[c] -= 1;
            if indeg[c] == 0 {
                queue.push(c);
            }
        }
    }

    let mut out_ids: Vec<usize> = (0..n).filter(|&i| gross[i] > 0).collect();
    out_ids.sort_by(|&a, &b| it.names[a].cmp(&it.names[b]));

    let mut out = String::new();
    for i in out_ids {
        let g = gross[i];
        let nn = net[i];
        let _ = writeln!(out, "{} gross {} stock {} net {}", it.names[i], g, g - nn, nn);
    }

    let stdout = io::stdout();
    let mut lock = stdout.lock();
    let _ = lock.write_all(out.as_bytes());
    let _ = lock.flush();
}
