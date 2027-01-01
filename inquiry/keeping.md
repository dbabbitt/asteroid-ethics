# Keeping to a norm, whatever it is

*The author's question* (1 January 2027): does the search for an ethic already imply norms, before anybody knows which ethic is right? If so, one could ask what it takes to *keep* to such a norm, as [argumentation ethics](../docs/faculties.md) asks what it takes to argue, and see what follows from not interfering with that.

**The answer in short.**

- **Yes, on one premise.** Any norm that asks anything of you has to forbid others to break your mind, to settle for you what you do, or to move your body. It makes no difference what the norm asks.
- **Nobody has to suppose that there is such a norm.** That there *may* be one is enough to say: *nobody can show a right to do these things to you.* If there are no norms, there is no such right either.
- **The faculties aren't those of arguing.** The two lists share two. Keeping takes one's hands, and arguing takes a way to speak and to listen.
- **It is a second road to one's own body.** It gives nothing on things.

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

**It doesn't follow from "ought implies can".** There is a rival: *you are bound while you are able, and excused when somebody has made you unable.* Then nobody is ever bound to what it can't do, and nobody is protected (`excused`). The rival contradicts nothing. What it costs: whether anybody is bound at all is then up to whoever is strong enough to make others unable, and one that did so to everybody would have freed everybody of every norm (`frees_everybody`). *So this is a premise, and the whole page rests on it.*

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
```

**Three are needed whatever the norm is:**

- *to understand what it asks.* Whoever does alike whatever it is asked would do wrong by the contrary norm (`must_know`);
- *to settle what one does,* and
- *to govern what one acts by.* What another settles or moves, or a fault in one's body, may go either way.

**Four more are needed if the norm turns on them:** to hold the norm and the case together, to foresee what comes of an act, to tell what is so, to remember what was (`must_tell`). A norm on who may use a thing turns on most of these. If it told everybody the same whatever had happened, all would take the thing, or nobody would.

**How it differs from arguing.** The guess was that the two lists may differ a bit. They do, and *neither holds the other.* Somebody whose body is driven by a fault can argue, and can't keep to a norm. Somebody that can neither speak nor hear can keep to every one, if it knows the norm. Both need to understand and to settle.

## What follows

**1. One thing asked is enough** (`to_ask_is_to_grant`). Of anybody: either nothing is asked of it, or nobody may break its mind, settle for it what it does, or move its body. A master that says "you ought to obey" has granted it all. One that says nothing and uses a whip has asked for nothing by right.

**2. Nobody may be kept from the norm,** or be left with one person's word for it. Whoever has only a word that could be false does alike whatever the norm asks.

**3. Force on whoever breaks it, and only while it does.** Whoever can end the force by keeping to the norm is left able to keep to it. So stopping an attack is no breach of the premise, with no exception made for it. What was done before is another matter. A norm that still asks something of whoever broke it still has to leave it able, so **it gives no leave to punish** (`still_asked`). Nor does it give leave to strike first at somebody who may break it later.

**4. Some lies are like force.** To mislead somebody on what its act brings about, where it can't check, makes it break the norm unawares. Every norm on what comes of acts has to forbid that. A lie that one can check takes nothing.

## What doesn't follow

- **Anything on things.** To take a thing that the norm doesn't ask one to use takes none of the faculties. Whether it asks one to use that thing is the question of whose it is, and has to be answered first.
- **Help, food, teaching.** To refuse them takes nothing from anybody that it had.
- **To be let speak.** Gagging takes nothing that keeping needs. That is what arguing adds.
- **That one may defend oneself or others.** The premise doesn't forbid it. A norm that forbids all defence fits as well.
- **That an attacker may be killed** when nothing else stops it. Whoever is dead can't begin to keep to the norm. So in the strict reading that we used for punishment this is ruled out too, and it takes a premise of its own (R29 in the main model).
- **That one may not be killed or tied up, if the norm only forbids.** *This is the weakest place.* Whoever is dead touches nobody's things. If it is enough that nothing forbidden comes of somebody, 15 of the 160 norms let it be tied up or ended. They don't if a norm asks that one hold back *oneself*. We read it so: a norm asks something of somebody, and a stone that lies still keeps to none. But that is a reading, and it bears the whole weight for life.

## Does it give one ethic for everybody?

*The author's guess:* all sapient beings have these faculties, alike in form. To swap the cells of two brains gives no ground to change a rule. So there can be no ground for rules that hold for one and not for the other.

**Half of it follows.** If whether a norm binds somebody turns *only* on what keeping to it takes, it binds all that have that, or none (`same_answer`). Whoever leaves somebody out has to name something else (`something_else`).

**The other half doesn't.** That it may turn on nothing else isn't shown. "Only those who were born here" names something else, and contradicts nothing. Likeness of faculties doesn't make two alike in what they did either, and much does turn on that: who attacked, and who was there first. In the main model this is done by R31, that a rule turns on what somebody *did* and not on what it is. The swap of brain cells is a good picture of that premise, and no proof of it.

What is left isn't little: **whoever is left out is asked nothing.** It does no wrong by running away or by striking back, and nobody has a complaint to make of it. An ethic can leave people out only by giving up every claim on them.

## Beside the main model

| There | Here |
|---|---|
| **R38**, a norm can be found and checked | *follows,* for every norm that asks something: whoever can't find it out can't keep to it, except by luck. R38 also covers a norm that asks nothing, and this doesn't. So one could stand in for the other, and the number of premises would stay the same |
| the addition to R38 that one is "left able" if some conduct of one's own ends the force (#219) | *needs no addition:* the conduct is to keep to the norm |
| **R20**, ought implies can | weaker than the premise here, since the rival meets it too |
| **R33 (P1)**, being heard | *another road* to the same body, for whoever claims nothing. P1 gives speaking and listening besides |
| that one argues with a mouth and not with one's hands, an old objection to argumentation ethics | *doesn't touch this road,* which asks for what one acts by |
| no punishment | *the same verdict,* from another side |
| who couldn't tell doesn't answer for it (#290, #372) | *the same verdict:* to foresee is among the faculties |
| **#50**, a lie uses none of the means of the one deceived | **a strain.** By the premise a norm on outcomes has to forbid a lie that makes somebody break it unawares. #50 lets the liar answer only under one of its readings. To be looked at again |
| **R5, R31, R37**: first use, acts, like grounds | *nothing.* They are neither replaced nor made smaller |

**So is it the foundation of the other?** Not in the sense that the rest could be built on it. Each list has something that the other lacks, and things come from neither. But two roads that start from different places, arguing and being asked something, come to the same verdict on mind and body. Whoever turns down one of them still has the other to answer. *It isn't indisputable:* it has its own premise, and the rival named above.

## Open

- **The dog.** A trained dog does otherwise when it is told otherwise. Does it *understand* what is asked? If so, this road covers it, and the line wouldn't be at arguing any more ([criticism 9](../docs/criticisms.md)). If one has to tell a norm from an order, and so weigh reasons, the line is nearly where it was.
- **Children.** One that can't keep to a norm yet isn't covered here. That it will be able to one day needs the same step as in the main model.
- **What is asked only at times.** If a norm asks something of you on Mondays, does it protect you on Tuesdays? We took it that it always may ask.
- **By halves.** Every faculty is there or not. Drowsy, drunk or half informed isn't modelled.

## Limits

One that acts, one norm, two cases on each of two questions, and two moments for force. That the three are needed is shown for these norms. The proofs hold for any number of cases, and take as given what makes somebody unable.
