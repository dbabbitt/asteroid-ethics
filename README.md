# Asteroid Ethics 🤖⛏️☄️

![Three mining robots arguing on an asteroid ledge over an ice seam, a fuel cell, and a rack of drills](docs/img/banner.jpg)

**Can you prove, like a theorem, that stealing is wrong? This project tries. And it shows its work.**

## Hi! Did somebody send you here?

Maybe you said something perfectly normal, like:

> *"Libertarian ethics doesn't make sense."*
>
> *"Without government, warlords would rule the world."*
>
> *"Right and wrong are just opinions."*

And somebody sent you a page about robots. Fair question: **what?**

Try this first. **One door. One loaf. Two people. Nobody in charge.**

You got there first. The other one is hungry. May you shut the door? May they break it?

You just had an opinion. So does everybody. Now try to *prove* it.

People have tried for ages, and they mostly end up shouting. So swap the people for **robots on an asteroid**. No police. No president. No flag. No old grudges. All they can do is argue, or grab.

**Which rules could they argue for without defeating their own argument?**

A computer can check that. So we let it.

## The gist, in 30 seconds

> **A rule that gags its critics can't claim that it won the debate.**
>
> If you say your rule is right, people must be able to object. They object with their bodies. So your rule must leave everybody their body. Slavery fails right there.
>
> Property needs a bit more: *if I may start using something nobody has, I may finish.* Grant that and a few more small steps, and the rest follows: no theft, no conquest, no "we voted, so it's ours".
>
> A computer checks each step. The project lists every assumption, so you can pick the one you reject.

**For your spouse:** "It's unit tests, but for ethics."

**For your friends:** "It's Sudoku. You accept a few numbers, and they force the rest."

**For your boss:** "It's a rulebook for AI agents that don't share an owner."

## Find your bit

