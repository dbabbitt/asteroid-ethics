/-
Can what a theorem supposes be so? (#491) Run by hand, not part of reproduce.sh; it takes some minutes:

  mkdir -p /tmp/meet && cd lean && lean -o /tmp/meet/Justify.olean Justify.lean && LEAN_PATH=/tmp/meet lean ../scripts/meet.lean

For each theorem of Justify.lean, `runAll` puts two robots for every kind of thing, takes relations and numbers from short lists, and has Lean prove each premise of them. "met": it found a way things may be in
which all the premises hold. "??": it found none, which doesn't mean that there is none. `clash` asks the reverse: do the premises alone give a contradiction?
To share the work, `runAll 0 6`, `runAll 1 6` and so on each do a sixth; names in the third place ask about those theorems only.
-/
import Lean
import Justify
open Lean Meta Elab

abbrev Cand := MetaM (Array Expr)

def isNat (e : Expr) : Bool := e.isConstOf ``Nat

partial def cands (depth : Nat) (ty : Expr) : MetaM (Array Expr) := do
  let ty ← whnfR ty
  if depth == 0 then return #[]
  match ty with
  | .sort (.zero) => return #[mkConst ``True, mkConst ``False]
  | .sort _ => return #[mkConst ``Bool]
  | .forallE .. =>
    forallTelescope ty fun xs β => do
      let β ← whnfR β
      let mut out := #[]
      let tys ← xs.mapM fun x => do whnfR (← inferType x)
      if β.isProp then
        out := out.push (mkConst ``True) |>.push (mkConst ``False)
        for i in [0:xs.size] do
          for j in [i+1:xs.size] do
            if ← isDefEq tys[i]! tys[j]! then
              if !(← isProp tys[i]!) && !tys[i]!.isForall then
                out := out.push (← mkEq xs[i]! xs[j]!)
                out := out.push (mkNot (← mkEq xs[i]! xs[j]!))
                if isNat tys[i]! then
                  out := out.push (← mkAppM ``LE.le #[xs[i]!, xs[j]!]) |>.push (← mkAppM ``LT.lt #[xs[i]!, xs[j]!])
          if tys[i]!.isConstOf ``Bool then
            out := out.push (← mkEq xs[i]! (mkConst ``Bool.true)) |>.push (← mkEq xs[i]! (mkConst ``Bool.false))
          else if isNat tys[i]! then
            out := out.push (← mkEq xs[i]! (mkNatLit 0))
          else if tys[i]!.isProp then
            out := out.push xs[i]! |>.push (mkNot xs[i]!)
          else if tys[i]!.isForall then
            -- a relation applied to the other arguments
            let r ← observing? do
              let k ← forallTelescope tys[i]! fun ys _ => pure ys.size
              let mut e := xs[i]!
              for j in [0:k] do
                let some a := xs.toList.drop (i+1+j) |>.head? | throwError "no"
                e := mkApp e a
              if (← inferType e).isProp then pure e else throwError "no"
            if let some e := r then out := out.push e
      else
        for i in [0:xs.size] do
          if ← isDefEq tys[i]! β then out := out.push xs[i]!
        if β.isConstOf ``Bool then
          for i in [0:xs.size] do if tys[i]!.isConstOf ``Bool then out := out.push (mkApp (mkConst ``Bool.not) xs[i]!)
        out := out ++ (← cands (depth - 1) β)
      out.mapM fun e => mkLambdaFVars xs e
  | _ =>
    if isNat ty then return #[mkNatLit 1, mkNatLit 0, mkNatLit 2, mkNatLit 3]
    if ty.isConstOf ``Int then return #[← mkAppM ``Int.ofNat #[mkNatLit 1], ← mkAppM ``Int.ofNat #[mkNatLit 0], ← mkAppM ``Int.ofNat #[mkNatLit 2]]
    if ← isProp ty then return #[]
    let fn := ty.getAppFn
    let some n := fn.constName? | return #[]
    let some (.inductInfo info) := (← getEnv).find? n | return #[]
    let mut out := #[]
    for c in info.ctors do
      let e ← mkConstWithFreshMVarLevels c
      let e := mkAppN e (ty.getAppArgs.extract 0 info.numParams)
      let ct ← instantiateMVars (← inferType e)
      let rec fill (e ct : Expr) (left : Nat) : MetaM (Array Expr) := do
        match left, (← whnfR ct) with
        | 0, _ => return #[e]
        | left+1, .forallE _ d b _ => do
          if ← isProp d then return #[]
          let cs := (← cands (depth - 1) d).extract 0 3
          let mut r := #[]
          for a in cs do
            r := r ++ (← fill (mkApp e a) (b.instantiate1 a) left)
          return r.extract 0 8
        | _, _ => return #[]
      let some (.ctorInfo ci) := (← getEnv).find? c | continue
      out := out ++ (← fill e ct ci.numFields)
    return out.extract 0 12

def unfoldable (env : Environment) (n : Name) : Bool :=
  (`AE).isPrefixOf n && (match env.find? n with | some (.defnInfo d) => !(d.value.getUsedConstants.any fun c => c.toString.endsWith "brecOn" || c.toString.endsWith ".fix" || c.toString.endsWith ".rec") | _ => false)

syntax (name := meetTac) "meet_tac" : tactic
macro_rules | `(tactic| meet_tac) => `(tactic| first | decide | (simp; done) | omega | (intros; simp_all; done) | (constructor <;> intros <;> simp_all; done) | grind)


def prove (p : Expr) : TermElabM (Option Expr) := do
  let p ← instantiateMVars p
  let env ← getEnv
  let q ← Core.betaReduce (← deltaExpand p (unfoldable env))
  let q ← Core.betaReduce q
  if q.isConstOf ``True then return some (mkConst ``True.intro)
  let s ← saveState
  tryCatchRuntimeEx (do
    let g ← mkFreshExprSyntheticOpaqueMVar q
    let stx ← `(tactic| meet_tac)
    let (left, _) ← withOptions (fun o => o.set `maxHeartbeats (4000 : Nat)) <| withCurrHeartbeats <| Elab.runTactic g.mvarId! stx
    if left.isEmpty then
      let v ← instantiateMVars g
      if v.hasSorry || v.hasExprMVar then s.restore; return none
      return some (← mkExpectedTypeHint v p)
    s.restore; return none) (fun _ => do s.restore; return none)

partial def go (b : IO.Ref Nat) (ty : Expr) : TermElabM Bool := do
  if (← b.get) == 0 then return false
  let ty := ty.headBeta
  match ty with
  | .forallE _ d body bi =>
    if bi.isInstImplicit then
      match ← (try trySynthInstance d catch _ => pure .none) with
      | .some i => return ← go b (body.instantiate1 i)
      | _ => pure ()
    if ← isProp d then
      b.modify (· - 1)
      match ← prove d with
      | some v => go b (body.instantiate1 v)
      | none => return false
    else
      for c in ← cands 3 d do
        if ← go b (body.instantiate1 c) then return true
      return false
  | _ => return true

def level0 (ci : ConstantInfo) : Expr := ci.type.instantiateLevelParams ci.levelParams (ci.levelParams.map fun _ => Level.zero)

def runAll (part parts : Nat) (only : Array Name) (budget : Nat) : TermElabM Unit := do
  let env ← getEnv
  let mut names := #[]
  let some k := env.getModuleIdx? `Justify | throwError "no module"
  for n in env.header.moduleData[k.toNat]!.constNames do
    let some ci := env.find? n | continue
    if (`AE).isPrefixOf n && !n.isInternal && (ci matches .thmInfo _) then
      if only.isEmpty || only.contains n then names := names.push n
  names := names.qsort (·.toString < ·.toString)
  let mut i := 0
  for n in names do
    i := i + 1
    if i % parts != part then continue
    let some ci := env.find? n | continue
    let hyps ← forallTelescope ci.type fun xs _ => xs.filterM fun x => do isProp (← inferType x)
    if hyps.isEmpty then IO.println s!"none {n}"; continue
    let b ← IO.mkRef budget
    let s ← saveState
    let r ← tryCatchRuntimeEx (go b (level0 ci)) (fun _ => pure false)
    s.restore
    IO.println s!"{if r then "met" else "??"} {n} {hyps.size} {budget - (← b.get)}"
    (← IO.getStdout).flush

/-- Does what a theorem supposes, taken by itself, give a contradiction? -/
def clash (only : Array Name) : TermElabM Unit := do
  for n in only do
    let some ci := (← getEnv).find? n | IO.println s!"absent {n}"; continue
    let s ← saveState
    let r ← tryCatchRuntimeEx (do
      forallTelescope ci.type fun _ _ => do
        let g ← mkFreshExprSyntheticOpaqueMVar (mkConst ``False)
        let stx ← `(tactic| first | (exfalso; simp_all; done) | grind)
        let (left, _) ← withOptions (fun o => o.set `maxHeartbeats (20000 : Nat)) <| withCurrHeartbeats <| Elab.runTactic g.mvarId! stx
        return left.isEmpty && !(← instantiateMVars g).hasSorry) (fun _ => pure false)
    s.restore
    IO.println s!"{if r then "CLASH" else "no"} {n}"

set_option maxHeartbeats 0
set_option maxRecDepth 2000
#eval runAll 0 1 #[] 120
