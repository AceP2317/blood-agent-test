use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;

type Key = (String, String);

/// Reads a CSV file and returns its data rows, without the header or blank lines.
fn rows(name: &str) -> Vec<Vec<String>> {
    let bytes = std::fs::read(name).unwrap_or_else(|e| panic!("cannot read {name}: {e}"));
    let text = String::from_utf8(bytes).unwrap_or_else(|e| panic!("{name} is not UTF-8: {e}"));
    text.lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(str::to_string).collect())
        .collect()
}

fn number(field: &str) -> i128 {
    let field = field.trim();
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn dollars(cents: i128) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.abs();
    format!("{sign}{}.{:02}", abs / 100, abs % 100)
}

fn main() {
    let mut book: BTreeMap<Key, (i128, i128)> = BTreeMap::new();
    for r in rows("book.csv") {
        book.insert(
            (r[0].clone(), r[1].clone()),
            (number(&r[2]), number(&r[3])),
        );
    }

    let mut counted: BTreeMap<Key, i128> = BTreeMap::new();
    for r in rows("count.csv") {
        *counted.entry((r[0].clone(), r[1].clone())).or_insert(0) += number(&r[2]);
    }

    // Both lists are filled in ascending order of part, then bin.
    let mut known = Vec::new();
    let mut unknown = Vec::new();
    let mut net = 0i128;
    for (key, &total) in &counted {
        match book.get(key) {
            Some(&(qty, cost)) => {
                if total != qty {
                    let value = (total - qty) * cost;
                    net += value;
                    known.push((key, qty, total, value));
                }
            }
            None => {
                if total != 0 {
                    unknown.push((key, total));
                }
            }
        }
    }
    // The sort is stable, so equal absolute values stay in key order.
    known.sort_by_key(|item| Reverse(item.3.abs()));

    let uncounted = book.keys().filter(|k| !counted.contains_key(*k)).count();

    let mut out = String::new();
    for ((part, bin), qty, total, value) in known {
        let diff = total - qty;
        writeln!(out, "{part},{bin},{qty},{total},{diff},{}", dollars(value)).unwrap();
    }
    for ((part, bin), total) in unknown {
        writeln!(out, "{part},{bin},0,{total},{total},?").unwrap();
    }
    writeln!(out, "net {}", dollars(net)).unwrap();
    writeln!(out, "uncounted {uncounted}").unwrap();
    std::io::stdout().write_all(out.as_bytes()).unwrap();
}