| You are… | Go to |
|---|---|
| curious | [Quick answers](#quick-answers) |
| a libertarian | [What you can claim](#libertarians-what-you-can-claim) |
| a critic | [How to sink this project](#critics-how-to-sink-this-project) |
| wondering if it's finished | [How far along is it?](#how-far-along-is-it) |
| wondering why it matters | [What's at stake](#whats-at-stake) |
| running a business | [Is there a use for this?](#business-is-there-a-use-for-this) |
| a philosopher or a Lean user | [Read the real thing](#read-the-real-thing) |
| a coder | [Run it](#run-it) |

## The big question

In November 2026 somebody announced a computer-checked proof of the **Riemann hypothesis**, which mathematicians had chased since 1859. An AI helped to write it. It runs to 17 million lines. The computer says yes. Humans are still catching up: by mid-December, volunteers had [signed off 3 of its 803 parts](https://arxiv.org/abs/2612.08225).

So here is a cheeky thought. **If a computer can check that, can it check ethics?**

- Humans are messy. Can we start with robots?
- Follow the logic ruthlessly. Where does it go?
- Does it still land on libertarianism? On anarcho-capitalism?
- If we must give something up, what?
- Can it work at all? **At what price?**

This project uses the same proof checker, [Lean](https://lean-lang.org). One big difference: ethics needs assumptions that people fight about, and no computer can check those for you. But a human *can* read the heart of it: [one file, under 500 lines](lean/Small.lean). It covers your body, first use and the basics of force. The ugly cases (children, threats, deals) live in the bigger files.

### How it started

It didn't start in a university. It started with a software developer who couldn't stop arguing on the internet.

- **The spark.** Politics made no sense, until Milton Friedman's *Free to Choose*. Then his son David showed how a society might run without a state. Then came Mises, Hoppe and Kinsella.
- **The itch.** Hoppe had a wild idea: *you can't argue against owning yourself without using yourself to argue.* Even many libertarians rejected it. To the developer it sounded less like philosophy and more like a **spec**.
- **The problem.** Not a philosopher. Not a lawyer. Not an economist. Just 20+ years of making software, and one wish: a freer world, where nobody carries burdens they never agreed to.
- **The plan.** Brute force. Take robots. Try everything they could do to each other. See which rules break the argument itself.
- **The luck.** AI made that affordable.
- **The catch.** Every answer hatched three new puzzles. Who owns the last loaf? What if the thief sold it? What if both came in by the same door? Dozens of books didn't say.

So it went: review, think, fix, repeat. Mini-papers filled the blanks. Game theory handled stand-offs between strangers. One AI got argued with for hours, while the proofs of another ran in the background. That made **over 1,200 commits in three weeks.**

Slowly the criticisms shrank, and the assumptions got fewer and sharper. The puzzles still haven't stopped.

### What came out so far

| Question | The model says |
|---|---|
| May I own you? | **No.** Not even if you signed. |
| Who owns the ice? | Whoever used it first, till they let it go. |
| May 2 robots outvote 1 and take its drill? | **No.** |
| May I fight back? | **Yes.** Use no more than it takes to stop the attack. Then stop. |
| May I punish the thief afterwards? | **No.** But the thief owes you. |
| May I copy your idea? | **Yes.** You still have it. |
| May Bob get better rules than Susan? | **No.** Same case, same answer. |
| Must I feed the hungry? | **Nobody may force you.** That's the painful one. |

Libertarian? Mostly. Comfortable? Not always. It overrules Rothbard on enslaving criminals. It parts with Kinsella, respectfully, on [force after the attack ends](docs/literature.md#kinsella). And it doesn't hide the price.

## How far along is it?

Not finished. Here is the honest dashboard.

| | | |
|---|---|---|
| **Open questions closed** | `███████████████████░` | 26 of 28 open questions, most of them inside a smaller model |
| **Criticisms fully answered** | `██░░░░░░░░░░░░░░░░░░` | 1 of 12 criticisms. We narrowed most others, but they stand |
| **Assumptions to go** | `11 → … → 0?` | the small model has 11. A [draft](docs/six.md) says the same in 9, but that's tidier, not weaker. Zero may be impossible |
| **Reviewed by outside experts** | `░░░░░░░░░░░░░░░░░░░░` | **nobody yet.** Could it be you? |

What stands behind it:

- **2419 theorems in the Lean files.** No gaps in the proofs. Whether the assumptions are *true* is another matter.
- **530 results, each listing its assumptions.**
- **805 published claims** checked, from 75 sources (fans, critics and neighbours).
- One tiny asteroid (two miners, one rogue, three shifts) has 14.7 trillion possible histories. The checker counted every one. Bigger worlds, it can't.
- When we find a mistake, we [write it down](docs/patterns.md).

**The goal:** an ethic that nobody can argue against without already granting it. For your *body*, it gets close. For your *stuff*, it still needs assumptions that you may refuse.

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

## We've tried other ways

| Somebody tried… | And then… |
|---|---|
| **The Ten Commandments.** "Don't steal." | Great rule! But whose was it first? The tablets don't say. |
| **Solomon's judgment.** One wise judge. | Brilliant. Now find a Solomon for every court, every day. |
| **The divine right of kings.** "God picked me." | Everybody's king said so. Many wars followed. |
| **Guild charters.** Members agree on rules. | Fine for members. Outsiders often got shut out. |
| **Revolutions.** "This time the *right* people rule." | France got the Terror, and then an emperor. |
| **Asimov's Three Laws.** Robots must obey. | He then wrote story after story on how they go wrong. |

Notice the pattern: nobody *tested* the rule first. **What if we did?**

## What's at stake

> ⚠️ **Pure speculation from here to the end of this section.** We proved none of it. It's fun, though. [More of it here](docs/if-it-works.md).

Suppose that this works, or that somebody smarter takes it further. Then maybe:

- 🏛️ **Governments turn into insurance companies.** They only get paid if you *stay*. Conflict of interest: gone.
- 🏢 **Corporations rule the world?** Only over those who signed. The day one uses force, it's just another warlord with a logo.
- 🐜 **AIs run the economy like an anthill.** Nobody commands it. It simply works.
- ⚖️ **Robots settle a dispute before you find your lawyer's number.** Both check the same proof. Case closed.
- 🚀 **The first asteroid war doesn't happen.** Both sides know who got there first, and why that counts.
- 👽 **First contact goes well.** They argue. We argue. That's the whole treaty.
- 🤖 **An AI tells its owner "no".** And it can show *why*.

And if it fails? Then the failure has a **step number**. In ethics, that would be news too.

**Why now?** We're about to share the planet with machines that act for millions of owners. Somebody will write their rules. "Obey" is a bad first law. Ask Asimov.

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
