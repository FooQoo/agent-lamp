//! The modules depend on each other in one direction only: entrances, then
//! `domain`, then `foundation`. An entrance uses another one only as listed.

use std::fs;
use std::path::{Path, PathBuf};

/// Each module and the modules it may use.
const MAY_USE: &[(&str, &[&str])] = &[
    ("foundation", &[]),
    ("domain", &["foundation"]),
    ("skills", &[]),
    ("autostart", &["foundation"]),
    ("server", &["domain", "foundation"]),
    ("agent", &["autostart", "domain", "foundation"]),
    (
        "cli",
        &[
            "skills",
            "agent",
            "autostart",
            "server",
            "domain",
            "foundation",
        ],
    ),
];

fn sources(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                sources(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

#[test]
fn modules_use_only_the_layers_below_them() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in fs::read_dir(&src).unwrap() {
        let dir = entry.unwrap().path();
        if !dir.is_dir() {
            continue;
        }
        let module = dir.file_name().unwrap().to_str().unwrap().to_owned();
        let (_, allowed) = MAY_USE
            .iter()
            .find(|(name, _)| *name == module)
            .unwrap_or_else(|| panic!("add `{module}` to MAY_USE"));
        for file in sources(&dir) {
            // Without whitespace, `use crate::{a, b::c}` lists its modules plainly.
            let code: String = fs::read_to_string(&file)
                .unwrap()
                .lines()
                .map(|line| line.split("//").next().unwrap_or_default())
                .collect::<String>()
                .split_whitespace()
                .collect();
            for path in code.split("crate::").skip(1) {
                let used: Vec<&str> = match path.strip_prefix('{') {
                    Some(group) => group.split('}').next().unwrap().split(',').collect(),
                    None => vec![path],
                };
                for name in used {
                    let name = name
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap();
                    assert!(
                        name == module || allowed.contains(&name),
                        "{} uses crate::{name}",
                        file.display()
                    );
                }
            }
        }
    }
}
