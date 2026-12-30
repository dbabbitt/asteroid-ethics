#!/bin/sh
# Reproduce every reported result: check the Lean proofs and their axioms, build and test the Rust code, and
# regenerate every report that a golden file pins (rust/*/tests/golden), writing each into OUT and comparing it with
# its golden file.
#
#   ./reproduce.sh            the quick reports (the golden test's default selection is a subset; this
#                             regenerates all but the slow ones: engine reports at h=4 and over, and the
#                             variation studies)
#   ./reproduce.sh --all      every report: about 30 minutes, 6 GB at most (27 min, 6.2 GB measured)
#   ./reproduce.sh --all OUT  write the reports into OUT (default: out/)
#   AE_MEMORY_KB=14000000 ./reproduce.sh --all   stop rather than swap if a report needs more memory
#
# Needs lean (the version in lean/lean-toolchain, via elan) and cargo. The figures in docs/img are not
# regenerated: the banner is an illustration, and the GIF is a recording of `ae sim --mixed`.
set -eu
cd "$(dirname "$0")"
all=no
if [ "${1:-}" = "--all" ]; then all=yes; shift; fi
out=$(realpath -m "${1:-out}")
mkdir -p "$out"

{
	echo "commit: $(git rev-parse HEAD 2>/dev/null || echo unknown)$(git diff --quiet 2>/dev/null || echo ' (with uncommitted changes)')"
	echo "date: $(date -u +%Y-%m-%dT%H:%MZ)"
	echo "lean: $(cat lean/lean-toolchain)"
	echo "rustc: $(rustc --version)"
} > "$out/VERSION"
cat "$out/VERSION"

echo "== Lean: every theorem, and the axioms each depends on"
# no pipe around a step that can fail: sh's set -e doesn't see a failure inside a pipeline
(cd lean && lean Justify.lean)
# the small model by itself: it prints the axioms of its theorems, and nothing but Lean's three may be among them
(cd lean && lean Small.lean) > "$out/lean-small.txt"
if grep -vE "^'Small\.[a-z_]+' (does not depend on any axioms|depends on axioms: \[((propext|Classical\.choice|Quot\.sound)(, )?)+\])$" "$out/lean-small.txt" >&2; then echo "lean/Small.lean says something else than its axioms" >&2; exit 1; fi
echo "lean/Small.lean: $(wc -l < "$out/lean-small.txt") theorems by themselves"
(cd lean && sh axioms.sh) > "$out/lean-axioms.txt"
tail -6 "$out/lean-axioms.txt"
# Lean's executable model's verdicts, which the Rust test rust_and_lean_agree_on_the_test compares with Rust's
(cd lean && sh exec_table.sh) > "$out/lean-exec-table.txt"
if ! cmp -s "$out/lean-exec-table.txt" lean/exec_table.txt; then echo "lean/exec_table.txt is not Lean's output" >&2; exit 1; fi
echo "lean/exec_table.txt is Lean's output ($(wc -l < lean/exec_table.txt) cells)"
# the premises each theorem takes as hypotheses, which the Rust test
# results_name_the_premises_their_theorems_assume checks against the results that cite them
(cd lean && sh premise_map.sh) > "$out/lean-premise-map.txt"
if ! cmp -s "$out/lean-premise-map.txt" lean/premise_map.txt; then echo "lean/premise_map.txt is not Lean's output" >&2; exit 1; fi
echo "lean/premise_map.txt is Lean's output ($(wc -l < lean/premise_map.txt) theorems)"
# that each set of demands some theorem supposes is met by something, which the Rust test
# every_set_of_demands_can_be_met reads
(cd lean && sh met.sh) > "$out/lean-met.txt"
if ! cmp -s "$out/lean-met.txt" lean/met.txt; then echo "lean/met.txt is not Lean's output" >&2; exit 1; fi
echo "lean/met.txt is Lean's output ($(grep -c '^demands' lean/met.txt) sets of demands)"
# what the theorems cited in the short paper and the README say, with the definitions they use
(cd lean && sh headlines.sh) > "$out/lean-headlines.txt"
if ! cmp -s "$out/lean-headlines.txt" lean/headlines.txt; then echo "lean/headlines.txt is not Lean's output: a cited theorem, or a definition under it, says something else than before" >&2; exit 1; fi
echo "lean/headlines.txt is Lean's output ($(grep -c '^theorem' lean/headlines.txt) theorems)"
# labelled title over every short sequence of events, which the Rust test rust_and_lean_agree_on_transfers
# compares with Rust's own title function
(cd lean && lean Core.lean) > "$out/lean-core-table.txt"
if ! cmp -s "$out/lean-core-table.txt" lean/core_table.txt; then echo "lean/core_table.txt is not Lean's output" >&2; exit 1; fi
echo "lean/core_table.txt is Lean's output ($(wc -l < lean/core_table.txt) groups of cases)"
(cd lean && sh labelled_table.sh) > "$out/lean-labelled-table.txt"
if ! cmp -s "$out/lean-labelled-table.txt" lean/labelled_table.txt; then echo "lean/labelled_table.txt is not Lean's output" >&2; exit 1; fi
echo "lean/labelled_table.txt is Lean's output ($(wc -l < lean/labelled_table.txt) sequences)"

