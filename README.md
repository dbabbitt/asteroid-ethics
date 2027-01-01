# Asteroid Ethics 🤖⛏️☄️

![Three mining robots arguing on an asteroid ledge over an ice seam, a fuel cell, and a rack of drills](docs/img/banner.jpg)

## "Give me one reason"

Somewhere past Mars, a mining robot called **Kit** finds ice. Ice means water, air and fuel. Kit starts to drill.

Then **Rook** lands. Rook has a bigger drill and an almost empty tank. It comes from another company, in another country, with other laws. Earth is twenty minutes away by radio. Nobody is coming.

"I'm taking the ice," says Rook.

"You can't. I was here first."

"Who says that first counts?"

"The law."

"Yours, not mine."

"Most robots would agree with me."

"Three of my friends land tonight. Then most of us agree with *me*."

"It's just **wrong!**"

"That's an opinion," says Rook. "I have a drill. **Give me one reason that isn't just an opinion.**"

Kit has nothing.

**And neither do we.** Plato wrote a scene like this some 2,400 years ago: a man bursts in and says that justice is whatever suits the stronger. In 1739 David Hume saw why he's so hard to beat. You can pile up facts all day, and they never add up to *"you shouldn't"*. Since then, every attempt to prove right from wrong has stood on something that the other side could shrug at. None has convinced everybody.

So we vote, or we shout, or the bigger drill wins.

### Then Kit notices something

Rook is *still talking.*

It could have taken the ice by now. Instead it asked for a reason. And you can't ask somebody for a reason while you hold that they may be silenced for giving the wrong one.

"You asked me," says Kit. "So you need me here, in one piece, free to say no. **A rule that lets you shut me up can't win an argument with me. It can only end it.**"

Rook lowers the drill.

That may have saved Kit. *It hasn't saved the ice.* For that, Kit needs one more step: **"if I may start, I may finish."** Rook can still refuse that step. But what does refusing cost? What else falls with it? And is there a better answer that neither of them has thought of?

**That's where this project comes in. We're trying to finish Kit's argument.**

## Why should you care about Kit?

Because you've been Kit. Somebody had the votes, the money or the muscle, and all you had was *"but that's wrong"*.

And because Rook is being built right now. Soon your AI will deal with a stranger's AI: another owner, another country, no judge in between. Somebody has to decide what it does **when nobody can make it behave.**

A law needs police. A vote needs a winner. But a reason that the other side can *check for itself* needs neither. It works between enemies. It works between strangers. It might even work past Mars.

That's why we want a **proof**, and not one more opinion. Nobody has to trust us, like us or vote for us. You follow the steps. If you don't like where they lead, you have to point at the one you refuse.

- **If it holds,** two strangers with nothing in common still have somewhere to start.
- **If it breaks,** we'll know at which step. After all this time, that would be news too.

*No proof stops a drill.* It only takes away the excuse.

## So we built the asteroid

Inside a computer. No police, no president, no flag, no old grudges. The robots can argue, or they can grab.

Then we ask the same thing, over and over: **which rules can they argue for without defeating their own argument?**

