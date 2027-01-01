# Rivals switched on

What would change if a choice had been made the other way. Each line switches one rival on, in the table of conduct (14,336 cases, #248) or of things (542 cases, #352), and compares its verdicts with ours (#354).
The rules are in [rules.md](rules.md), and the choices made by Claude and not yet reviewed in [decisions.md](decisions.md).

**This doesn't rank them.** A case is a kind of situation, not how often it happens, and how many live is no measure of which rule is right. It shows what hangs together, and whom a choice falls on.

- *Permits, forbids:* cases that the rival permits and we don't, and the other way round.
- *Ends one in the right, in the wrong:* of what it permits besides, the cases in which the act kills somebody, puts it out to die or takes its voice.
- *Saves, loses:* cases in which somebody can't do without what the rival permits besides, or what it refuses.
- *Goes with it:* the results that say the opposite in some case, and would have to be given up or amended too. Where there is one, the choice stands alone and is easily reversed.

| The rival | instead of | permits | forbids | ends one in the right | in the wrong | saves | loses | goes with it |
|---|---|---|---|---|---|---|---|---|
| one without leave may be put out to die, if left no worse than without coming | #341 | 28 | 0 | 16 | 12 | 0 | 0 | #341 |
| a guest too, where a life is surely lost otherwise | #157 | 8 | 0 | 4 | 0 | 8 | 0 | #157 |
| one there by its own wrong bears the doubt whether it is left worse | #248 | 12 | 0 | 0 | 0 | 0 | 0 | #157, #167, #246 |
| whoever acts may count that it may die, and not surely | #248 | 124 | 0 | 16 | 64 | 0 | 0 | #157, #164, #167, #246, #341 |
| a danger may be killed that has done no wrong | #163 | 3 | 0 | 3 | 0 | 3 | 0 | #163, #188 |
| whoever does wrong may be killed, whatever is at stake | #164 | 105 | 0 | 0 | 66 | 0 | 0 | #157, #164, #167, #246, #341 |
| nobody is held on a doubt | #169 | 0 | 30 | 0 | 0 | 0 | 12 | #169, #187, #188 |
| a debtor's gift is collected at once, whoever lives in it | #352 | 12 | 0 | 12 | 0 | 8 | 0 | #145, #341, #345 |
| found food that would rot may be eaten | #563 | 4 | 0 | 0 | 0 | 2 | 0 | #223, #237 |
| what its owner isn't using is open to whoever gives way | #563 | 38 | 0 | 0 | 0 | 22 | 0 | #563 |
| the same, asked of what its owner may need | #563 | 2 | 0 | 0 | 0 | 0 | 0 | #563 |
| a claim leaves the debtor nothing | #326 | 16 | 0 | 4 | 4 | 8 | 0 | #326, #341 |
| a doer keeps the only place it lives in, also from one whose place it destroyed | #339 | 0 | 6 | 0 | 0 | 0 | 6 | #337, #345 |
| a debtor keeps its last even from whom its wrong brought to want | #337 | 0 | 24 | 0 | 0 | 0 | 24 | #337, #345 |
| whoever is in want may take what isn't its holder's last | #237 | 36 | 0 | 0 | 0 | 36 | 0 | #194, #223, #237, #345 |
| title ends when the use does, but where somebody lives | #195 | 14 | 0 | 0 | 0 | 7 | 0 | #194, #223, #345 |
| whoever got it in good faith keeps it | #74 | 0 | 48 | 0 | 0 | 0 | 28 | #20, #74 |

**What it shows.**
- *Two stand alone:* putting out one without leave (#341), and putting out a guest (#157). Either answer fits with all the rest, so these are choices more than results.
- *Counting what one only may lose* (#248) and *killing over goods* (#164) pull five results along each, and permit most deaths of those in the wrong.
- *Want as a title* (#237) ends nobody and serves somebody in each of its 36 cases. What it costs is in the last column: that a use rightly begun is safe (#194), that nobody takes what isn't surely its own (#223), and what a debtor's gift is (#345 (2)).
- *A debtor's last kept from everybody* (#337) loses somebody in every case it changes. There one of two goes without whatever is done.

**To add a rival,** add a line to `rivals` in `rust/justify/src/second/variants.rs`, run `AE_SHOW=1 ae justify second`, and put its row here. The check fails when this page and the program differ.
To try a branch of the project with a rival in place of our rule, change `one_rule` or `may_have` to it: the check then names the rules that object.

## Three conventions on deals (#375)

These have a check of their own, as the two tables take what a deal did as given. 96 cases.

| The rival | instead of | changes | what it contradicts |
|---|---|---|---|
| C9: whatever is handed over passes, wanted or not, waste and dangers too | #375 | 8 | #155, #188, #369: one would answer for a thing by another's act (8). *Settled* |
| C9: nothing passes unless it is taken | ours, for what is of use | 16 | nothing. *A convention* |
| C3: the voice one speaks with may be given away | #292, #356 | 16 | #292 (16). *Settled* |
| C3: nor may the last that one lives by | #345 | 16 | nothing. *A convention* |
| C2: a promise passes a thing on its day | #18, #356 | 20 | #129 in 10 and #253 in 10, unless claims go along and the first promise goes first. *A convention, with those two* |

**Not here:** choices about facts that the two tables don't have: who began (#346), berths (#347), what doing nothing is (#349), whose ward somebody is (#351), a gift that comes back (#353). Each has its rivals side by side in its own check.
