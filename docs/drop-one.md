# What You Lose with Each Sentence

The small model stands on eleven sentences ([core.md](core.md)). *Refuse one, and what is lost?* Each was taken out by itself, and the ten that are left were asked of all 7326 cases on robots and goods (#526). `ae justify second` checks the numbers.

**How to read it.** *Open:* nothing that is left says yes or no. *Otherwise:* what is left says the opposite of what the model says now. The last column is the plainest case that is lost, told in words.

| | things: open | things: otherwise | force: open | force: otherwise | The plainest case that is lost |
|---|---|---|---|---|---|
| 1 | 0 | 46 | 239 | 0 | A debtor's own last loaf is taken for its debt: now that is permitted. And nothing says any more that a machine that is about to kill may be stopped. |
| 2 | 50 | 0 | 25 | 0 | You walk through a place of mine that I'm not using, and hinder nobody. May you? |
| 3 | 214 | 0 | 192 | 0 | Somebody takes my loaf. May it? |
| 4 | 0 | 0 | 0 | 0 | No single case. It speaks of a whole rule. |
| 5 | 72 | 0 | 81 | 0 | Somebody attacks a life. May it be held? And may I take from a thief what it owes me? |
| 6 | 64 | 0 | 0 | 0 | One that owes me gives its loaf to a friend. Has my claim gone? |
| 7 | 32 | 0 | 86 | 0 | Somebody may be a danger, and may as well not be. May it be held? |
| 8 | 0 | 0 | 209 | 0 | To hold an attacker leaves a bystander worse off. May I? |
| 9 | 0 | 0 | 0 | 0 | No single case. It says when a rule is at fault. |
| 10 | 0 | 0 | 477 | 0 | The attack is over. May the attacker still be held? |
| 11 | 0 | 0 | 8 | 0 | It struck, and may have stopped or not. May it be held till that is clear? |

## What you can put in its place

| Refuse | and then you may say | What it costs you |
|---|---|---|
| **1** being heard | that a rule is right though it silences some | you can guess that it is right, and never find out (#485) |
| **2** only what tells against it | that need, or merit, tells *for* an act | whoever takes has a reason, and so has whoever takes from it (#488, #492) |
| **3** let me finish | that whoever lacks may take what is surely to spare | very little, where it surely is to spare. *It is the strongest reply that we know.* It has to know how much one may ever need (#395). How small the quarrel is: #528 |
| **4** arguing finds, it doesn't make | that a thing is mine only while I argue | who is silent, or asleep, has nothing (#487) |
| **5** no right from a wrong | that whoever holds a thing has it | wrongdoers owe nothing |
| **6** letting go | that whoever walks off has let go, or that nobody ever can | a lost hat is anybody's; or what was left behind is shut for ever |
| **7** what others can tell | that permission may turn on a secret | nobody can follow the rule |
| **8** acts, not circumstances | that whoever can help must | whoever once started a pump may never stop it (`never_stop`, #349) |
| **9** no blame for what can't be done | that a rule must leave out nobody | where there is one berth for two, no rule at all is without fault |
| **10** the least that is enough | that a wrongdoer may be harmed for what is over | you need an exception from *1* for wrongdoers |
| **11** whoever made the doubt bears it | that the victim bears it | you have to refuse *5* or *8* as well (#482) |

## What the numbers don't say

- **More cases aren't more weight.** The tables ask some things in many ways.
- **Three of the eleven follow in part from the others:** 4 from 2, 5 from 2, 3, 4 and 6 for who may use a thing, and 11 from 5 and 8 ([core.md](core.md), section 2). Here each is asked as it is worded, by itself. So *open* means that no other sentence says it in words. It doesn't always mean that it couldn't be had.
- **That none can be left out doesn't show that any is true.** For goods Lean has a rule for each that keeps the others and breaks that one ([`Small.lean`](../lean/Small.lean), section on what each premise is there for).
- *One thing more is supposed and isn't among the eleven:* that nothing tells against an act but a loss to somebody who can object. Without it a thing that nobody has may be shut to all.
