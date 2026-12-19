//! The resolver knows the core's rules and protocol, never its adapters: the composition root
//! chooses those (CLAUDE.md, layer rules).
#![allow(clippy::unwrap_used)]

use std::fs;

#[test]
fn depends_only_on_what_its_layer_allows() {
    let manifest = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let names: Vec<&str> = manifest
        .lines()
        .skip_while(|line| *line != "[dependencies]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split([' ', '=', '.']).next())
        .filter(|name| !name.is_empty() && !name.starts_with('#'))
        .collect();
    assert_eq!(names, ["condor-dns", "condor-engine", "thiserror"]);
}