- **We try everything.** On one tiny asteroid, with two miners, one rogue and three shifts, there are 14.7 trillion possible histories. The computer counted every one.
- **We prove what we can.** A proof checker called [Lean](https://lean-lang.org) goes through each step. It doesn't care who wrote it, or who's famous.
- **We list every assumption.** A computer can't tell you whether those are true. That part is up to you.
- **We attack our own answers.** A thief sells the ice. Two robots come in by one door. Each puzzle tends to hatch three more.

The idea isn't ours. The philosopher Hans-Hermann Hoppe put it in words in the 1980s: you can't argue against owning yourself without using yourself to argue. Many philosophers said no, and so did many fellow libertarians. They've fought over it in words ever since. **We're the ones who handed it to a machine.**

### What the robots found so far

| Kit asks | The model says |
|---|---|
| May Rook own me? | **No.** Not even if I signed. |
| Whose ice is it? | Whoever used it first, till they let it go. |
| Three friends outvote me. Is my drill theirs? | **No.** |
| May I fight back? | **Yes.** Use no more than it takes to stop the attack. Then stop. |
| May I punish Rook afterwards? | **No.** But Rook owes you. |
| May Rook copy my drill? | **Yes.** You still have yours. |
| Do I get better rules, being Kit? | **No.** Same case, same answer. |
| Rook's tank is empty. Must I share? | **Nobody may force you.** That's the painful one. |

If that sounds libertarian: mostly, yes. Nobody gets to be comfortable, though. It overrules Rothbard on enslaving criminals. It parts with Kinsella, respectfully, on [force after the attack ends](docs/literature.md#kinsella). And that last row hurts, so we don't hide it.

## Your turn: be Rook

Find the answer that beats Kit. Three ways in:

- **"I don't grant you that step."** Which one? [Here's what each costs you](docs/drop-one.md).
- **"Your answers are awful."** Some are. [We keep a list](docs/criticisms.md).
- **"Two of your steps clash."** That would sink the whole thing. [Show us](https://github.com/e2/asteroid-ethics/issues), and your name goes on the wreck.

Or try it on your friends tonight. **One door. One loaf. Two people. Nobody in charge.** You got there first, and the other one is hungry. May you shut the door? May they break it? Everybody at the table will have an answer. Now ask for one reason that isn't just an opinion.

## Where to next?

| You are… | Go to |
|---|---|
| curious | [Quick answers](#quick-answers) |
| building with AI | [Is there a use for this?](#business-is-there-a-use-for-this) |
| here for the sci-fi | [What if it works?](#what-if-it-works) |
| a libertarian | [What you can claim](#libertarians-what-you-can-claim) |
| a critic | [How to sink this project](#critics-how-to-sink-this-project) |
| wondering if it's finished | [How far along is it?](#how-far-along-is-it) |
| wondering who would do this | [Meanwhile, on Earth](#meanwhile-on-earth) |
| a philosopher or a Lean user | [Read the real thing](#read-the-real-thing) |
| a coder | [Run it](#run-it) |

## Quick answers

*Click one.*

<details><summary><b>Does this prove libertarianism is correct?</b></summary><br>

Not yet, and not "full stop". It proves *if–then*: **if** you grant these few things, **then** you get most of it. The "ifs" are short and public. Pick one and refuse it, and we'll tell you what it costs.
</details>

<details><summary><b>Does this refute the need for a government?</b></summary><br>

It doesn't say you don't need one. It says nobody may *force* you to pay for one you never agreed to.

Think of a gym. Great idea. Join. But the gym can't bill the whole town.
</details>

<details><summary><b>Wouldn't warlords take over?</b></summary><br>

The model says what is *right*, not what will *happen*. A warlord is wrong in it, and you may fight back, and others may help you. Whether that keeps the peace is a question for economics and history.

But notice: "somebody might grab power, so let's give somebody power" needs an argument too.
</details>

<details><summary><b>What about democracy?</b></summary><br>

Sure, if everybody involved agreed to it first. Ten friends may vote on pizza. They can't vote on *your* wallet if you never joined.
</details>

<details><summary><b>What about taxes?</b></summary><br>

If you freely agreed, it's a fee. If you didn't, then in the model collecting it doesn't make the money theirs, whoever votes for it and whatever you get back. That doesn't settle any real tax law. Real history is messier than an asteroid.
</details>

<details><summary><b>Can Bob be treated differently than Susan?</b></summary><br>

Not for being Bob. If Bob stole and Susan didn't, then yes: Bob owes. Swap their names, and the answer must swap too.
</details>

<details><summary><b>What about the poor?</b></summary><br>

The hardest part. In this model somebody may starve beside a full store, and the owner wronged nobody. You may call the owner a jerk. You may help. You can't force the owner to.

It's uncomfortable, and we won't hide it. The project looked hard for a way out. [Every way out it found has a price too](docs/criticisms.md).
</details>

<details><summary><b>What about children?</b></summary><br>

Nobody owns them. A guardian decides for a child until it can argue for itself, and may not harm it lastingly for nothing.
</details>

<details><summary><b>And animals?</b></summary><br>

If a creature surely never will argue, this argument doesn't protect it. That is where the argument *stops*. It isn't a licence to be cruel. In doubt, the doubt protects.
</details>

<details><summary><b>Why robots?</b></summary><br>

Physics starts with a ball that has no friction. We start with a robot that has no politics. Nobody has a team to root for, so you can look at the rule itself.
</details>

<details><summary><b>Does it work for humans? Aliens?</b></summary><br>

Roughly. The core asks one thing: *can you argue?* Skin, steel or tentacles don't matter. But humans are messier: they forget, bluff and grow up slowly. So treat it as a sketch for humans, not as a law.
</details>

<details><summary><b>Isn't arguing just talk? What if I simply shoot?</b></summary><br>

Then you didn't show that you're right. You showed that you have a gun. No proof stops a bullet. It only takes away the excuse.
</details>

<details><summary><b>Did an AI write this?</b></summary><br>

Mostly, yes. A human steers, asks the hard questions and pushes back. That human has reviewed the AI's choices too. Nobody outside has.

So don't trust the AI. [Rerun the checks](#run-it). [This page](docs/ai-part.md) says who did what.
</details>

<details><summary><b>So is it anarcho-capitalism?</b></summary><br>

It starts from an argument by Hans-Hermann Hoppe, an anarcho-capitalist, and lands close to it. But it wasn't allowed to cheat: no punishment, no slavery for criminals, no patents, and a promise alone moves nothing. Some ancaps will be upset. Good. Tell us why.
</details>

## Haven't people tried this before?

| Somebody tried… | And then… |
|---|---|
| **The Ten Commandments.** "Don't steal." | Great rule! But whose was it first? The tablets don't say. |
| **Solomon's judgment.** One wise judge. | Brilliant. Now find a Solomon for every court, every day. |
| **The divine right of kings.** "God picked me." | Everybody's king said so. Many wars followed. |
| **Guild charters.** Members agree on rules. | Fine for members. Outsiders often got shut out. |
| **Revolutions.** "This time the *right* people rule." | France got the Terror, and then an emperor. |
| **Asimov's Three Laws.** Robots must obey. | He then wrote story after story on how they go wrong. |

Each of them asked you to trust somebody. **What if you could check instead?**

## What if it works?

> ⚠️ **Pure speculation from here to the end of this section.** We proved none of it. It's fun, though. [More of it here](docs/if-it-works.md).

Suppose that this works, or that somebody smarter takes it further. Then maybe:

- 🏛️ **Governments turn into insurance companies.** They only get paid if you *stay*. Conflict of interest: gone.
- 🏢 **Corporations rule the world?** Only over those who signed. The day one uses force, it's just another warlord with a logo.
- 🐜 **AIs run the economy like an anthill.** Nobody commands it. It simply works.
- ⚖️ **Robots settle a dispute before you find your lawyer's number.** Both check the same proof. Case closed.
- 🚀 **The first asteroid war doesn't happen.** Both sides know who got there first, and why that counts.
- 👽 **First contact goes well.** They argue. We argue. That's the whole treaty.
- 🤖 **An AI tells its owner "no".** And it can show *why*.

Somebody will write the rules for all those machines. "Obey" is a bad first law. Ask Asimov.

## How far along is it?

Rook isn't beaten yet. Here is the honest dashboard.

| | | |
|---|---|---|
| **Open questions closed** | `███████████████████░` | 26 of 28 open questions, most of them inside a smaller model |
| **Criticisms fully answered** | `██░░░░░░░░░░░░░░░░░░` | 1 of 12 criticisms. We narrowed most others, but they stand |
| **Assumptions to go** | `11 → … → 0?` | the small model has 11. A [draft](docs/six.md) says the same in 9, but that's tidier, not weaker. Zero may be impossible |
| **Reviewed by outside experts** | `░░░░░░░░░░░░░░░░░░░░` | **nobody yet.** Could it be you? |

What stands behind it:

- **2423 theorems in the Lean files.** No gaps in the proofs. Whether the assumptions are *true* is another matter.
- **550 results, each listing its assumptions.**
- **861 published claims** checked, from 82 sources (fans, critics and neighbours).
- Small worlds only. The checker counts every history of a tiny asteroid. Bigger ones, it can't.
- When we find a mistake, we [write it down](docs/patterns.md).

**The goal:** an ethic that nobody can argue against without already granting it. For your *body*, it gets close. For your *stuff*, it still needs assumptions that you may refuse. Kit is nearly safe, and the ice is still up for debate.

## Meanwhile, on Earth

None of this started in a university. It started with a software developer who couldn't stop arguing on the internet.

- **The spark.** Politics made no sense, until Milton Friedman's *Free to Choose*. Then his son David showed how a society might run without a state. Then came Mises, Hoppe and Kinsella.
- **The itch.** To a philosopher, Hoppe's idea was a claim to fight over. To the developer it looked like a **spec**. And a spec you can test.
- **The problem.** Not a philosopher. Not a lawyer. Not an economist. Just 20+ years of making software, and one wish: a freer world, where nobody carries burdens they never agreed to.
- **The luck.** AI made brute force affordable.
- **The catch.** Who owns the last loaf? What if the thief sold it? Dozens of books didn't say.

So it went: review, think, fix, repeat. One AI got argued with for hours, while the proofs of another ran in the background. That made **over 1,200 commits in three weeks.** The assumptions got fewer and sharper. The puzzles still haven't stopped.

It's a good time to try. In November 2026 somebody announced a computer-checked proof of the **Riemann hypothesis**, which mathematicians had chased since 1859. An AI helped to write it. It runs to 17 million lines, and humans are still catching up: by mid-December, volunteers had [signed off 3 of its 803 parts](https://arxiv.org/abs/2612.08225). If a machine can check that, why not Kit's argument? *One big difference:* ethics needs assumptions that people fight about. So we keep the heart of it short enough for a human to read: [one file, under 500 lines](lean/Small.lean).

## Libertarians: what you can claim

| ✅ Say this | ❌ Not this (yet) |
|---|---|
| "A computer checked that these conclusions follow from these assumptions." | "A computer proved libertarianism." |
| "If you claim your rule is right for everybody, you already granted me my body." | "You contradict yourself, so I win." |
| "In this model, no vote makes your stuff theirs." | "This proves that tax law is void." |
| "Which assumption do you reject?" | "You can't reject any of them." |

That last question is the exciting part. **It ends the shouting and starts the search.**

## Critics: how to sink this project

You're busy, so we did your homework. Hit it here:

1. **Refuse "let me finish".** Say that need beats ownership of things people can spare. You won't contradict yourself. You'll only have to live with the price. ([The price list](docs/drop-one.md), for all eleven.)
2. **Say that a proof can't check its own assumptions.** Correct. It can't.
3. **Point out that nobody outside reviewed it.** Correct. And one author chose the assumptions.
4. **Say that some answers are awful.** We [keep a list](docs/criticisms.md).
5. **Best of all: find two assumptions that clash.** That would really sink it. We'd put your name on the wreck, gratefully.

All twelve of our best shots against ourselves: [`docs/criticisms.md`](docs/criticisms.md). Got a thirteenth? [Open an issue](https://github.com/e2/asteroid-ethics/issues).

## Business: is there a use for this?

You don't need to buy the philosophy. Take the method:

- **Turn a policy into code.** Then let a computer hunt for cases where it clashes with itself.
- **Set default rules for AI agents** that meet without sharing an owner, a contract or a court. [Here's a draft](docs/without-agreement.md). Nobody has tried it on real agents yet.

**The pitch:** *"We test rules the way you test software, before they hurt somebody."*

It's research, not a product. [The roadmap](docs/roadmap.md) says what could come next.

## Run it

```sh
git clone https://github.com/e2/asteroid-ethics
cd asteroid-ethics/rust && cargo build --release
./target/release/ae sim --showcase   # watch robots mine, quarrel and settle it
./target/release/ae justify          # check the core claim
cd ../lean && lean Small.lean        # check the small proof (about a second)
cd .. && ./reproduce.sh              # check everything (much longer)
```

You need [Rust](https://rustup.rs), and [Lean 4](https://lean-lang.org) for the proofs.

![Two miners reading one rule differently: own readings feud, common ground doesn't](docs/img/mixed-conventions.gif)

*Two miners read one rule differently. Each follows its own reading, and they feud to the end. Then both keep to what they share, and nobody fights.*

**No coding?** Open this repository in an AI assistant that reads files, and ask it: *"I think [your objection]. Which assumption does that attack, and what does it cost me?"* AIs misread things, so make it show you the file.

## Read the real thing

| You have… | Read |
|---|---|
| 5 minutes | [the longer tour](docs/tour.md), in plain words |
| 20 minutes | [the small model](docs/core.md): what it assumes, what follows, what it costs |
| an hour | [the short paper](docs/paper-short.md) |
| a weekend | [the full paper](docs/paper.md) |
| Lean | [the small proof](lean/Small.lean), then [all proofs](lean/Justify.lean) |
| a red pen | [the review guide](docs/review-guide.md) |
| a question about one document | [the map of everything](docs/tour.md#map) |

## Help

- **Refuse one assumption, and say why.** That beats a hundred stars. (We like stars too.)
- **Know a philosopher or a Lean expert?** Send them [the review guide](docs/review-guide.md).
- **Ask the "stupid" question.** It often isn't one. [How to contribute](CONTRIBUTING.md).

One house rule: **every claim comes with a proof or an example.** Except in the speculation section. There we just had fun.

---

Code: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), as you like. Text: [CC BY 4.0](LICENSE-DOCS). *AE* means Argumentation Ethics, and the tool is `ae`.
