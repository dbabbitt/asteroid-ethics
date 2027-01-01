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

## Which tables have been compared

Nine tables each give a verdict on every case of their kind. Two of them may speak of one case and not say the same: #408, #409, #411, #414 and #415 each found that. *So every pair is listed here,* and a test (`every_two_tables_are_compared_or_excused`) fails if one is missing, or if the check that is named doesn't use both.

| Table | In the program | From |
|---|---|---|
| conduct | `one_rule` | #248 |
| two at once | `against_rival` | #249 |
| guardians | `guarded` | #190 |
| rooms | `may_put_out` | #247 |
| things | `may_have` | #352 |
| deals | `passes` | #356 |
| harms | `harm_answered` | #289 |
| neglect | `neglect_answered` | #361 |
| who pays | `has_to_pay` | #370 |

*Not tables of their own:* `fits`, `one_place_left`, `one_rule_with_step` and `one_rule_told_all` (#523, #525: the table on conduct, told besides who chose the last step, and whether an act helps by itself), `thing_fits` (which cases there are), `one_answer_on_things` (the table of things, asked in another way), `against_rival_since` and `against_rival_now` (that on two at once, as mended in #416 and #563), `one_rule_until_563` and `may_have_until_563` (the tables as they stood until #563), `first_answers` (whoever had the source of a harm before, #430, beside the tables on harms and on who pays).

*Compared:* one check asks both. *Through:* both were compared with a third, and agree with it where they meet. *Apart:* no case in common, for the reason given. That is said by hand, so **doubt it first**. *Open:* not done yet.

| One | The other | | By what |
|---|---|---|---|
| conduct | two at once | compared | `several_at_once` (#249) |
| conduct | guardians | compared | `wards_and_rooms` (#411) |
| conduct | rooms | compared | `wards_and_rooms` (#411) |
| conduct | things | compared | `its_owners_to_say` (#563); and as they were before it, `one_act_two_tables` (#409), `burnt_boats` (#436) |
| conduct | deals | apart | a deal moves a title, and no force is asked about |
| conduct | harms | compared | `where_harm_comes_from` (#289) |
| conduct | neglect | compared | `neglect_and_conduct` (#378) |
| conduct | who pays | compared | `force_and_payment` (#418) |
| two at once | guardians | apart | there both are robots, and here one is a drone; who goes first is #250 |
| two at once | rooms | through | conduct |
| two at once | things | compared | `rivals_and_things` (#416) |
| two at once | deals | apart | to whom the owner gave its word is an input there |
| two at once | harms | apart | nobody has been harmed yet |
| two at once | neglect | apart | nobody has been harmed yet |
| two at once | who pays | through | conduct |
| guardians | rooms | through | conduct |
| guardians | things | apart | a drone isn't a thing that anybody may have (#11) |
| guardians | deals | apart | what a drone's word moves is in the table of deals alone (#188) |
| guardians | harms | compared | `wards_and_harms` (#414) |
| guardians | neglect | apart | that the guardian did its drone wrong is an input there |
| guardians | who pays | through | conduct |
| rooms | things | through | conduct |
| rooms | deals | apart | one moves somebody and the other a title |
| rooms | harms | apart | one says who goes, the other who answers for a harm that is done; what it costs to be put out is #418 |
| rooms | neglect | apart | one says who goes, the other who bears the loss |
| rooms | who pays | through | conduct |
| things | deals | compared | `deals_and_things` (#371) |
| things | harms | apart | what is owed is an input to the table of things |
| things | neglect | compared | `neglect_and_conduct` (#378) |
| things | who pays | compared | `friends_and_things` (#417) |
| deals | harms | compared | `in_anothers_hands` (#419) |
| deals | neglect | apart | a promise or a deposit is an input to the table of neglect |
| deals | who pays | apart | a deposit is an input to the table of who pays |
| harms | neglect | compared | `who_owes_thrice` (#415) |
| harms | who pays | compared | `who_owes_thrice` (#415) |
| neglect | who pays | compared | `who_owes_thrice` (#415) |

*Beside results without a table, conduct:* `operate_on_a_doubt` (#437, with #181 and #187), `not_needed_or_not_used` (#438, with #113).

*The reasons were gone through once* (#418, #419): two of nineteen didn't hold, and both hid a fault. With them three more pairs turned out to meet by way of conduct. Fourteen are left.

*Two at a time isn't all.* #421 put deals, things and who owes on one course of events, and found that a rule that was right for one step let somebody off over two. So a rule on *a step* is also to be tried on several in a row: `courses` in the program goes through every course of events up to a length, given what may come next (#421 and #428 use it).

### <a id="never-reached"></a>What no comparison reaches

`scripts/coverage.py` lists the outcomes of single conditions that no comparison brings about. There were 22 of 262 when it was written. *Going through them found two faults,* #436 and #437, in the table on conduct and that on things. 17 are left. Each is one sentence that no other table speaks of:

| Table | What never comes about | Why no other table asks it |
|---|---|---|
| conduct | somebody uninvolved is left worse off (`clear` is never false) | #174 forbids it whatever else holds; no other table has a bystander |
| conduct | a drone that is killed | #188 forbids it whatever else holds |
| conduct | a *thing* that may be a danger, on a doubt | only #182 speaks of stopping what has done nothing yet; who pays for that is asked once it is stopped |
| conduct | a drone whose own wrong made the doubt | there is none: a drone does no wrong (#188). The words stand there for the reader |
| guardians | a hold, or a word to whoever sent it, that wouldn't help | the table on conduct takes it as given that an act does what it is for |
| things | one's own thing that one uses | nobody else is touched |
| deals | the last of what one argues with, sold | it doesn't pass (#292), and is then its giver's in the table of things |

*Doubt these first,* and look here again when a table gets a new input.

**Whoever adds a table** gives it one function, lists it above, and adds its pairs. A verdict that is written out twice can change in one place only: until #415 the table on neglect was, and that on rooms.

## <a id="the-records"></a>The records, and how to add or change a result

What the project holds is data in `rust/records`, and the pages are printed from it. *The code is the source and the pages follow.* In words alone nobody can ask what rests on what.

1. Change the record: a premise, a result (`src/results/`) or a decision (`src/decisions.rs`). A new result also gets a line in `src/claims.rs`: what it claims, what was tried, and what is an input or a reading. A premise is named by a value of the program, so a slip doesn't compile.
2. `ae records write` prints the tables again and puts the counts right.
3. `ae records check` says what is wrong, and two tests run it (`rust/tests/records.rs`).

| What is checked | What it is good for |
|---|---|
| whoever amends a result says of each older one that names it whether it still stands (since #550) | #406 went on resting on what #479 had changed, and nobody noticed for 67 results (#546) |
| what a row says in words names the same premises and results as its data | the two can't drift apart |
| each theorem is in the Lean file, in the namespace that is named, or there is only one of that name | many theorems have the same last name |
| nothing takes as given what takes it as given | no circle |
| every amendment in the records is in the list of those for which both papers were read, and the other way round | the list and the records can't drift apart |
| a criticism that is called answered names the result that answers it; an open question has one of four states; a claim from the literature has one of five kinds | a slip of the pen doesn't build |
| every result since #61 has a line in the map for reviewers | nobody has to remember it |
| what the program finds and we have to explain has its note (`notes.rs`), and no note is about something that is no longer so | a new pattern is looked at when it comes up |
| a sentence that quotes a count is filled in by the program | three in decisions-as-code.md had drifted (35 for 39, twelve for 11, ten for 16) |
| two decisions with the same rule in code are cases of one rule (`rust/records/src/one.rs`), or have a reason why not | to change one is to change them all (#551) |
| two decisions that ask the same facts and part have a reason that tells their cases apart (`TOLD_APART` in `decided.rs`) | else they contradict each other |

*To ask it:* `ae records show 407`, `without R33` (what falls with it), `named 407` (which criticisms, questions, decisions and claims from the literature name it), `limits` (results whose text doesn't say what their check can't see), `reread` (amendments from before #550 that nobody has gone through; it looks at the full texts too), `overlap` (decisions whose rules are the same), `idle`, `review`.

*What is still written by hand:* whatever stands around the tables, the full texts in docs/results/, and the sections of criticisms.md that make the case for each. *After a change to a decision,* build again once `ae records write` has written: some checks have the pages built in.

## <a id="the-premises"></a>The premises in the program, and how to change one

The eleven sentences of the small model ([core.md](core.md), twelve premises of the ledger) are in one file, `rust/justify/src/second/premises.rs`. *Each is one function a table:* what it says of a thing, and what it says of an act, which is yes, no or nothing. The checks that ask the sentences themselves (#402, #406) use these functions. (Until 29 December 2026 they were clauses in two long functions, and nothing said which premise a clause belonged to.)

- `ae justify core` asks each of them of all 7326 cases, in no time: how often it speaks, and how often it alone does. *If two contradict each other, if one denies what a table says or what the papers print, or if a case is left open,* it says which, how often, and gives a case.
- `ae justify decisions` prints every decision, whether it is in use, and what it serves (#515). *That list, `register.rs`, is what counts.* To add a decision or to give one up, change it there first; the tests then say what else has to follow.
- `ae justify core R31` lists what rests on a premise: every result that names it, and whether that has a program or a proof. It also shows the words in which Lean's proofs assume it.
- *Six more stand beside them* (R7, R24, R27, R30, R35, R38). They follow from the eleven, or are another way to the same, and are said in words of their own. The command fails if one contradicts the eleven. *R8 speaks of drones,* which the small model leaves out: it is in the same file, and a test asks it beside the table on conduct.
- *Each is said twice,* in Rust and in `lean/Core.lean`. A test compares the two in every case, by groups, and names the group in which they part.

**To change a premise:**

1. `ae justify core R…`, for what will have to be looked at.
2. Change its function in `premises.rs`, and nothing else. `ae justify core` then says whom it contradicts. *That is the moment to stop,* if the change was only tried.
3. Change the tables where they disagree (`one_rule`, `may_have`). `ae justify second` says which older results object.
4. Change the sentence in core.md, in the papers and in the ledger. Tests compare numbers, names and lines, and that both papers print the same.
5. Change it in `lean/Core.lean` too, and run `lean Core.lean > core_table.txt` there. The test `rust_and_lean_agree_on_the_premises` fails until both say the same.
6. Change what the proofs in `lean/Justify.lean` assume, if they do. `premises.rs` quotes these words, and a test fails if they change, so that neither is changed without a look at the other.

**What this doesn't reach.**

- *Two of the eleven say nothing of a single case* (4, whose a thing is doesn't turn on who argues; 9, no blame for what can't be done). They are about a whole rule. They are asked where rules are gone through, in the words of each such check.
- *That the words a proof assumes mean what `Core.lean` says of a case* is seen by reading. A proof speaks of any history, and a table of one moment.
- *The other premises of the ledger are in no shared place.* Each check that uses one says it again for its own small world, with its own facts. `ae justify core R…` says so, and lists the checks. So a change to one of these isn't felt everywhere at once: the list has to be gone through by hand. The checks that go through all rules of a kind say some of the eleven again as well.
- That the tables, or Lean and Rust, agree isn't a second witness. All were written by the same hand. It does find slips: a clause that was thought to be gone from the fifth sentence was found so.

*What it found at once:* the papers say that whoever acts against another has to be sure, and the short one didn't say that this isn't asked of whoever only helps one that can't be asked (#181). Now it does.

## Which facts each table asks

[terms.md](terms.md) has every fact beside every table: asked, not asked and why, or open. `python3 scripts/coverage.py WORKDIR` lists which branches of a table no comparison with another one reaches. Why both: [patterns.md](patterns.md).

## Before adding a check

1. Can the rule that was chosen fail it? If a fault is defined by the rule, no.
2. Would it hold if nothing were permitted, or everything? Count both.
3. Does it count harm that nobody has to prevent? ([exceptions.md](exceptions.md))
4. Has the rule been put into the table of its kind, beside the older ones? And beside the other tables that speak of the same act ([above](#which-tables-have-been-compared))?
5. What did older results say of such a case? A table can't show a rule that was left out of it (#371, #373).
6. Whose certainty is "sure" in it? (#372)
7. Break it: `scripts/mutants.py`.
