# Decisions to look at again

From 27 December 2026 Claude may adopt what it strongly recommends, so that more edge cases are found sooner (the author). Each such choice is listed here, is a commit of its own, and has a test that pins what it says.
None of them has been confirmed by the author yet. What the author decided is marked in the ledger instead (`grep "decision of the author" docs/premises.md`).

To reverse one: `git log --grep "(#346)"` finds its commits. Change the rule and see which tests fail; they show what was built on it. A decision that is reversed stays in this list, with what showed that it was wrong. Before an exception is made, the questions in [exceptions.md](exceptions.md) are asked. What each rival would change, and what goes with it, is in [variants.md](variants.md).

| Result | What was chosen | The rival | What would tell against it |
|---|---|---|---|
| #346 (3) | A helper that can't tell who began may hold both | it stands by, as #185 has it for whoever made no doubt | that a robot may be held against its word though it surely made no doubt |
| #346 (6) | Found food may be eaten if it surely would be gone before its owner could have it | it is left to rot (#195, #113) | an owner that would rather have it rot, and whose word then counts |
| #347 (4) | Among equal claims to too few berths, whoever has the ship chooses | a lot; whoever came first, among equals | a ground on which one of two equals has more than a doubt |
| #348 | The combined model follows what the debtor had to spare and gave away, and never its last | the claim follows any gift (#132) | a debtor that lives well by giving away one last thing after another |
| #349 | An owner may turn off what it supplies to one there without leave, and may not take away what is there | to turn off a machine is to act, and barred (#341 (3)) | a supply that nobody gives and nobody owns; a guest for whom nothing was agreed |
| #351 | Guardian in doubt, or two that disagree: whoever has the drone in hand decides what can be undone, for good it takes both, what it needs waits for nobody | whoever took it in first decides all; a judge | a case in which to have it in hand came by a trick, and not by a wrong |
| #352 (1) | A debtor's gift that somebody lives in, or speaks with, isn't taken from it so that it dies or is silenced; the claim stands and waits | the claim is collected at once (#129) | that debtors come to house the homeless so as to escape their creditors |
| #353 (2) | A gift that comes back to the debtor goes on answering for the debt | it is the debtor's own again, with nothing on it | a debtor that buys back what it sold at its full price |
| #355 | *Reversed by the author the same day:* whoever began something might be held to finish it | nobody is made to serve; leaving is a harm, and is owed for | what showed it wrong: the harm is the leaving, and paying somebody else to finish makes it good. No exception was needed |
| #356 | A machine that deals for its owner binds it, also by a slip that the other couldn't tell | what the owner didn't mean moves nothing | a machine that somebody else has set wrong; one of which nobody is sure whether it can argue |
| #358 (5) | A deal through an agent binds its sender as far as others were shown, whatever the agent had been told in private | it binds only as far as the agent was told (#356 as first written) | a sender that was tricked into showing more than it meant |
| #360 | While somebody lives in a debtor's gift, the debtor owes for the wait first, and the friend for what is missing since it was told | the friend owes all of it from when it was told (#352 as first written) | a friend that asked for the house so as to help the debtor |
| #363 (4) | Whoever put a patient to sleep and stops wakes it, or hands it to somebody that will see to it, unless it agreed to be left | the terms settle all, and what they don't say is the patient's risk | a patient that was awake when it chose the surgeon and was told that it may leave |
| #365 | What wasn't said counts as far as both could tell it, and no further | only words count; what the owner meant counts | a term that both could tell and that one of them plainly didn't want |
| #367 | What was handed over in an exchange goes back if what it was for didn't come, from the receiver and past its creditors, unless it was said to pass at once | it passes by the handing over, and the giver has a claim like others (C1, C8) | a seller that let its buyer look rich, and creditors that lent because of it |
| #368 | "It is yours at once" passes over a price that is late, and not over a lie | it passes over both (#367 as first written) | a buyer that suspected the lie and said it all the same |
| #370 (2) | The cap of #133 is for what grows out of a wrong once it is done, and not for having been unguarded, or not having given in | it holds of any loss that could have been averted | a victim that left its door open on purpose, to be paid |
| #370 (3) | For another's wrong one answers if one saw it coming and helped it on, or took it on | one answers for any wrong that one could have thought of | a loaded weapon left where children play, or in a street that is known for theft |
| #371 (2) | A buyer that can't pay has the thing like a borrower whose time is up; one that could and won't, like a thief | both like a thief; both like one in good faith | a seller that sold its only home, was never paid, and has nowhere to go |
| #371 (3) | A creditor may have what its debtor could have back, from whoever has it, but for the debtor's last | only what is in the debtor's own hands, or was given away (#352 as written) | a borrower that is asked by its lender's creditor, and can't tell whether that one is owed anything |
