# The part that an AI had in this

Most of this project was written with an AI model, Claude, by Anthropic. This page says what it did, what the author did, and what a reader should make of it.

## Who did what

| | The author | The AI |
|---|---|---|
| The question, and the aim that the model be a priori | all of it | – |
| The premises | proposed or decided the main ones; no change to them without the author | proposed readings, looked for ways to need fewer |
| The cases | many of the hardest: the castaway, the thief that sells on, three that burn one after the other (#500) | most of the rest, and all the counting |
| The smaller choices | confirmed or reversed some; let the others stand for now, *which is no confirmation* | adopted them. Each is in [decisions.md](decisions.md), with a rival and what would tell against it |
| Proofs and code | – | nearly all |
| The text | the principles, and changes to the papers | nearly all of the ledger and these pages |

## What you don't have to take on trust

- **That the proofs follow.** Lean checks them, and only its three standard axioms are used.
- **That the counts are right.** `./reproduce.sh --all` runs everything again.
- **That a test tests something.** For each new check the code is broken on purpose in many places, and the check has to notice.

## What none of that covers

- **That the premises are right.** No proof shows that.
- **That a statement in Lean says what the text says.** It went wrong here: for a while two results rested on premises that nothing could meet, so that they held for want of any rule (#490). Lean had no complaint.
- **That the choices are independent of one another.** One AI made most of them, and wrote most of the tests that they pass. If they agree, it shows that it was consistent, and not that it was right (#499).
- **That it wasn't too agreeable.** An AI may find grounds for what it was asked to find. The author asked for pushing back, for counter-models before a criticism is granted, and for whatever fails to be kept. *Results that were withdrawn or reversed stay on record* ([withdrawn.md](results/withdrawn.md)). Whether that was enough somebody else has to say.

*Nobody outside has reviewed the project yet.* What to look at first is in the [review guide](review-guide.md).
