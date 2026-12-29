use std::io::Write;

struct Part {
    name: Vec<u8>,
    description: Vec<u8>,
    on_hand: i128,
    daily_use: i128,
}

fn number(field: &[u8]) -> i128 {
    std::str::from_utf8(field)
        .expect("number is not text")
        .trim()
        .parse()
        .expect("bad number")
}

/// Removes the wrapping quotes, if any, and turns each doubled quote into one.
fn unquote(field: &[u8]) -> Vec<u8> {
    if field.len() < 2 || field[0] != b'"' || field[field.len() - 1] != b'"' {
        return field.to_vec();
    }
    let inner = &field[1..field.len() - 1];
    let mut text = Vec::with_capacity(inner.len());
    let mut i = 0;
    while i < inner.len() {
        text.push(inner[i]);
        if inner[i] == b'"' && inner.get(i + 1) == Some(&b'"') {
            i += 1;
        }
        i += 1;
    }
    text
}

/// Only the description can hold commas, so the first comma and the last two
/// are always the field separators.
fn parse(line: &[u8]) -> Part {
    let is_comma = |b: &u8| *b == b',';
    let first = line.iter().position(is_comma).expect("missing field");
    let last = line.iter().rposition(is_comma).expect("missing field");
    let middle = line[..last].iter().rposition(is_comma).expect("missing field");
    Part {
        name: line[..first].to_vec(),
        description: unquote(&line[first + 1..middle]),
        on_hand: number(&line[middle + 1..last]).max(0),
        daily_use: number(&line[last + 1..]),
    }
}

fn main() {
    let data = std::fs::read("stock.csv").expect("cannot read stock.csv");
    let mut total = 0;
    let mut low: Vec<Part> = Vec::new();
    for line in data.split(|&b| b == b'\n').skip(1) {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        total += 1;
        let part = parse(line);
        if part.daily_use > 0 && part.on_hand < 10 * part.daily_use {
            low.push(part);
        }
    }

    // a/b < c/d is compared exactly as a*d < c*b.
    low.sort_by(|x, y| {
        (x.on_hand * y.daily_use)
            .cmp(&(y.on_hand * x.daily_use))
            .then_with(|| x.name.cmp(&y.name))
    });

    let mut out: Vec<u8> = Vec::new();
    for part in &low {
        let tenths = part.on_hand * 10 / part.daily_use;
        out.extend_from_slice(&part.name);
        out.push(b'|');
        out.extend_from_slice(&part.description);
        out.extend_from_slice(format!("|{}.{}\n", tenths / 10, tenths % 10).as_bytes());
    }
    out.extend_from_slice(format!("{} of {} parts under 10 days\n", low.len(), total).as_bytes());
    std::io::stdout().write_all(&out).expect("cannot write output");
}
