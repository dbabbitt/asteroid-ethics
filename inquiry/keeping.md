# Keeping to a norm, whatever it is

*The author's question* (1 January 2027): does the search for an ethic already imply norms, before anybody knows which ethic is right? If so, one could ask what it takes to *keep* to such a norm, as [argumentation ethics](../docs/faculties.md) asks what it takes to argue, and see what follows from not interfering with that.

**The answer in short.**

- **Yes, on one premise.** Any norm that asks anything of you has to forbid others to break your mind, to settle for you what you do, or to move your body. It makes no difference what the norm asks.
- **Nobody has to suppose that there is such a norm.** That there *may* be one is enough to say: *nobody can show a right to do these things to you.* If there are no norms, there is no such right either.
- **The faculties are partly those of arguing.** To understand, to settle, and to hold what one is told against its ground belong to both. Keeping takes one's hands besides, and arguing takes a way to speak and to listen.
- **It is a second road to one's own body.** It gives nothing on things. *And whoever starts from things comes to the body too:* one thing granted to anybody against strangers is enough.

*This is a proposal and hasn't been reviewed.* Code: `src/keeping.rs`. Proofs: the last part of `Inquiry.lean`.

## Does it have to be supposed that there are norms?

*Not by everybody.* It depends on what one does.

| Who | What it has granted |
|---|---|
| asks something of somebody as a matter of right ("stop that", "you owe me") | that there is a norm |
| looks for the right norm, or tries to show that there is none | that there *may* be one |
| says that there are none, and asks nothing of anybody | nothing |

So "there must be universal norms" is more than the search gives. But look at what whoever hinders another could say for itself.

- *"There is a norm, and it lets me."* Then that norm asks nothing of the other (see the premise below). So it can't ask it to put up with this.
- *"There are no norms."* Then nothing gives it a right, and whoever stops it does no wrong.

**In neither case has it a right that the other would have to respect** (`never_a_right`). Nobody has to know which case is the true one.

*What a nihilist isn't shown.* If there really are no norms, to hinder somebody is no wrong. So this doesn't say that a nihilist who uses force contradicts itself. It says that it can't claim to be *allowed* to, can't complain when it is stopped, and can't know that it does no wrong unless it has shown that there are none. Until somebody has shown that, the rest of this page stands for whoever wants to do no wrong.

## The premise

> **A norm that asks something of somebody lets nobody take away what it takes to keep to it.**

It is close to R38 of the main model (a norm binds only whom it leaves able to *find* and *check* it), and to what Gewirth is reported to hold: if I ought to do a thing, others ought not to prevent it ([literature, FB2](../docs/literature.md)).

**It doesn't follow from "ought implies can".** There is a rival: *you are bound while you are able, and excused when somebody has made you unable.* Then nobody is ever bound to what it can't do, and nobody is protected (`excused`).

**How good is the rival?** As it stands it is poor. Whoever owes something gets rid of it by having itself tied up. And whoever is owed something loses it by what a third one does. So it has to be mended twice:

| What was asked of somebody that was made unable | rid of it by its own doing | another loses what it was owed | it has nothing against who did it |
|---|---|---|---|
| it is excused, whoever did it | 2 | 2 | 2 |
| excused, unless it did it or asked for it | 0 | 1 | 2 |
| the same, and who did it owes in its place | 0 | 0 | 2 |
| **nobody may do it** (the premise) | 0 | 0 | 0 |

*(8 cases: made unable by itself, by a friend that it asked, by somebody unasked, or by a storm; and it owed an act, or had only to hold back.)*

**Mended, the rival stands.** It says: *you may tie up whoever you like, if you then do for others what it owed them.* The last column is no argument against it, since that is the very thing in dispute.

**What the two part over.** The premise is the same as two smaller sentences together (`able_from_two`, `stays_from_able`):

1. nobody is asked for what it can't do; and
2. *what is asked of somebody doesn't end by what another does to it.*

