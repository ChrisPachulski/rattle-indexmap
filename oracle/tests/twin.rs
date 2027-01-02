//! Cargo builds `src/plain/`, and Rattle the `.rt` files. They are the same code but for the contracts.

/// Without the impls that say what a contract sees of a type.
fn without_models(text: &str) -> String {
    let mut out = String::new();
    let mut is_inside = false;
    for line in text.lines() {
        is_inside |= line.starts_with("impl") && line.contains(" Model for ");
        if !is_inside {
            out.push_str(line);
            out.push('\n');
        }
        is_inside &= line != "}";
    }
    out
}

/// The lines of code, without contracts, comments, and how they are laid out.
fn code(text: &str) -> String {
    let text = without_models(text);
    let mut out = String::new();
    let mut rest = text.as_str();
    while let Some(line) = rest.lines().next() {
        let trimmed = line.trim();
        let trimmed = trimmed.trim_start_matches("pub(crate) ghost ").trim_start_matches("pub ghost ");
        let trimmed = if trimmed == line.trim() { trimmed } else { "ghost" };
        let word = trimmed.split([' ', '(', ';']).next().unwrap();
        if ["ghost", "ensures", "requires", "prove!"].contains(&word) {
            // Up to the end of its braces, and of a `ghost` line's other ones.
            let (mut depth, mut end) = (0, 0);
            for (at, c) in rest.char_indices() {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                let is_over = depth == 0 && if word == "ghost" || word == "prove!" { c == ';' || c == ',' } else { c == '}' };
                if is_over {
                    end = at + 1;
                    break;
                }
            }
            assert!(end > 0, "{line}");
            rest = &rest[end..];
            continue;
        }
        if !trimmed.starts_with("//") && !trimmed.starts_with("#![dialect") && trimmed != "#[total]" && trimmed != "#[unconfined]" && !trimmed.starts_with("#[keyed_by") && !trimmed.starts_with("#[derive(Drop") && !trimmed.starts_with("use std::marker::") {
            out.push_str(&trimmed.replace("final fn", "fn").replace("<level m>", "").replace(" + Unconditional", "").replace(" + Drop", "").replace("V: Drop", "V"));
        }
        rest = rest.get(line.len() + 1..).unwrap_or("");
    }
    out.split_whitespace().collect::<String>()
}

#[test]
fn twins_are_the_same() {
    for name in ["ends", "entry", "iter", "map", "native", "raw", "set", "start", "table"] {
        let read = |path: String| std::fs::read_to_string(path).unwrap();
        let proved = read(format!("../src/{name}.rt"));
        let plain = read(format!("../src/plain/{name}.rs"));
        assert!(!plain.contains("ensures"));
        // Here `Hash` brings `Eq` with it, and for rustc it does not.
        let proved = if name == "native" { proved.replace("K: Hash", "K: Hash + Eq") } else { proved };
        let (proved, plain) = (code(&proved), code(&plain));
        assert!(plain.len() > 300);
        assert!(proved == plain, "{name}");
    }
}