# whom each event of the combined model wrongs, which rust_and_lean_agree_on_the_combined_model compares with Rust's
(cd lean && sh union_table.sh) > "$out/lean-union-table.txt"
if ! cmp -s "$out/lean-union-table.txt" lean/union_table.txt; then echo "lean/union_table.txt is not Lean's output" >&2; exit 1; fi
echo "lean/union_table.txt is Lean's output ($(wc -l < lean/union_table.txt) histories)"

echo "== Inquiry: which criticisms count (inquiry/), its proofs and its table"
(cd inquiry && lean Inquiry.lean)
if ! (cd inquiry && cargo test --release --quiet) > "$out/inquiry.txt" 2>&1; then cat "$out/inquiry.txt" >&2; echo "inquiry's tests failed" >&2; exit 1; fi

# AE_MEMORY_KB caps the memory of what follows (ulimit -v); Lean can't run under such a cap, so it starts here
if [ -n "${AE_MEMORY_KB:-}" ]; then ulimit -v "$AE_MEMORY_KB"; fi

echo "== Rust: build and tests"
cd rust
cargo build --release --quiet
if [ $all = yes ]; then export AE_GOLDEN_ALL=1; fi
if ! cargo test --release > "$out/tests-full.txt" 2>&1; then
	grep -E "test result|FAILED|panicked" "$out/tests-full.txt" >&2; echo "tests failed" >&2; exit 1
fi
grep -E "test result" "$out/tests-full.txt" | tee "$out/tests.txt"

echo "== Reports, against their golden files"
# the binary just built, wherever cargo was told to put it: a stale one in target/ would be checked instead
ae=${CARGO_TARGET_DIR:-./target}/release/ae
same=0; reordered=0; differ=0; skipped=0
for g in engine/tests/golden/*.txt justify/tests/golden/*.txt; do
	name=$(basename "$g" .txt)
	first=$(head -1 "$g")
	case "$name" in
		variation_*) cmd="variation ${name#variation_}"; header=no ;;
		justify_*) cmd="justify ${first#\# justify }"; header=yes ;;
		*) cmd="report ${first#\# report }"; header=yes ;;
	esac
	if [ $all = no ]; then
		case "$name" in variation_*|*_h4*|*_h5*|*_h6*|justify_gifts4|justify_compensation3) skipped=$((skipped + 1)); continue ;; esac
	fi
	# the command's own status, which a pipe would hide
	# shellcheck disable=SC2086
	if $ae $cmd > "$out/$name.raw" 2>/dev/null; then :; else echo "FAILED: $name ($cmd)" >&2; exit 1; fi
	{
		if [ $header = yes ]; then echo "$first"; fi
		grep -v '^\[[0-9.]*s\]$' "$out/$name.raw" || true
	} > "$out/$name.txt"
	rm -f "$out/$name.raw"
	if cmp -s "$out/$name.txt" "$g"; then same=$((same + 1))
	elif [ "$(sort "$out/$name.txt")" = "$(sort "$g")" ]; then reordered=$((reordered + 1))
	else differ=$((differ + 1)); echo "DIFFERS: $name ($cmd)"; fi
done
echo "reports: $same identical, $reordered identical up to line order, $differ different, $skipped skipped$([ $skipped = 0 ] || echo ' (run with --all)')"
echo "written to $out"
[ $differ = 0 ]