The rival grants the first and denies the second, and nothing else. In the main model the first is R20. Half of the second is there too: by R21, as the author reads it, *no claim ends by another's act* (#295). So **as long as one that doesn't agree has a claim on you, nobody else may make you unable** (`as_long_as_one_claims`). That protects you for the sake of whoever you owe something to, and only until it lets you off. That you are protected for your *own* sake is what is left of the premise.

**For your own sake.** Nobody has to grant it. But look at what the rival says: others are to get what you owed them. So somebody has a claim that a stranger can't end, on a loaf perhaps. On what ground? She had it first, she cared for it, she never let it go, she would be lost without it. *Each of these tells for your own body as well* ([#553](../docs/results/301-350.md#553), `one_claim_is_enough` in the main model's proofs). And if your body is yours by such a claim, nobody may do to it what would end that. So **whoever grants anybody one thing against strangers has granted you your body, for your own sake.** For such a norm the premise isn't needed any more, as far as the body goes.

Three ways out are left to the rival. It can give the loaf by a list of names. It can say that bodies don't count, and give no reason. Or it can say that nobody has anything against strangers. Then nobody is owed what the rival wanted to make good.

*What this costs:* it goes by what one has, as the main model does. So taken this way it is no second road of its own. It is one only for whoever takes the premise as it stands.

## What it takes to keep to a norm

A norm here looks at what is so now and at what was so before, and calls one of two things right, or both. Half of the norms speak of *acts* and half of *what comes of them*. That gives 160 that ask something, and all were tried. To *keep* to a norm is more than to do once what it asks. One does it in every case, and not by luck.

```text
160 norms that ask something: half speak of acts, half of what comes of them

How many can't be kept by one that isn't able to
  understand what the norm asks          160  every one
  hold the norm and the case together    130  those that turn on it
  settle what one does                   160  every one
  govern what one acts by                160  every one
  foresee what one's act brings about     80  those that turn on it
  tell what is so                         64  those that turn on it
  remember what was so                    64  those that turn on it
  let others know something                0  none
  take in what others say                  0  none

Beside arguing
  every norm takes             understand, settle, govern
  some take besides            join, foresee, tell, remember
  arguing takes                understand, join, settle, speak, listen
  both                         understand, settle
  every norm, and not arguing  govern
  arguing, and no norm         speak, listen

In how many of four ways somebody does what is in fact asked
  does as it is told, and can see no ground    2
  sees the ground, and not what was said       2
  sees both, and can't hold them together      2
  holds what was said against the ground       4

How many can't let others do this to whoever they ask something of
                                                                      nothing wrong   its own
                                                                      comes of it     doing
  drug, reset or break its mind                                       160            160
  keep from it what the norm asks, or let it have only one's word     160            160
  make it do what another settled                                     160            160
  move its body                                                       160            160
  end it, tie it up or lock it in                                     145            160
  mislead it on what its act brings about, where it can't check        80             80
  mislead it on what is so, where it can't check                       64             64
  erase or forge what it remembers                                     64             64
  gag it                                                                0              0
  keep others' words from it, when it knows the norm                    0              0
  tell it a lie that it can check                                       0              0
  refuse to help, feed or teach it                                      0              0
  take a thing that the norm doesn't ask it to use                      0              0
  say that there are no norms                                           0              0
  leave it alone                                                        0              0

Force, and whether whoever keeps the norm is free of it
                                                if it always did   whenever it does
  on whoever keeps the norm                       no                 no
  on whoever breaks it, while it does             yes                yes
  on whoever broke it, when that is over          yes                no
  on whoever may break it later                   yes                no
  that ends whoever breaks it, while it does      yes                no

What becomes of what was asked of somebody that was made unable
                                                  rid of it by     another loses    it has nothing
                                                  its own doing    what it was owed against who did it
  excused, whoever did it                         2                2                2
  excused, unless it did it or asked for it       0                1                2
  the same, and who did it owes in its place      0                0                2
  nobody may do it (the premise)                  0                0                0
```

