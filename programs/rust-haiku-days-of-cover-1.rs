use std::fs;

struct Item {
    part: String,
    desc: String,
    on: i128,
    use_: i128,
}

fn main() {
    let bytes = match fs::read("stock.csv") {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read stock.csv: {}", e);
            std::process::exit(1);
        }
    };
    let text = String::from_utf8_lossy(&bytes);
    let text: &str = text.strip_prefix('\u{feff}').unwrap_or(&text);

    let mut total: usize = 0;
    let mut items: Vec<Item> = Vec::new();

    for (i, line) in text.lines().enumerate() {
        if i == 0 {
            // header line
            continue;
        }
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        total += 1;

        // Split off the last two fields from the right; everything before them
        // is "part,description" (the description may contain commas).
        let fields: Vec<&str> = line.rsplitn(3, ',').collect();
        if fields.len() < 3 {
            continue;
        }
        let daily_use: i128 = fields[0].trim().parse().unwrap_or(0);
        let on_hand: i128 = fields[1].trim().parse().unwrap_or(0);
        let head = fields[2];

        let (part, desc_raw) = match head.find(',') {
            Some(p) => (&head[..p], &head[p + 1..]),
            None => (head, ""),
        };

        let desc_raw_trim = desc_raw;
        let desc: String = if desc_raw_trim.len() >= 2
            && desc_raw_trim.starts_with('"')
            && desc_raw_trim.ends_with('"')
        {
            desc_raw_trim[1..desc_raw_trim.len() - 1].replace("\"\"", "\"")
        } else {
            desc_raw_trim.to_string()
        };

        let on = if on_hand < 0 { 0 } else { on_hand };
        if daily_use <= 0 {
            continue;
        }
        // cover = on / daily_use < 10  <=>  on < 10 * daily_use
        if on >= 10 * daily_use {
            continue;
        }
        items.push(Item {
            part: part.trim().to_string(),
            desc,
            on,
            use_: daily_use,
        });
    }

    // Exact comparison of on/use fractions, then part ascending.
    items.sort_by(|a, b| {
        (a.on * b.use_)
            .cmp(&(b.on * a.use_))
            .then_with(|| a.part.cmp(&b.part))
    });

    let mut out = String::new();
    for it in &items {
        // cover truncated to one decimal place: floor(on*10/use) tenths
        let tenths = it.on * 10 / it.use_;
        out.push_str(&format!(
            "{}|{}|{}.{}\n",
            it.part,
            it.desc,
            tenths / 10,
            tenths % 10
        ));
    }
    out.push_str(&format!("{} of {} parts under 10 days\n", items.len(), total));
    print!("{}", out);
}
