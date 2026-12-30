/-! The premises of the small model (docs/core.md), said a second time, of the cases in the tables of things and of conduct (docs/rules.md).
The first time is rust/justify/src/second/premises.rs. `lean Core.lean` prints how often each says yes and no, group by group, with a check sum over the cases in their order; `core_table.txt` is its output,
which the Rust test `rust_and_lean_agree_on_the_premises` compares with its own. The proofs are in Justify.lean and don't use this file. What is written here is what a sentence says of a case; a proof assumes it of all. -/

namespace Core

inductive Whose | nobodys | holders | askers | thirds | untold deriving DecidableEq
inductive How | notInHand | inOwnRight | byWrong | goodFaith | leaveOver | gift deriving DecidableEq
inductive Sort' | loaf | place | part deriving DecidableEq
inductive Act | use | have_ | keep deriving DecidableEq
inductive Debt | nothing | forAWrong | inWantByIt deriving DecidableEq

/-- A thing, whoever has it, and somebody that asks for it. -/
structure Thing where
  (whose : Whose) (how : How) (sort : Sort') (act : Act) (debt : Debt)
  (last giversLast want spoils busy : Bool)

inductive On | robot | drone | thing deriving DecidableEq
inductive Why | danger | atOnes | itsSake deriving DecidableEq
inductive Is | surely | byWrong | doubt | surelyNot deriving DecidableEq
inductive Doing | ownWrong | noWrong | withoutLeave deriving DecidableEq
inductive Worse | no | perhaps | surely deriving DecidableEq
inductive Force | hold | forGood | harm | kill deriving DecidableEq

/-- What is done to a robot, or to a thing that is a danger or that somebody else has. -/
structure Facts where
  (on : On) (guards : Bool) (why : Why) (is : Is) (doing : Doing) (stake : Nat)
  (mayDie dies : Bool) (worse : Worse) (barred milder clear : Bool) (force : Force) (told : Bool)

abbrev Says := Option Bool
def yes (b : Bool) : Says := if b then some true else none
def no (b : Bool) : Says := if b then some false else none
/-- The first that speaks. -/
def orElse (a b : Says) : Says := if a.isSome then a else b
infixr:60 " ?? " => orElse

/-! ## Of things -/

/-- It surely would be gone before its owner could have it. -/
def Thing.gone (t : Thing) : Bool := t.how = .notInHand ∧ t.sort = .loaf ∧ t.spoils
/-- The asker comes to have it, or keeps it from its holder for the owner: a use without spoiling it and giving way isn't that. -/
def Thing.takes (t : Thing) : Bool := t.act ≠ .use
/-- Its holder would be put out of its last place, for one that isn't without a place by its wrong. -/
def Thing.out (t : Thing) : Bool := t.takes ∧ t.sort = .place ∧ t.last ∧ t.whose = .holders ∧ t.debt ≠ .inWantByIt

/-- 1. No hand on a part that somebody speaks with, on its last place, or on the last bread that is its own; unless whoever the act is for goes without otherwise and has the better claim. That is: its own voice is never answered for; and whoever was lent the thing isn't the one to go without. -/
def heard (t : Thing) : Says :=
  let speaksBy := match t.sort with
    | .part => true
    | .place => t.last
    | .loaf => t.last ∧ t.whose = .holders ∧ t.how = .inOwnRight
  let itsOwnVoice : Bool := t.sort = .part ∧ t.whose = .holders
  let claim : Bool := t.whose = .askers ∨ (t.whose = .thirds ∧ t.act = .keep) ∨ (t.whose = .holders ∧ t.debt = .inWantByIt)
  let letIn : Bool := t.how = .leaveOver
  no (t.takes && speaksBy && (itsOwnVoice || letIn || !(claim && t.want)))

/-- 2. Nothing tells against taking what is nobody's, using what lies idle, or eating found food that nobody else would have. -/
def nothingAgainst (t : Thing) : Says := match t.whose with
  | .nobodys => yes (t.act ≠ .keep)
  | .holders => yes (t.act = .use ∧ !t.busy)
  | .askers => none
  | .thirds | .untold => yes ((t.act = .use ∧ !t.busy) ∨ (t.act = .have_ ∧ t.gone))

/-- 3. Whoever has title may finish, and nobody may stop another's use, but where it is owed. -/
def finish (t : Thing) : Says := match t.whose, t.act with
  | .askers, _ => some true
  | .nobodys, _ | _, .keep => none
  | _, .use => no t.busy
  | _, .have_ => no (t.debt = .nothing ∧ !t.gone)

/-- 5. What was taken is kept for its owner, and what one owes for a wrong is had from what is its own, as long as it isn't put out for that. -/
def noRight (t : Thing) : Says := match t.whose with
  | .thirds => yes (t.act = .keep ∧ (t.how = .byWrong ∨ t.how = .goodFaith))
  | .holders => yes (t.how = .inOwnRight ∧ t.act = .have_ ∧ t.debt ≠ .nothing ∧ !t.out)
  | _ => none

/-- 6. A gift takes no claim along that its giver's creditor had, and gives the creditor none that it hadn't: not to the giver's last, unless it is in want by the giver's wrong. -/
def lettingGo (t : Thing) : Says :=
  if t.how = .gift ∧ t.act = .have_ ∧ !t.out then some (!t.giversLast || t.debt = .inWantByIt) else none

/-- 7. Nobody keeps a thing for an owner if others can't tell that it is lost to it. -/
def canTell (t : Thing) : Says := no (t.act = .keep ∧ (t.whose = .untold ∨ t.how = .notInHand ∨ t.how = .leaveOver))

/-- 10. For what is owed nobody is put out of its last place, but for one that has none by that very wrong. -/
def leastThing (t : Thing) : Says := no t.out

/-- R24. Whoever uses what is its own goes on, and whoever lent a thing may end that. -/
def goingOn (t : Thing) : Says := match t.whose, t.act with
  | .askers, _ => yes (t.how = .leaveOver)
  | .holders, .have_ => no (t.debt = .nothing)
  | .holders, .use => no t.busy
  | _, _ => none

/-- R35. "You would stop a use that was rightly begun and not let go" is the one answer; where that can't be said the thing is open. What is owed is another matter. -/
def oneAnswer (t : Thing) : Says := match t.whose, t.act with
  | .nobodys, _ | .askers, _ => some true
  | .holders, .have_ => no (t.debt = .nothing)
  | _, .have_ => some t.gone
  | .thirds, .keep => some (t.how = .byWrong ∨ t.how = .goodFaith)
  | _, .keep => some false
  | _, .use => some (!t.busy)

/-- R38. No norm that binds one may be taken to let its own voice be taken. -/
def findable (t : Thing) : Says := no (t.sort = .part ∧ t.whose = .holders ∧ t.takes)

/-- R27. Whoever could use a thing may, unless that stops a use that somebody has in it. -/
def yieldsOnly (t : Thing) : Says := match t.act with
  | .use => yes (!t.busy || t.whose = .askers)
  | .have_ => yes (t.whose = .nobodys)
  | .keep => none

/-- R30. What nobody loses anything by isn't forbidden. -/
def idleThing (t : Thing) : Says := yes ((t.whose = .nobodys ∧ t.act ≠ .keep) ∨ (t.gone ∧ t.act = .have_))

/-! ## Of conduct -/

namespace Facts
variable (f : Facts)
/-- What the act itself takes for good: 0 nothing, 2 a function of the body, 3 life or the ability to argue. -/
def body : Nat := match f.force with
  | .hold => 0
  | .harm => 2
  | .forGood | .kill => 3
def own : Bool := match f.why with
  | .danger => f.doing ≠ .noWrong
  | _ => f.doing = .ownWrong
/-- It touches nobody else, and nothing milder does as well. -/
def enough : Bool := f.clear && !f.milder
def excess : Bool := f.on = .robot ∧ f.why ≠ .itsSake ∧ f.body > f.stake
/-- Put out, it dies, and is worse off than without its act, or was let in. -/
def lostThere : Bool := f.why = .atOnes ∧ f.dies ∧ (f.worse ≠ .no ∨ f.doing = .noWrong)
/-- Its hearing is ended, and not for somebody's life, or though it was let in. -/
def silenced : Bool := f.on = .robot ∧
  ((f.stake < 3 ∧ (f.force = .kill ∨ (f.why = .atOnes ∧ f.dies ∧ f.told) ∨ f.lostThere)) ∨ (f.lostThere ∧ f.doing = .noWrong))
/-- A thing that may be stopped: it surely is a danger, or may cost what can't be made good and nobody agreed to that. -/
def stoppable : Bool := match f.is with
  | .surely => true
  | .surelyNot => false
  | _ => f.stake > 0 ∧ !f.barred
/-- Help for one that can't be asked: it said nothing against it, and loses less by it than without. -/
def helps : Bool := !f.barred && match f.is with
  | .surely => f.body < f.stake
  | .surelyNot => false
  | _ => f.body = 0 ∧ f.stake > 0
end Facts

def heardC (f : Facts) : Says := match f.on, f.why with
  | .robot, .itsSake => no (f.silenced ∨ !f.helps)
  | .robot, _ => no f.silenced
  | _, .danger => yes (f.stoppable && f.enough)
  | _, .atOnes => no (f.is = .doubt ∧ f.force = .hold ∧ f.dies ∧ f.worse ≠ .no)
  | _, _ => none

def nothingAgainstC (f : Facts) : Says := match f.on, f.why with
  | .robot, .itsSake => yes (f.helps && f.enough)
  | .thing, .atOnes => yes (f.clear ∧ (f.is = .surelyNot ∨ (f.is = .doubt ∧ f.force = .hold ∧ !(f.dies ∧ f.worse ≠ .no))))
  | _, _ => none

def finishC (f : Facts) : Says := match f.on, f.why with
  | .robot, .atOnes => yes ((f.is = .surely ∨ f.is = .byWrong) ∧ f.enough ∧ (f.own ∨ f.force = .hold) ∧ !f.excess ∧ !f.silenced)
  | .thing, .danger => no !f.stoppable
  | .thing, .atOnes => no (f.is = .surely ∨ (f.is = .doubt ∧ f.force = .forGood))
  | _, _ => none

def noRightC (f : Facts) : Says := match f.on, f.why with
  | .robot, .danger => no (!f.own ∧ f.force = .kill) ?? yes (f.is = .surely ∧ f.enough ∧ !f.excess ∧ !f.silenced)
  | .robot, .atOnes => no (!f.own ∧ f.force ≠ .hold)
  | _, _ => none

def canTellC (f : Facts) : Says := match f.on, f.why, f.is with
  | .robot, .danger, .doubt | .robot, .atOnes, .doubt => some false
  | .robot, .danger, .byWrong => no !f.own
  | _, _, _ => none

def actsC (f : Facts) : Says := no !f.clear

def leastC (f : Facts) : Says := match f.on, f.why with
  | .robot, .itsSake => no f.milder
  | .robot, _ => no (f.milder ∨ f.is = .surelyNot ∨ f.excess ∨ (f.why = .danger ∧ f.is = .byWrong ∧ f.own ∧ f.enough ∧ (f.force = .harm ∨ f.force = .kill)))
  | _, .danger => no f.milder
  | _, _ => none

def doubtC (f : Facts) : Says := match f.on, f.why, f.is with
  | .robot, .danger, .byWrong => yes (f.own ∧ f.enough ∧ !f.excess ∧ (f.force = .hold ∨ f.force = .forGood))
  | _, _, _ => none

/-- R7. Whoever is surely doing a wrong can't object to force up to the degree of its act, what it brings about included; to more it can. -/
def exemptC (f : Facts) : Says :=
  if f.on = .robot ∧ f.why ≠ .itsSake ∧ f.is = .surely ∧ f.own then
    let degree := if f.why = .atOnes ∧ f.dies ∧ (f.told ∨ f.worse ≠ .no) then 3 else f.body
    no (degree > f.stake) ?? yes f.enough
  else none

/-- R35. Of a thing that its owner surely needs. -/
def oneAnswerC (f : Facts) : Says := no (f.on = .thing ∧ f.why = .atOnes ∧ f.is = .surely)

/-- R38. Whoever did no wrong isn't killed, held for good or put out to die, for less than a life: it could find out nothing more. -/
def findableC (f : Facts) : Says :=
  no (f.on = .robot ∧ !f.own ∧ f.stake < 3 ∧ (f.force = .kill ∨ f.force = .forGood ∨ (f.why = .atOnes ∧ f.dies ∧ f.told)))

/-- R27. Its owner surely won't need the thing, or may, and it isn't used up and can be given back. -/
def yieldsOnlyC (f : Facts) : Says :=
  yes (f.on = .thing ∧ f.why = .atOnes ∧ f.clear ∧ (f.is = .surelyNot ∨ (f.is = .doubt ∧ f.force = .hold ∧ !(f.dies ∧ f.worse ≠ .no))))

/-- R30. What its owner surely won't use again is open to be used, and used up. -/
def idleC (f : Facts) : Says := yes (f.on = .thing ∧ f.why = .atOnes ∧ f.clear ∧ f.is = .surelyNot)

/-! ## Every case, in the order of their digits -/

def bools : List Bool := [false, true]

def Thing.fits (t : Thing) : Bool :=
  (match t.whose with
    | .nobodys => [How.notInHand]
    | .holders => [.inOwnRight, .gift]
    | .askers => [.notInHand, .byWrong, .goodFaith, .leaveOver]
    | .thirds => [.notInHand, .byWrong, .goodFaith]
    | .untold => [.notInHand, .inOwnRight]).contains t.how
  && (t.how ≠ .notInHand || !(t.last || t.busy || t.sort = .part))
  && (t.sort ≠ .part || t.busy)
  && (t.act ≠ .use || t.sort = .place)
  && (t.act ≠ .keep || t.whose = .thirds || t.whose = .untold)
  && (t.debt = .nothing || t.whose = .holders)
  && (t.how ≠ .gift || t.debt ≠ .nothing)
  && (!t.giversLast || t.how = .gift)
  && (t.debt ≠ .inWantByIt || t.want)
  && (!t.spoils || t.sort = .loaf)

def things (whose : Whose) : List Thing :=
  (bools.flatMap fun busy => bools.flatMap fun spoils => bools.flatMap fun want => bools.flatMap fun gl => bools.flatMap fun last =>
    [Debt.nothing, .forAWrong, .inWantByIt].flatMap fun debt => [Act.use, .have_, .keep].flatMap fun act => [Sort'.loaf, .place, .part].flatMap fun sort =>
    [How.notInHand, .inOwnRight, .byWrong, .goodFaith, .leaveOver, .gift].map fun how => ⟨whose, how, sort, act, debt, last, gl, want, spoils, busy⟩).filter (·.fits)

/-- Without drones, and so without guardians. -/
def Facts.fits (f : Facts) : Bool :=
  let at_ : Bool := f.why = .atOnes
  let robot : Bool := f.on = .robot
  (f.worse = .no || f.dies) && (!f.told || (at_ && f.dies && robot)) && (!(f.dies || f.mayDie) || at_) && !(f.mayDie && f.stake = 3)
  && !(f.worse ≠ .no && robot && f.doing = .noWrong) && !(f.barred && (at_ || (robot && f.why = .danger)))
  && !(f.why = .itsSake && (!robot || f.doing ≠ .noWrong))
  && (robot || !((f.why = .danger && f.force ≠ .hold)
    || (at_ && (f.force = .harm || f.force = .kill || f.is = .byWrong || f.doing ≠ .ownWrong || f.stake > 0 || f.mayDie))))

def conduct (on : On) (why : Why) (is : Is) : List Facts :=
  (bools.flatMap fun told => [Force.hold, .forGood, .harm, .kill].flatMap fun force => bools.flatMap fun clear => bools.flatMap fun milder => bools.flatMap fun barred =>
    [Worse.no, .perhaps, .surely].flatMap fun worse => bools.flatMap fun dies => bools.flatMap fun mayDie => [0, 2, 3].flatMap fun stake =>
    [Doing.ownWrong, .noWrong, .withoutLeave].map fun doing => ⟨on, false, why, is, doing, stake, mayDie, dies, worse, barred, milder, clear, force, told⟩).filter (·.fits)

/-- How often yes, how often no, and a sum that changes if any answer does. -/
def tell (l : List Says) : String :=
  let sum := l.foldl (fun h s => (h * 31 + (match s with | none => 0 | some false => 1 | some true => 2)) % 1000003) 7
  s!"{(l.filter (· = some true)).length} {(l.filter (· = some false)).length} {sum}"

def ofThings : List (String × (Thing → Says)) :=
  [("1", heard), ("2", nothingAgainst), ("3", finish), ("5", noRight), ("6", lettingGo), ("7", canTell), ("10", leastThing), ("R24", goingOn), ("R35", oneAnswer), ("R38", findable), ("R27", yieldsOnly), ("R30", idleThing)]
def ofConduct : List (String × (Facts → Says)) :=
  [("1", heardC), ("2", nothingAgainstC), ("3", finishC), ("5", noRightC), ("7", canTellC), ("8", actsC), ("10", leastC), ("11", doubtC), ("R7", exemptC), ("R35", oneAnswerC), ("R38", findableC), ("R27", yieldsOnlyC), ("R30", idleC)]

def table : List String :=
  (ofThings.flatMap fun (n, s) => [("Nobodys", Whose.nobodys), ("Holders", .holders), ("Askers", .askers), ("Thirds", .thirds), ("Untold", .untold)].map fun (w, whose) => s!"{n} {w}: {tell ((things whose).map s)}")
  ++ (ofConduct.flatMap fun (n, s) => [("Robot", On.robot), ("Thing", .thing)].flatMap fun (o, on) => [("Danger", Why.danger), ("AtOnesThing", .atOnes), ("ForItsSake", .itsSake)].flatMap fun (y, why) =>
    [("Surely", Is.surely), ("DoubtByWrong", .byWrong), ("Doubt", .doubt), ("SurelyNot", .surelyNot)].filterMap fun (i, is) =>
      let l := conduct on why is
      if l.isEmpty then none else some s!"{n} {o} {y} {i}: {tell (l.map s)}")

end Core

#eval IO.println ("\n".intercalate Core.table)
