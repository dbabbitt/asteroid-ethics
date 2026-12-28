#!/bin/sh
# Prints what the theorems that the two papers and the README cite say, and every definition of ours that they use, as Lean reads them.
# headlines.txt is its output, and reproduce.sh checks that it still is. So a change that weakens a cited theorem, or a definition under it,
# shows up as a changed line there, to be read before it is committed. (Other theorems are checked for being proved, not for what they say.)
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
grep -o '`[A-Za-z_.0-9'"'"']*`' ../docs/paper-short.md ../docs/paper.md ../README.md -h | tr -d '`' | sed 's/.*\.//' | grep . | sort -u > "$tmp/cited.txt"
{ echo "import Lean"; cat Justify.lean; } > "$tmp/Headlines.lean"
cat >> "$tmp/Headlines.lean" <<LEAN

open Lean Meta in
#eval show MetaM Unit from do
  let cited := (← IO.FS.lines "$tmp/cited.txt")
  let env ← getEnv
  let ours (n : Name) : Bool := (\`AE).isPrefixOf n
  let theorems := env.constants.toList.filterMap fun (n, ci) => match ci with
    | .thmInfo t => if ours n && !n.isInternalDetail && cited.contains n.getString! then some (n, t.type) else none
    | _ => none
  -- the definitions they use, and those that these use
  let mut todo := theorems.foldl (fun a (_, t) => a ++ t.getUsedConstants) #[]
  let mut seen : NameSet := {}
  while h : todo.size > 0 do
    let n := todo[todo.size - 1]
    todo := todo.pop
    if ours n && !seen.contains n then
      seen := seen.insert n
      if let some ci := env.find? n then
        todo := todo ++ ci.type.getUsedConstants
        if let .defnInfo d := ci then todo := todo ++ d.value.getUsedConstants
        if let .inductInfo i := ci then todo := todo ++ i.ctors.toArray
  let line (e : Expr) : MetaM String := do
    let f ← withOptions (fun o => ((o.set \`pp.funBinderTypes true).set \`pp.maxSteps (1000000 : Nat)).set \`pp.proofs true) (ppExpr e)
    return " ".intercalate (((f.pretty 100000).replace "\\n" " ").splitOn " " |>.filter (· != ""))
  let mut out : Array String := #[]
  for (n, t) in theorems do out := out.push s!"theorem {n} : {← line t}"
  for n in seen.toList do
    if n.isInternalDetail then continue
    match env.find? n with
    | some (.defnInfo d) =>
      match ← getEqnsFor? n with
      | some es => for e in es do
          if let some c := env.find? e then out := out.push s!"def {n} : {← line c.type}"
      | none => out := out.push s!"def {n} : {← line d.type} := {← line d.value}"
    | some (.inductInfo i) => out := out.push s!"type {n} : {← line i.type}"
    | some (.ctorInfo c) => out := out.push s!"case {n} : {← line c.type}"
    | some (.axiomInfo a) => out := out.push s!"axiom {n} : {← line a.type}"
    | _ => pure ()
  IO.println ("\n".intercalate (out.qsort (· < ·)).toList)
LEAN
lean "$tmp/Headlines.lean"
