# What the tests cover, and what they don't

A review of 28 December 2026, after #369. What each result has for evidence is in [assurance.md](assurance.md); this page looks across them.

## How it was looked at

- **By breaking them.** `python3 scripts/mutants.py WORKDIR` makes 3,799 small changes, one at a time, in the checks of `ae justify second` (#107–#369) and lists those that no check notices. It takes some five minutes. Run again after #388: 4,339 changes, 155 not noticed, 18 of them in the checks of #377, #383 and #385–#387. Half were in clauses that pick the cases for a count that ought to be nought: broken, they count nought as well. The rest were mostly in what the older results are made to say. So these checks now say too how many cases were asked, and how much the older results said. Of 244 changes to them and to those of #388–#390, three are left unnoticed, all in counts of what never happens. After #380: 4,078 changes, 138 not noticed, one of them in the checks of #376–#380, in a clause and not in a verdict. After #375 there were 3,978, and 138 not noticed, six of them in the checks of #370–#375 and none of these in a verdict. *Noticed: 3,386.* Another 281 loosen an assertion that holds, which nothing can notice. *Not noticed: 132,* some 200 before this review.
- **By counting the ledger.** Which premises each result names, and which kind of evidence it has.
- Not looked at in this way: the older reports (`ae justify` without `second`), the engine and the simulation. The first two have golden files.

## What was found, and mended

1. **Four checks could have passed for nothing.** Those of #171, #174, #182 and a part of #188 said that nothing forbidden is permitted, and would have held if nothing at all were. They now count what is permitted. *The results stand.*
2. **Counts that the texts quote weren't checked.** In some thirty checks they were only printed. Now a change in one fails the check (`counts`). None of the texts was found wrong.
3. **Checks that their rule couldn't fail.** In #355, #358, #360, #363, #365 and #367 a fault is partly defined as differing from the rule that was chosen. They show what the rivals cost, and not that the rule is right. The test that was missing puts those on deals beside the older rules (#368). It found a real fault in #367. *Those of #355 and #360 got theirs in #370:* both hold, and two older rules on who pays were found too wide.
4. **The first results and the later ones had never met.** 42 name two or more of R1–R4, 249 name one of R25, R28, R31, R33, R35 or R38, and none does both. #369 has a first test of the two together, for one thing, and #374 puts the later premises into the first test itself: they pass, and give the same title, where a lie, credit or a threat is read as letting nothing go (#376).

## What is still missing

| Gap | Why it matters | First step |
|---|---|---|
| Results checked with two robots only | a rule may pass for want of somebody that it wrongs: "most partners may let another in" is refuted only with a fourth robot (#380) | done: handing over (#381), sharing (#380), restitution, compensation and burdens (#386); force on bodies, as holds without degrees (#390); left are three goods or more, and force in degrees with three |
| The joined tables in time | #379 has one thing that is sold, given and used while a harm goes on; the rest are joined for one moment only | done for one moment (#382); the same over time |
| More than two facts told wrongly at once | #350 and #352 turn one fact at a time (two were tried for conduct) | the same for deals |
| 22 results with a program and no proof, 79 with a proof and no program | the second pair of eyes is missing; 70 of the 79 are older than #150 | those that the short paper cites |
| The 132 | most sit in clauses that say what another clause says already | the list, from the top |

## Patterns, and what to put together

**Premises.** R25 is named in 172 of the 367 results up to #367, R5 in 140, R31 in 138, R21 in 120. The four are one table (#369): *less only by one's own act, more only by a permitted act, both only where others can tell.* None can be dropped. R1–R4 go together as well (40 of 46 results that name R1 name R4). *So the results rest on about three groups:* what a dialogue presupposes (R1–R4), what changes somebody's standing (R5, R21, R25, R31), and what force may do and who has to be heard (R15, R18, R20, R28, R33).

**Four kinds of check** do nearly all the work in `second`:

| Kind | About | What it can show |
|---|---|---|
| every rule of a kind is tried, and the conditions pick one | 44 | that the conditions leave one rule. *The strongest:* the rule isn't put in |
| rules written down as their texts say, on every case | 54 | that rules clash. *It has found most of our mistakes* |
| every history up to some length | 36 | that something never happens, within the bound |
| a few rivals, and what each does wrong | 14 | what the rivals cost. *The weakest,* see 3 above |

(They overlap, and were counted by the shape of the code.)

**Proofs.** Some fifty theorems say that conditions leave one rule. Their proofs are a few steps of logic, so all the weight is in the conditions. There is nothing to be gained by proving them from one general theorem. *What has to be reviewed is whether the conditions are true.*

**Code.** Printing and checking counts, and finding which rules pull apart, are each in one place now (`counts`, `pull_apart`); the older tables still have their own copies of the second.

## Before adding a check

1. Can the rule that was chosen fail it? If a fault is defined by the rule, no.
2. Would it hold if nothing were permitted, or everything? Count both.
3. Does it count harm that nobody has to prevent? ([exceptions.md](exceptions.md))
4. Has the rule been put into the table of its kind, beside the older ones?
5. What did older results say of such a case? A table can't show a rule that was left out of it (#371, #373).
6. Whose certainty is "sure" in it? (#372)
7. Break it: `scripts/mutants.py`.
