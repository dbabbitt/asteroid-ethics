# The papers, the premises and the code

*The author asked* whether the code says what the papers say, and whether the premises stand cleanly in it (31 December 2026, #505). What a test holds is marked. The rest was read.

## The premises in the code

Each premise of the ledger (R1 to R39, with the primed ones) has one place, and `ae justify second` fails if one is nowhere, or in two places. 20 have a function of their own, 6 are what a model is made of, 13 follow from others and need none, and 4 aren't used.

| Premise | In the code |
|---|---|
| R1 | no function; it follows from the test with R12 |
| R2 | no function; it follows from R19 with F4 |
| R3 | the model in `justify.rs` |
| R4 | no function; it follows from R13 with R5 |
| R5 | a function of its own: *Letting go* |
| R6 | no function; it follows from R26 with F10, where force can be measured |
| R7 | a function of its own: *The exemption* |
| R7′ | not used: a rival: consistent, and not adopted |
| R7″ | no function; it follows from R5 with R21, read of what one is entitled to |
| R7‴ | not used: not needed since #169 |
| R8 | a function of its own: *Prevention* |
| R9 | the model in `force.rs` |
| R10 | no function; it follows from F8, for a robot that holds for another; else a reading |
| R11 | no function; it follows from R16 with F9 |
| R12 | the model in `characterise.rs` |
| R13 | the model in `openness.rs` |
| R14 | the model in `burdens.rs` |
| R15 | a function of its own: *Whoever made the doubt bears it* |
| R16 | no function; it follows from R17 with publicity |
| R17 | a function of its own: *Let me finish* |
| R18 | a function of its own: *Being heard* |
| R18′ | not used: not asked of owners since #154; a community may adopt it |
| R19 | a function of its own: *Let me finish* |
| R20 | a function of its own: *No blame for what can't be done* |
| R21 | a function of its own: *No right from a wrong* |
| R22 | no function; it follows from R19, R23 and F9 |
| R23 | a function of its own: *Arguing finds, it doesn't make* |
| R24 | a function of its own: *Going on* |
| R25 | a function of its own: *What others can tell* |
| R26 | no function; it follows from R27 with F9 |
| R27 | a function of its own: *It yields only to security* |
| R28 | a function of its own: *The least that is enough* |
| R29 | no function; it follows from R21 with R19, where the attacker can still be heard |
| R30 | a function of its own: *No idle prohibition* |
| R31 | a function of its own: *Acts, not circumstances* |
| R32 | not used: not needed for bodies since #202 |
| R33 | a function of its own: *Being heard* |
| R34 | no function; it follows from R33 with R37 |
| R35 | a function of its own: *The answer that counts* |
| R36 | no function; it follows from the second part of R13 with R23 |
| R37 | a function of its own: *Only what tells against it* |
| R38 | a function of its own: *A norm can be found* |
| R39 | the model in `second/tables.rs` |

*The functions* are in `rust/justify/src/second/premises.rs`. Each says yes, no or nothing of every case in the table of things and in that of conduct. Beside each stand the words in which Lean's proofs assume it, and a test fails if those change. Lean says them a second time (`lean/Core.lean`), and the answers are compared case by case.

**What is less clean than that:**

- *Two functions say nothing of any single case:* R23 (arguing finds, it doesn't make) and R20 (no blame for what can't be done). They are about whole rules, and are asked where rules are gone through.
- *Six premises are only in the shape of a model,* R39 among them, which is P5 of the papers. To change one of these is to change a model, and not a line.
- *"No function; it follows" is only as good as the derivation.* Where that has a condition, as R10 and R29 have, a rule may lean on the reading without saying so.
- *R6, R26 and R34 have no name in the code at all.* To look for them there finds nothing.
- *The facts (F1 to F11) aren't in the register.* F5, F7, F8, F10 and F11 aren't named in the code. They are in what the models can say.

## The papers against the code

| What | How it is held |
|---|---|
| P1 to P5 are worded alike in both papers | test (`both_papers_print_the_same_premises`) |
| what the papers print of P1 to P4 and of force agrees with the tables | test (#403, #404) |
| both print the six questions on force that the checker asks | test (`the_papers_print_six_questions`) |
| every theorem they name exists, and says what it said when it was cited | test (`cited_theorems_are_pinned`) |
| every result amended later was looked up in them | test (`the_papers_were_read_after_each_amendment`) |
| the counts that they print, as "336 cases", are in the program's output | looked up on 31 December 2026 |
| who counts as somebody that argues | read: "whoever others can't rule out will argue is covered, asleep, ill or still growing" is what `faculties.rs` says (#501) |
| every sentence of the short paper from section 2 to section 9 | read on that day, beside the results |
| every sentence of the long paper | read on the same day, beside the results that amended or added to it |

**One mismatch was found, in the short paper, and is mended.** It said that of two of whom one has to go, it is the one that did the wrong. Since #498 the last step goes before the wrong. The register of amendments had these down as "not named there". *That was so of the number, and not of the matter.* So whoever adds a row there has to look for what a result says, and not only for its number. The long paper has the sentence now as well.

**Three more were found when the long paper was read as a whole.** Appendix A still said that a wrongdoer keeps the place it lives in, though section 6 had it right since #456. Section 6 left it to a reading whether a robot that was threatened into a wrong answers for it, which #478 had settled. And section 1.1 let a critic that answers only what reaches it claim more than #485 allows. *All three were cases that one place had right and another hadn't.* The register asks whether a paper was looked at, and not whether every place in it was.

**Proved in Lean, and not run a second time.** Of the 195 that the short paper names, for 15 the ledger names no run beside the proof. For the long one it is 74 of 468. That is no gap in the proofs. But a run has found what a proof can't show, that the premises can be met (#490). Those of the short paper are: `actual_fails_every`, `answers_belong`, `bridge_needed`, `bridge_of_publicity`, `certain`, `hurry_only`, `never_closed`, `never_good`, `no_price`, `place_kept`, `refuted`, `rivals_every_length`, `ruined`, `secure_iff_exclusive`, `unseen_title`.
