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

/// Splits one line into its fields, removing the quoting.
fn split_fields(line: &[u8]) -> Vec<Vec<u8>> {
    let mut fields = Vec::new();
    let mut i = 0;
    loop {
        let mut field = Vec::new();
        if line.get(i) == Some(&b'"') {
            i += 1;
            while i < line.len() {
                if line[i] == b'"' {
                    if line.get(i + 1) != Some(&b'"') {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                field.push(line[i]);
                i += 1;
            }
        }
        while i < line.len() && line[i] != b',' {
            field.push(line[i]);
            i += 1;
        }
        fields.push(field);
        if i >= line.len() {
            return fields;
        }
        i += 1; // the comma
    }
}

fn main() {
    let data = std::fs::read("stock.csv").expect("cannot read stock.csv");
    let mut total = 0usize;
    let mut low: Vec<Part> = Vec::new();

    for line in data.split(|&b| b == b'\n').skip(1) {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        let mut fields = split_fields(line).into_iter();
        let mut next = || fields.next().expect("missing field");
        let part = Part {
            name: next(),
            description: next(),
            on_hand: number(&next()).max(0),
            daily_use: number(&next()),
        };
        total += 1;
        if part.daily_use > 0 && part.on_hand < 10 * part.daily_use {
            low.push(part);
        }
    }

    // a/b < c/d exactly when a*d < c*b, as both divisors are positive.
    low.sort_by(|x, y| {
        (x.on_hand * y.daily_use)
            .cmp(&(y.on_hand * x.daily_use))
            .then_with(|| x.name.cmp(&y.name))
    });

    let mut out: Vec<u8> = Vec::new();
    for p in &low {
        let tenths = p.on_hand * 10 / p.daily_use;
        out.extend_from_slice(&p.name);
        out.push(b'|');
        out.extend_from_slice(&p.description);
        out.extend_from_slice(format!("|{}.{}\n", tenths / 10, tenths % 10).as_bytes());
    }
    out.extend_from_slice(format!("{} of {} parts under 10 days\n", low.len(), total).as_bytes());
    std::io::stdout().write_all(&out).expect("cannot write output");
}
