use super::*;

#[test]
fn every_section_has_keys() {
    let headings: Vec<_> = KEYS
        .iter()
        .filter(|(keys, what)| what.is_empty() && !keys.is_empty())
        .map(|(keys, _)| *keys)
        .collect();
    assert_eq!(headings, ["Games", "Profiles", "Forms"]);
}
