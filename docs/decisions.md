# Decisions to look at again

From 27 December 2026 Claude may adopt what it strongly recommends, so that more edge cases are found sooner (the author). Each such choice is listed here, is a commit of its own, and has a test that pins what it says.
None of them has been confirmed by the author yet. What the author decided is marked in the ledger instead (`grep "decision of the author" docs/premises.md`).

To reverse one: `git log --grep "(#346)"` finds its commits. Change the rule and see which tests fail; they show what was built on it. A decision that is reversed stays in this list, with what showed that it was wrong. Before an exception is made, the questions in [exceptions.md](exceptions.md) are asked. What each rival would change, and what goes with it, is in [variants.md](variants.md).

| Result | What was chosen | The rival | What would tell against it |
|---|---|---|---|
| #346 (3) | A helper that can't tell who began may hold both | it stands by, as #185 has it for whoever made no doubt | that a robot may be held against its word though it surely made no doubt |
| #346 (6) | Found food may be eaten if it surely would be gone before its owner could have it | it is left to rot (#195, #113) | an owner that would rather have it rot, and whose word then counts |
| #347 (4) | *A default, and no result:* among equal claims to too few berths, whoever has the ship chooses, and a community may agree on a lot | a lot; whoever came first, among equals | a ground on which one of two equals has more than a doubt |
| #348 | The combined model follows what the debtor had to spare and gave away, and never its last, *except towards one that is in want by the debtor's own wrong (#337)*, which isn't in that model | the claim follows any gift (#132) | a debtor that lives well by giving away one last thing after another |
| #349 | An owner may turn off what it supplies to one there without leave, and may not take away what is there | to turn off a machine is to act, and barred (#341 (3)) | one adrift that lives by the supply doesn't live long, though it may stay (criticism 2); a supply that nobody gives and nobody owns |
| #351 | Guardian in doubt, or two that disagree: whoever has the drone in hand decides what can be undone, for good it takes both, what it needs waits for nobody | whoever took it in first decides all; a judge | a case in which to have it in hand came by a trick, and not by a wrong |
| #352 (1) | A debtor's gift that somebody lives in, or speaks with, isn't taken from it so that it dies or is silenced; the claim stands and waits | the claim is collected at once (#129) | that debtors come to house the homeless so as to escape their creditors |
| #353 (2) | A gift that comes back to the debtor goes on answering for the debt | it is the debtor's own again, with nothing on it | a debtor that buys back what it sold at its full price |
| #355 | *Reversed by the author the same day:* whoever began something might be held to finish it | nobody is made to serve; leaving is a harm, and is owed for | what showed it wrong: whoever stops leaves the patient unable to speak or call somebody, and that is the harm; the cut itself had leave, unless that was for the whole only (#363). What it owes is what it costs somebody else to finish. No exception was needed |
| #356 | A machine that deals for its owner binds it, also by a slip that the other couldn't tell | what the owner didn't mean moves nothing | a machine that somebody else has set wrong; one of which nobody is sure whether it can argue |
| #358 (5) | A deal through an agent binds its sender as far as others were shown, whatever the agent had been told in private | it binds only as far as the agent was told (#356 as first written) | a sender that was tricked into showing more than it meant |
| #360 | While somebody lives in a debtor's gift, the debtor owes for the wait first, and the friend for what is missing since it was told | the friend owes all of it from when it was told (#352 as first written) | a friend that asked for the house so as to help the debtor |
| #363 (4) | Whoever put a patient to sleep and stops wakes it, or hands it to somebody that will see to it, unless it agreed to be left | the terms settle all, and what they don't say is the patient's risk | a patient that was awake when it chose the surgeon and was told that it may leave |
| #365 | What wasn't said counts as far as both could tell it, and no further | only words count; what the owner meant counts | a term that both could tell and that one of them plainly didn't want |
| #367 | What was handed over in an exchange goes back if what it was for didn't come, from the receiver and past its creditors, unless it was said to pass at once | it passes by the handing over, and the giver has a claim like others (C1, C8) | a seller that let its buyer look rich, and creditors that lent because of it |
| #368 | "It is yours at once" passes over a price that is late, and not over a lie | it passes over both (#367 as first written) | a buyer that suspected the lie and said it all the same |
| #370 (2) | The cap of #133 is for what grows out of a wrong once it is done, and not for having been unguarded, or not having given in | it holds of any loss that could have been averted | a victim that left its door open on purpose, to be paid |
| #370 (3) | For another's wrong one answers if one saw it coming and helped it on, or took it on | one answers for any wrong that one could have thought of | a loaded weapon left where children play, or in a street that is known for theft |
| #371 (2) | *A choice, and no result:* a buyer that can't pay has the thing like a borrower whose time is up; one that could and won't, like a thief | both like a thief; both like one in good faith | a seller that sold its only home, was never paid, and has nowhere to go |
| #371 (3) | A creditor may have what its debtor could have back, from whoever has it, but for the debtor's last | only what is in the debtor's own hands, or was given away (#352 as written) | a borrower that is asked by its lender's creditor, and can't tell whether that one is owed anything |
| #372 | Whoever strikes owes unless it is shown that it had to, and may be held unless that is shown, or that it couldn't tell otherwise | whoever asks has to show that it hadn't; one reading for both questions | somebody that defended itself where nobody saw it, and can show nothing |
| #373 | Eight questions are asked before the tables, each from an older result | facts of the tables themselves; or left where they were | two of the eight that answer the same case differently |
| #375 (1) | What costs its holder passes only if it is taken | handing over is enough for everything (#356 as written) | something that was of use when it came, and turned out to be a burden |
| #377 (1) | A partner that kills its partner keeps its own share, and gets none of the other's | it has the whole, as any partner that is left; it loses its own as well | a thing that only one can use, and the killer uses it |
| #377 (2) | Whoever killed in defence may take up what its attacker left | whoever ended somebody is barred, lawfully or not | one that was in no danger, and could make it look so |
| #377 (3) | A claim that only this thing can show counts once its maker has begun to look at it | an open claim is enough (#111 as written) | the last trace of a killing, on its way to be used up by somebody that was told of it |
| #378 | The goods of whoever answers for a neglect may be used at once, against its will, to turn the harm away, as far as it owes | it pays afterwards, and its goods are left alone till then | a doctor that leaves with the only instruments, to somebody that needs them as much |
| #379 | What is needed to turn a neglect away is out of reach once it is sold at its price to one that couldn't tell | the one in danger comes first, and the buyer gets its price back; or every sale puts it out of reach | the only instruments, bought a moment ago at the door by somebody that has no use for them yet |
| #381 | A price paid while a thief has the thing makes it the buyer's | whoever holds it then has it, as the first test allows; it stays the seller's until the buyer has it in hand | the thief sold it on to somebody that could tell nothing, before the price came |
| #382 | The older claim gives way to one in danger only where that costs its owner nothing | the older claim always goes first; or whoever is in danger always does | the last bandage, taken for an old debt that a week later would have been paid all the same |
| #383 | A later buyer that paid keeps what its owner let be seen as sold, with nothing open; otherwise it goes back | the owner always has it back; or the later buyer always keeps it; or a convention, as #357 and #367 had it | an owner that was lied to about the very thing the buyer would have seen, had it asked |
| #384 | Ten of the fifteen conventions count as answered, and the other five have an answer where nothing was said | they stay fifteen open choices, as the first test leaves them | two strangers that each could tell how the other reads a promise, and differ |
| #387 | A change to another's thing is idle if uses of that kind were seen to go on across it, unless the owner let it be seen that its own needs more | only what this very thing was seen to bear; or the owner's word | a delicate use that looks like any other, begun a moment ago, with no time to put up a notice |
| #392 | "Let me finish" holds against what others do, and not only against what happens | a use ends when somebody puts its user out, though that is a wrong (present possession) | a wrong so old that nobody alive had a use of the thing before it |

## The rows by the rule they are cases of

After a review of 28 December 2026. To reverse a row alone is possible where it stands alone (#354); a row that is a case of one of these goes with it.

| Rule | Rows | Checked |
|---|---|---|
| On a doubt that nobody made by a wrong, only what can be made good, and to no robot. What is for good waits until it is shown | #346 (3), #351, #372 | over the table of conduct (#385) |
| A place and a voice aren't taken from whoever has nothing else, unless whoever they are for can't be heard without them; bread only where it is its holder's own. To stop giving isn't to take | #349, #352 (1), #371 (2) | over the table of things (#385) |
| What both could tell is the term. What was only meant isn't | #356, #358 (5), #365, #367, #368, #381, #383, #387 | in the table of deals (#368), and #383 |
| A claim follows what could have been reached, and waits while somebody lives by it | #348, #353 (2), #371 (3), #379, #382 | over the table of things (#385) |
| Nobody is made to act. A wrong is stopped, or made good from its doer's goods | #355, #363 (4), #378 | over the table of conduct (#385) |
