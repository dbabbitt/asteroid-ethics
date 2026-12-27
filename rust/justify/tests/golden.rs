//! Golden files (tests/golden/) that pin the justification model's reports. Each starts with the command that makes it
//! (`# justify ARGS`). All but the two slow ones are checked by default.

#[path = "../../golden_compare.rs"]
mod golden_compare;

#[test]
fn golden() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let quick = |name: &str, _: &str| name != "justify_gifts4.txt" && name != "justify_compensation3.txt";
    golden_compare::golden(&dir, quick, |_, args| ae_justify::justify::golden(args));
}
