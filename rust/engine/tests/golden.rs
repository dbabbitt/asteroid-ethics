//! Golden files (tests/golden/) that pin the engine and the studies built on it. `engine_*.txt` start with the command that makes them
//! (`# report ARGS`); `variation_NAME.txt` is the output of `ae variation NAME`. By default only the engine at one round is checked, as
//! a smoke test: the studies are corroboration, not the criterion (src/justice.rs), and run with AE_GOLDEN_ALL.

#[path = "../../golden_compare.rs"]
mod golden_compare;

#[test]
fn golden() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let quick = |name: &str, args: &str| name.starts_with("engine_") && args.split_whitespace().last() == Some("1");
    golden_compare::golden(&dir, quick, |name, args| match name.strip_prefix("variation_").and_then(|n| n.strip_suffix(".txt")) {
        Some(v) => ae_engine::experiments::by_name(v).expect("unknown variation"),
        None => ae_engine::report::golden(args),
    });
}
