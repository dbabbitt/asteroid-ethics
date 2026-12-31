# The justification model

kernel.md's engine asks whether a group of robots survives under a kernel of rules. This model asks which
rules can be proposed at all without contradicting what proposing them presupposes. It is `ae justify`
(`rust/justify/src/justify.rs`). Its central theorems, and the failure of every rival standard, are proved in
`lean/Justify.lean`.

**Names.** *Reliance*: a dialogue relies on the goods it argues from (earlier: `standing`). *Forfeiture*:
an aggressor loses its body's protection while it aggresses (earlier: clean hands). *Proportionate
defence*: an aggressor can't object to force up to the degree of its own act, while it acts. It differs
from Kinsella's estoppel, which permits such force after the act too: estoppel passes the test only under
the lasting exemption (R7′), and isn't selected there (§4). *Drones* play the part human infants play in argumentation ethics: a drone
isn't autonomous, so it can't argue, but it will be upgraded to an autonomous robot that can. *Operating*
a drone (controlling its body) is a restraint; destroying it is a strike. A drone never upgraded plays the
part of an agent that never argues. Readings of a drone's protection: *begun*, *future* and *custodial*
(earlier, for infants: actual, prospective, guardian).

**What has been decided since.** These parts report the *first* model: what the self-application test shows by itself, and what it leaves to a reading or to the parties. "A convention" here means that the test allows either. Later premises ask for more, above all that a verdict turn on what others can tell (R25)
and that nobody answer for what it had no part in (R31), and they answer most of it:

| Here | The test leaves open | What holds now |
|---|---|---|
| §1, §3, §6, §7 | when title passes in a sale on credit (C1) | what was handed over goes back if the price doesn't come, unless it was said to pass at once (#367). A later buyer that paid keeps what the owner let be seen as sold (#383) |
| §3, §6, §11 | whether a gift got by a lie lets go (C8) | it doesn't: it was handed over for what the liar showed. "At once" doesn't excuse a lie (#367, #368) |
| §3 | whether a gift has to be accepted (C9) | what costs its holder passes only if it is taken (#375) |
| §3 | whether one may give away what one lives or argues by (C3) | a last loaf, yes (#345 (2)); the voice, no (#292, #375) |
| §3, §6 | whether a holder answers for a harm it didn't stop (C12) | whoever had a part, could tell and could avert it does (#155, #361) |
| §3, §4 | who answers for an order, or for a partner (C5, C13) | everyone that chose the loss owes the whole (#180). A partner that didn't choose it had no part (#370) |
| §4 | what passes when an agent goes beyond its orders | as much as others were shown that it might do (#358) |
| §4 | whether others may collect for a victim after the act (C10) | with its leave (#114) |
| §4, §6 | whether what an act brings counts in its degree (C11) | force is bounded by the kinds of loss that the wrong would cause (#167) |
| §4 | which of several victims goes first | the older claim (#136), but one in danger by the wrong goes first where that costs the older one's owner nothing (#382) |
| §4 | liability, or an exemption that lasts for good | liability, with a ground (#124). The debtor keeps what it lives and speaks by, except towards one in want by that very wrong (#326, #337) |
| §1, §4, §7 | how much force, up to the act's degree | that degree is a ceiling: no more than the least that stops the act (#118, #171) |
| §4 | whether one may strike first at an armed one | only if it was asked, didn't stand down and can't be stopped by less (#146), or if to wait for the answer would clearly cost a life (#150) |
| §6 | whether dropping a thing one worked on lets it go (C7) | it does; not using it doesn't (#340, #384) |
| §3, §6 | whether need gives title | on this account of claims, no. The test allows an account by which a claim yields to need as well (#142), so what excludes it is a premise ([criticisms.md](criticisms.md), 7) |

Many of these were adopted by Claude, and reviewed by the author since ([decisions.md](decisions.md)). [#384](results/301-350.md#384) has all fifteen conventions.

**Contents.** The model is in eleven parts, one file each. References elsewhere to "justification.md §N" are
to part N.

| § | Part |
|---|---|
| §1 | [The claim](justification/1-claim.md) |
| §2 | [The model](justification/2-model.md) |
| §3 | [Results (`ae justify`, 3 rounds; answerability gives the same at 4)](justification/3-results.md) |
| §4 | [The self-application test (`ae justify reflexive`)](justification/4-self-application-test.md) |
| §5 | [Every horizon: the closed form and its proof](justification/5-closed-form.md) |
| §6 | [What isn't derived](justification/6-not-derived.md) |
| §7 | [Assessment](justification/7-assessment.md) |
| §8 | [Gewirth and dialectical necessity](justification/8-gewirth.md) |
| §9 | [The logical form](justification/9-logical-form.md) |
| §10 | [Performative contradiction: the test among rival accounts](justification/10-rival-accounts.md) |
| §11 | [From robots to humans: which results depend on which idealisation](justification/11-transfer.md) |