**Three are needed whatever the norm is:**

- *to understand what it asks.* Whoever does alike whatever it is asked would do wrong by the contrary norm (`must_know`);
- *to settle what one does,* and
- *to govern what one acts by.* What another settles or moves, or a fault in one's body, may go either way.

**Four more are needed if the norm turns on them:** to hold the norm and the case together, to foresee what comes of an act, to tell what is so, to remember what was (`must_tell`). A norm on who may use a thing turns on most of these. If it told everybody the same whatever had happened, all would take the thing, or nobody would.

**How does one know what is asked?** Somebody says it, or one finds it out. What is said may be wrong. Whoever does as it is told is right as often as the one that tells it, here in two ways of four. Who sees only the grounds, or can't hold the two together, does no better. Only whoever *holds what was said against its ground* does what is in fact asked. So to hold two things together is needed for every norm that one wasn't born knowing. Together with understanding and settling these are the three that arguing takes ([#501](../docs/faculties.md)).

**So the trained dog isn't covered.** It does otherwise when it is told otherwise. That shows that it follows its trainer, and not that it keeps to a norm. The same goes for whoever could surely never check, human or not. *So this road draws the line very near to where arguing draws it,* and doesn't help whoever wants it elsewhere ([criticism 9](../docs/criticisms.md)). One needn't check each time. What counts is that one could.

**How it differs from arguing.** The guess was that the two lists may differ a bit. They do, and *neither holds the other.* Somebody whose body is driven by a fault can argue, and can't keep to a norm. Somebody that can neither speak nor hear can keep to every one, if it knows the norm. What they share is the thinking.

## What follows

**1. One thing asked is enough** (`to_ask_is_to_grant`). Of anybody: either nothing is asked of it, or nobody may break its mind, settle for it what it does, or move its body. A master that says "you ought to obey" has granted it all. One that says nothing and uses a whip has asked for nothing by right.

**2. Nobody may be kept from the norm,** or be left with one person's word for it. Whoever has only a word that could be false does alike whatever the norm asks.

**3. Force on whoever breaks it, and only while it does.** Whoever can end the force by keeping to the norm is left able to keep to it. So stopping an attack is no breach of the premise, with no exception made for it. What was done before is another matter. A norm that still asks something of whoever broke it still has to leave it able, so **it gives no leave to punish** (`still_asked`). Nor does it give leave to strike first at somebody who may break it later.

**4. Some lies are like force.** To mislead somebody on what its act brings about, where it can't check, makes it break the norm unawares. Every norm on what comes of acts has to forbid that. A lie that one can check takes nothing. *The main model now says the same of what is owed:* whoever lies so that a loss comes of it has done it itself ([#552](../docs/results/301-350.md#552)).

## What doesn't follow

- **Anything on things.** To take a thing that the norm doesn't ask one to use takes none of the faculties. Whether it asks one to use that thing is the question of whose it is, and has to be answered first.
- **Help, food, teaching.** To refuse them takes nothing from anybody that it had.
- **To be let speak.** Gagging takes nothing that keeping needs. That is what arguing adds.
- **That one may defend oneself or others.** The premise doesn't forbid it. A norm that forbids all defence fits as well.
- **That an attacker may be killed** when nothing else stops it. Whoever is dead can't begin to keep to the norm. So in the strict reading that we used for punishment this is ruled out too, and it takes a premise of its own (R29 in the main model).
- **That one may not be killed or tied up, if the norm only forbids.** Whoever is dead touches nobody's things. If it is enough that nothing forbidden comes of somebody, 15 of the 160 norms let it be tied up or ended.

**How much hangs on that last one?** Less than it seemed. Those 15 are the norms by which one may always stay as one is, whatever happened. *But a body is always somewhere.* If a norm says anything about who may be where, then it asks somebody at times to move, and whoever is tied up can't. So the gap is only there for norms that say nothing on places. There one has to read a norm as asking that one hold back *oneself*. Then a stone that lies still keeps to none, and nobody is made to keep to a norm by being tied up.

And if it isn't asked of the one that is tied up any more? That is the rival again, and nothing new. *So there is one weak place here, and not two:* whether what is asked of somebody can end by what another does to it.

## Does it give one ethic for everybody?

*The author's guess:* all sapient beings have these faculties, alike in form. To swap the cells of two brains gives no ground to change a rule. So there can be no ground for rules that hold for one and not for the other.

**Half of it follows.** If whether a norm binds somebody turns *only* on what keeping to it takes, it binds all that have that, or none (`same_answer`). Whoever leaves somebody out has to name something else (`something_else`).

**The other half doesn't.** That it may turn on nothing else isn't shown. "Only those who were born here" names something else, and contradicts nothing. Likeness of faculties doesn't make two alike in what they did either, and much does turn on that: who attacked, and who was there first. In the main model this is done by R31, that a rule turns on what somebody *did* and not on what it is. The swap of brain cells is a good picture of that premise, and no proof of it.

What is left isn't little: **whoever is left out is asked nothing.** It does no wrong by running away or by striking back, and nobody has a complaint to make of it. An ethic can leave people out only by giving up every claim on them.

## Beside the main model

| There | Here |
|---|---|
| **R38**, a norm can be found and checked | *follows,* for every norm that asks something: whoever can't find it out can't keep to it, except by luck. R38 also covers a norm that asks nothing, and this doesn't. So one could stand in for the other, and the number of premises would stay the same. *It went another way:* the main model turned out to need neither ([#554](../docs/results/301-350.md#554)) |
| the addition to R38 that one is "left able" if some conduct of one's own ends the force (#219) | *needs no addition:* the conduct is to keep to the norm |
| **R20**, ought implies can | weaker than the premise here, since the rival meets it too |
| **R33 (P1)**, being heard | *another road* to the same body, for whoever claims nothing. P1 gives speaking and listening besides |
| that one argues with a mouth and not with one's hands, an old objection to argumentation ethics | *doesn't touch this road,* which asks for what one acts by |
| no punishment | *the same verdict,* from another side |
| who couldn't tell doesn't answer for it (#290, #372) | *the same verdict:* to foresee is among the faculties |
| **#50**, a lie uses none of the means of the one deceived | *there was a strain, and it led to a mend:* whoever lies so that a loss comes of it owes it, also where the loss is the hearer's own (#552) |
| **R5, R31, R37**: first use, acts, like grounds | *nothing.* They are neither replaced nor made smaller |

**So is it the foundation of the other?** Not in the sense that the rest could be built on it. Each list has something that the other lacks, and things come from neither. But two roads that start from different places, arguing and being asked something, come to the same verdict on mind and body. Whoever turns down one of them still has the other to answer. *It isn't indisputable:* it has its own premise, and the rival named above.

## Open

- **Where nobody has anything against strangers.** There the premise stays a premise. Nothing was found that a critic of that sort has to grant.
- **With its leave.** Somebody asks to be tied up, and owes nobody anything. The premise as worded forbids it. Read it as the main model does: one is left able if a word of one's own ends it.
- **Children.** One that can't keep to a norm yet isn't covered here. That it will be able to one day needs the same step as in the main model.
- **What is asked only at times.** If a norm asks something of you on Mondays, does it protect you on Tuesdays? We took it that it always may ask.
- **By halves.** Every faculty is there or not. Drowsy, drunk or half informed isn't modelled.

## Limits

One that acts, one norm, two cases on each of two questions, and two moments for force. That the three are needed is shown for these norms. The proofs hold for any number of cases, and take as given what makes somebody unable.
