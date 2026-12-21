//! Class-string helpers.

use nsh_core::prelude::*;

/// Joins non-empty class strings in order.
pub(crate) fn cn<'a>(parts: impl IntoIterator<Item = &'a str>) -> SharedString {
    let mut out = String::new();
    for part in parts {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(part);
    }
    SharedString::from(out)
}

/// Returns classes that NSH's Tailwind parser does not know.
#[cfg(test)]
pub(crate) fn unknown_classes(classes: &str) -> Vec<String> {
    let mut theme = nsh_core::tailwind::Theme::default();
    theme.set_tokens(&nsh_base::tokens_of(None).expect("the default NSH theme"));
    nsh_core::tailwind::parse(&theme, classes)
        .unknown()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::cn;

    #[test]
    fn joins_in_order_and_skips_empty_parts() {
        assert_eq!(cn(["a", "", " b "]).as_ref(), "a b");
    }

    #[test]
    fn every_interactive_state_bg_pairs_a_contrasting_text_color() {
        use std::fs;
        use std::path::{Path, PathBuf};

        fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
            for entry in fs::read_dir(dir).expect("read src/ui dir") {
                let path = entry.expect("dir entry").path();
                if path.is_dir() {
                    collect_rs(&path, out);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                    out.push(path);
                }
            }
        }

        fn extract_string_literals(src: &str) -> Vec<String> {
            let bytes = src.as_bytes();
            let mut out = Vec::new();
            let mut i = 0;
            while i < bytes.len() {
                if bytes[i] == b'"' {
                    i += 1;
                    let mut lit = String::new();
                    while i < bytes.len() && bytes[i] != b'"' {
                        if bytes[i] == b'\\' && i + 1 < bytes.len() {
                            if bytes[i + 1] == b'\n' {
                                i += 2;
                                while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\r') {
                                    i += 1;
                                }
                                lit.push(' ');
                                continue;
                            }
                            i += 2;
                            continue;
                        }
                        lit.push(bytes[i] as char);
                        i += 1;
                    }
                    out.push(lit);
                }
                i += 1;
            }
            out
        }

        fn valid_pair(bg: &str, text: &str) -> bool {
            match bg {
                "bg-primary" => text == "text-primary-foreground",
                "bg-secondary" => {
                    matches!(text, "text-foreground" | "text-secondary-foreground")
                }
                "bg-card" | "bg-background" | "bg-popover" => {
                    matches!(text, "text-foreground" | "text-destructive")
                }
                "bg-accent" => text == "text-accent-foreground",
                "bg-destructive" => text == "text-background",
                other if other.starts_with("bg-destructive/") => text == "text-background",
                "bg-foreground" => text == "text-background",
                "bg-sidebar-accent" => {
                    matches!(
                        text,
                        "text-sidebar-accent-foreground" | "text-sidebar-foreground"
                    )
                }
                _ => true,
            }
        }

        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
        let mut files = Vec::new();
        collect_rs(&root, &mut files);
        let mut violations = Vec::new();

        for path in files {
            // Switch track & thumb are pure indicator boxes without text.
            if path.ends_with("forms_ext/switch.rs") {
                continue;
            }
            let raw = fs::read_to_string(&path).expect("read ui source");
            let src = raw.split("#[cfg(test)]").next().unwrap_or(&raw);
            for lit in extract_string_literals(src) {
                let tokens: Vec<&str> = lit.split_whitespace().collect();
                let mut modifiers: Vec<&str> = tokens
                    .iter()
                    .filter_map(|t| t.rsplit_once(":bg-").map(|(m, _)| m))
                    .collect();
                modifiers.sort_unstable();
                modifiers.dedup();

                for modifier in modifiers {
                    let bg_prefix = format!("{modifier}:bg-");
                    let text_prefix = format!("{modifier}:text-");
                    let bgs: Vec<&str> = tokens
                        .iter()
                        .copied()
                        .filter(|t| t.starts_with(&bg_prefix))
                        .collect();
                    let texts: Vec<&str> = tokens
                        .iter()
                        .copied()
                        .filter(|t| t.starts_with(&text_prefix))
                        .collect();
                    if texts.is_empty() {
                        violations.push(format!(
                            "{}: {bgs:?} has no paired {modifier}:text-*",
                            path.display()
                        ));
                        continue;
                    }
                    for bg_tok in bgs {
                        let bg = &bg_tok[modifier.len() + 1..];
                        for text_tok in &texts {
                            let text = &text_tok[modifier.len() + 1..];
                            if !valid_pair(bg, text) {
                                violations.push(format!(
                                    "{}: bad contrast pair `{bg_tok}` with `{text_tok}`",
                                    path.display()
                                ));
                            }
                        }
                    }
                }
            }
        }

        assert!(
            violations.is_empty(),
            "state background/text contrast violations:\n{}",
            violations.join("\n")
        );
    }
}
