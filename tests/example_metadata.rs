//! Checks the example metadata in the root `Cargo.toml`.

use std::collections::HashSet;

const MANIFEST: &str = include_str!("../Cargo.toml");

/// Returns the value of a `key = "value"` line.
fn string_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.strip_prefix(key)?
        .strip_prefix(" = \"")?
        .strip_suffix('"')
}

#[test]
fn described_categories_have_examples() {
    let used: HashSet<&str> = MANIFEST
        .lines()
        .filter_map(|line| string_value(line, "category"))
        .collect();

    let mut lines = MANIFEST.lines();
    let mut described = 0;
    while let Some(line) = lines.next() {
        if line != "[[package.metadata.example_category]]" {
            continue;
        }
        let name = lines
            .next()
            .and_then(|line| string_value(line, "name"))
            .expect("`name` should be the first key of an example category");
        assert!(
            used.contains(name),
            "no example uses the described category {name:?}"
        );
        described += 1;
    }
    assert!(described > 0, "no example categories found");
}
