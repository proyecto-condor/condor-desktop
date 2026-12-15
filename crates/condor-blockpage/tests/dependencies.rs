//! The layer rule: the block page knows the core, not the rest of the app.

#[test]
fn depends_on_no_other_crate_of_the_app() {
    let manifest = include_str!("../Cargo.toml");
    assert!(!manifest.contains("condor-resolver"));
    assert!(!manifest.contains("condor-service"));
    assert!(!manifest.contains("condor-platform"));
}
