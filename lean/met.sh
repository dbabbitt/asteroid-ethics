#!/bin/sh
# For every notion of Justify.lean that some theorem supposes and that says something of a rule (its arguments
# include a relation or a function): which theorem concludes that something is so? (An "if and only if" doesn't count.) "demands" is a structure, a
# set of demands made at once; "says" is a plain definition. met.txt is its output; the Rust test
# every_set_of_demands_can_be_met reads it, and reproduce.sh checks that this script still prints it.
# It doesn't see that such a theorem may itself suppose something, nor premises that a theorem writes out.
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
{ echo "import Lean"; cat Justify.lean; } > "$tmp/Met.lean"
cat >> "$tmp/Met.lean" <<'LEAN'

open Lean Meta in
#eval show MetaM Unit from do
  let env ← getEnv
  let ns := (env.constants.toList.map (·.1)).toArray.filter fun n => (`AE).isPrefixOf n
  let mut preds : Array Name := #[]
  for n in ns do
    if n.isInternal then continue
    let some ci := env.find? n | continue
    let ok := match ci with | .inductInfo i => isStructure env n && i.numIndices == 0 | .defnInfo _ => true | _ => false
    if !ok then continue
    let isP ← forallTelescope ci.type fun xs b => do
      if !b.isProp then return false
      xs.anyM fun x => do return (← whnf (← inferType x)).isForall
    if isP then preds := preds.push n
  let mut supp : Std.HashMap Name (Array Name) := {}
  let mut given : Std.HashMap Name (Array Name) := {}
  for n in ns do
    let some (.thmInfo t) := env.find? n | continue
    if n.isInternal then continue
    let (h, c) ← forallTelescope t.type fun xs b => do
      let mut h : Array Name := #[]
      for x in xs do
        let ty ← inferType x
        if ← isProp ty then
          for c in ty.getUsedConstants do if preds.contains c && !h.contains c then h := h.push c
      -- the parts that the conclusion states outright: through ∧, ∃ and →, and not an iff, which may hold of nothing
      let rec parts (fuel : Nat) (e : Expr) : MetaM (Array Name) := do
        match fuel with
        | 0 => return #[]
        | fuel+1 =>
          let e := e.headBeta
          if e.isAppOfArity ``And 2 then return (← parts fuel e.appFn!.appArg!) ++ (← parts fuel e.appArg!)
          if e.isAppOfArity ``Exists 2 then
            return ← lambdaTelescope e.appArg! fun _ b => parts fuel b
          if e.isForall then
            return ← forallTelescope e fun _ b => parts fuel b
          match e.getAppFn.constName? with
          | some c => return if preds.contains c then #[c] else #[]
          | none => return #[]
      return (h, ← parts 30 b)
    for x in h do supp := supp.insert x ((supp.getD x #[]).push n)
    for x in c do if !h.contains x then given := given.insert x ((given.getD x #[]).push n)
  let mut lines : Array String := #[]
  for p in preds do
    if (supp.getD p #[]).isEmpty then continue
    -- a structure's own projections aside
    let g := (given.getD p #[]).map (·.toString) |>.qsort fun a b => a.length < b.length || a.length == b.length && a < b
    lines := lines.push s!"{if isStructure env p then "demands" else "says"} {p}: {g[0]?.getD "-"}"
  IO.println ("\n".intercalate (lines.qsort (· < ·)).toList)
LEAN
lean "$tmp/Met.lean"
