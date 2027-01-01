//! Every decision, in one place (#515): what we hold, whether it is in use, whether the model would be another without it, and which of the six priorities its rival gives up. **This list is what counts.** docs/decisions.md has the reasons and the rivals in words, docs/register.md is printed from here, and a test fails if either says otherwise.
//!
//! To add a decision: a line in `REGISTER`, a row in docs/decisions.md, and a row in `decided.rs` (or in `ELSEWHERE` there). To give one up: `Replaced` with what stands in its place, or `Withdrawn`. Then `AE_SHOW=1 ae justify decisions` prints docs/register.md.

use super::*;
use super::decided::{decided, turning, worlds, F};
use std::collections::{BTreeMap, BTreeSet};
use Priority::*;
use Use::*;
use Weight::*;

/// What the decisions serve. No premises: each is a heading for some, see `PRIORITIES`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum Priority { Heard, Own, Acts, Told, Least, Same }

/// Each priority in a sentence, and the premises of the ledger that say it.
const PRIORITIES: [(Priority, &str, &str); 6] = [
    (Heard, "Nobody's way to object is ended by another's act: not its body, its voice or its life.", "R33, R18, R13, R38, R20"),
    (Own, "What one rightly began is one's own until one lets it go, by one's own word or hand.", "R17, R19, R5, R24, R35"),
    (Acts, "Everybody answers for its own acts, and nobody for what it had no part in. A wrong gives its doer nothing, and takes no claim from anybody else.", "R31, R21, R15, R7, R7″"),
    (Told, "Only what others can tell counts.", "R25"),
    (Least, "Nothing is forbidden for nothing, and no force goes further than it has to.", "R28, R27, R30, R26"),
    (Same, "What counts, counts the same, whoever it is and whenever.", "R37, R23, R39"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Use {
    InUse,
    /// Something else is held in its place.
    Replaced(&'static str),
    /// Given up, and nothing was put in its place but the older rules.
    Withdrawn,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Weight {
    /// Its rival gives up a priority, so the model would be another.
    Shapes,
    /// Its rival gives up none: people may agree on it, and this is what holds where they haven't.
    Convention,
    /// It says how something is told, proved or asked, and no case comes out otherwise.
    Telling,
}

type Entry = (&'static str, Use, Weight, &'static [Priority], &'static str);

const REGISTER: &[Entry] = &[
    ("31", InUse, Shapes, &[Heard], "A disguised proposal that takes over whoever accepts it is an attack on a body"),
    ("128", Replaced("131"), Shapes, &[Heard, Told], "A killer, and nobody else, is held until it is pardoned"),
    ("131", InUse, Shapes, &[Heard, Told], "Whoever attacked a life may be held, whether or not it killed"),
    ("133", InUse, Shapes, &[Acts], "Of a loss that its victim let grow, the lesser of the loss and the cost of stopping it is owed"),
    ("135", InUse, Shapes, &[Heard, Told], "A held attacker is let go when its victim agrees and everybody else in danger is warned"),
    ("141", Replaced("145"), Shapes, &[Least], "The bans on idle prohibitions speak of goods only"),
    ("145", InUse, Shapes, &[Heard], "Whoever can argue, or may one day, is nobody's; the body of one that surely never will is a good"),
    ("146", InUse, Shapes, &[Told, Least], "A stranger is struck only if it is armed, was asked, didn't stand down, and nothing less stops it"),
    ("147", InUse, Shapes, &[Heard, Acts], "To put forward what would undo the rules is no attack"),
    ("149", InUse, Shapes, &[Told], "Whoever might have meant what can't be undone is held; that it was meant is only presumed"),
    ("150", InUse, Shapes, &[Heard, Least], "Where to wait for an answer would cost a life, one need not wait"),
    ("151", InUse, Shapes, &[Acts], "A taking need not leave enough for those who may be in need"),
    ("154", InUse, Shapes, &[Heard, Acts], "Nobody is deprived of its place, and nobody has to provide one"),
    ("155", InUse, Shapes, &[Acts], "Nobody owes anything over what it had no part in"),
    ("157", InUse, Shapes, &[Heard, Acts], "A ship's owner may put out whom it likes where that one can live"),
    ("160", InUse, Shapes, &[Own, Acts, Least], "A wrong takes no use from its victim, so the least force that restores it is permitted"),
    ("161", InUse, Telling, &[Same], "The papers say from what the verdicts follow, and not that a defender of slavery contradicts itself"),
    ("162", InUse, Shapes, &[Acts, Least], "To kill is permitted only against a grave wrong that nothing less stops"),
    ("163", InUse, Shapes, &[Heard, Acts], "A danger that has done no wrong may be held, and never killed"),
    ("165", InUse, Telling, &[Same], "An intuition about a case counts under four conditions, for us as against us"),
    ("166", InUse, Shapes, &[Heard, Told], "A seizure of a body with no end in sight may be met as an attack on a life; a taking of goods may not"),
    ("167", InUse, Shapes, &[Heard, Least], "Force takes no kind of loss that counts and that the wrong wouldn't cause"),
    ("168", InUse, Shapes, &[Told], "A doubt whether somebody can argue counts if one that looked so turned out to"),
    ("169", InUse, Shapes, &[Heard, Told, Least], "An attacker is held only while it is open that its attack goes on, and nothing less would do"),
    ("170", InUse, Shapes, &[Acts, Told], "Nobody has to keep evidence for another; whoever destroyed it by a wrong bears the doubt"),
    ("171", InUse, Shapes, &[Told, Least], "A milder means rules out a stronger one only if it does as well however things may be"),
    ("173", InUse, Shapes, &[Heard, Acts], "Whoever tied somebody up sees to it, or lets it go"),
    ("174", InUse, Shapes, &[Heard, Acts], "A bystander may be put at risk only if it surely isn't left worse off than without that"),
    ("176", InUse, Shapes, &[Told], "A threat to do what one may not do voids what is handed over for it"),
    ("177", InUse, Shapes, &[Heard, Acts, Told, Least], "The rules of force: a bystander first, and whoever surely attacks is taken to do it itself"),
    ("178", InUse, Shapes, &[Told], "Pain that something would have relieved is owed at what the relief would have cost"),
    ("179", InUse, Shapes, &[Acts], "A doubt that a wrong made falls on its doer"),
    ("180", InUse, Shapes, &[Acts], "Everybody that chose the loss owes the whole, and it is paid once"),
    ("181", InUse, Shapes, &[Heard, Told, Least], "One that can't be asked may be helped, by the least that surely leaves it no worse off"),
    ("182", InUse, Shapes, &[Told, Least], "A doubt that nobody made by a wrong falls where the loss can be made good"),
    ("184", InUse, Shapes, &[Same], "Whoever does the like itself can't object to it"),
    ("185", InUse, Shapes, &[Told, Least], "On a doubt that nobody made, no person is touched, and only what can be undone is done"),
    ("186", InUse, Shapes, &[Own, Told], "A no that may be panic is overruled only where the danger is sure"),
    ("187", InUse, Shapes, &[Heard, Least], "A guardian may choose whatever risks no lasting loss for nothing"),
    ("188", InUse, Shapes, &[Heard, Acts], "There are robots, drones and goods, and no fourth kind; what a drone does falls on its guardian"),
    ("189", InUse, Shapes, &[Acts], "A guardian's breach costs it the least for which somebody else takes the drone in"),
    ("190", InUse, Shapes, &[Heard, Acts, Least], "A guardian may resist just what anybody may; whoever sent a drone is stopped before the drone is harmed"),
    ("191", InUse, Telling, &[Heard], "That a rule be justified to whom it binds is told as a step of its own"),
    ("192", InUse, Shapes, &[Same], "An objection counts the same, whoever raises it"),
    ("193", InUse, Shapes, &[Heard], "To be heard is to have some way to object that nobody may end; so each body is its own"),
    ("194", InUse, Shapes, &[Own], "What counts against a use is that another use, rightly begun and not let go, would be stopped"),
    ("195", InUse, Shapes, &[Own, Told], "A use is over when its user says so"),
    ("196", InUse, Shapes, &[Heard, Least], "Force ends with the attack, so that its doer is left a way to be heard"),
    ("197", InUse, Shapes, &[Own, Acts], "Nobody is stopped for not paying or not serving"),
    ("198", InUse, Shapes, &[Heard, Told], "Whoever could show that its attack is over, and won't, is held by its own choice"),
    ("202", InUse, Shapes, &[Heard], "A claim that a rule is right is open only if by that rule everybody can be heard"),
    ("203", InUse, Shapes, &[Told], "A held attacker is cleared once no fault that fits what it did is left untried or unwarded"),
    ("204", InUse, Shapes, &[Same, Least], "What a rule says of an act turns only on what tells against it"),
    ("208", InUse, Shapes, &[Heard, Acts], "Whoever silenced somebody owes it a way to speak"),
    ("213", InUse, Shapes, &[Heard], "A norm binds only whom it leaves able to find it out"),
    ("215", Withdrawn, Shapes, &[Acts], "The starving may take bread where the owner wouldn't die of it"),
    ("217", InUse, Shapes, &[Own], "Nobody is bound to join by what it would be bound by if it refused"),
    ("222", InUse, Shapes, &[Own], "Silence lets nothing go"),
    ("223", InUse, Shapes, &[Own, Told], "A thing is taken back only by a group in which its owner surely is"),
    ("224", Withdrawn, Shapes, &[Told], "An owner keeps from the starving what the longest winter asks for"),
    ("225", InUse, Shapes, &[Acts, Told], "What is owed isn't raised by what the only taker asks"),
    ("233", Withdrawn, Shapes, &[Acts], "A taker isn't stopped if it would lose more than the owner"),
    ("234", Withdrawn, Shapes, &[Acts], "A need that doesn't end may bring an owner down to what it needs"),
    ("237", InUse, Shapes, &[Own, Acts], "Want is no exception to title"),
    ("242", InUse, Shapes, &[Acts, Least], "No room has to be kept open for all"),
    ("244", InUse, Shapes, &[Told], "A doubt about which norm is right gives no leave to use force"),
    ("246", InUse, Shapes, &[Heard, Least], "Whoever is let into an empty room by the rules isn't put out of it to die"),
    ("248", InUse, Shapes, &[Heard, Acts, Told, Least], "On conduct there is one table, and it settles every case"),
    ("249", InUse, Shapes, &[Own, Acts, Least], "Two that want one thing may never both use force"),
    ("250", InUse, Shapes, &[Heard, Least], "Among guardians' orders, one means is always left where the table permits any"),
    ("251", InUse, Shapes, &[Same], "Losses are asked of each by itself, and not added up over people"),
    ("252", InUse, Telling, &[Same], "Rivals over a norm are told what separation would take, and which division is left open"),
    ("253", InUse, Shapes, &[Told], "An act is barred by where it leads only if that is sure"),
    ("255", InUse, Shapes, &[Own, Acts], "No act of another's changes whose a thing is"),
    ("259", InUse, Shapes, &[Told], "Terms under which it attacked again aren't used for it again"),
    ("260", InUse, Shapes, &[Own], "Before any count things may be used, and what was begun goes on"),
    ("263", InUse, Shapes, &[Own, Told], "Whoever speaks from a thing keeps it until it lets go; nobody else can tell that another place would do"),
    ("274", InUse, Shapes, &[Told], "A drone put off for however long is still a drone"),
    ("282", InUse, Shapes, &[Own], "\"May finish\" is said of what was open or one's own"),
    ("283", InUse, Shapes, &[Same, Own], "What doesn't tell against going on doesn't tell against beginning"),
    ("284", InUse, Shapes, &[Heard, Own], "Nobody's body is used against its word, not by one inside it either"),
    ("285", InUse, Shapes, &[Heard, Least], "The bearer may end the use, by what cuts the one inside least"),
    ("286", InUse, Shapes, &[Own, Acts], "Not to save isn't to kill"),
    ("289", InUse, Shapes, &[Acts], "Nobody else is asked for what nature or a dead robot did"),
    ("290", InUse, Shapes, &[Acts, Told], "One owes for what one could tell, also if one didn't look"),
    ("292", InUse, Shapes, &[Heard, Own], "A part lent to argue with is its user's body only while nothing else would do"),
    ("295", InUse, Shapes, &[Acts], "By a wrong only its doer can lose a claim"),
    ("297", InUse, Shapes, &[Acts], "An act has a part in a harm if with some of the others it is what brings it"),
    ("300", InUse, Shapes, &[Same], "What everybody puts on everybody wrongs nobody"),
    ("301", InUse, Shapes, &[Acts, Same], "What counts against an act is the harm that it added to what was there"),
    ("304", InUse, Shapes, &[Heard], "Whoever force kept from ever arguing is answered as if it argued"),
    ("307", InUse, Shapes, &[Heard], "Whoever was kept from arguing by anything done to it counts, permitted or not"),
    ("308", InUse, Shapes, &[Heard, Acts], "Whoever was made in another's room owes nothing for a stay that it couldn't end"),
    ("311", InUse, Shapes, &[Heard, Acts], "A maker can't hold its robot to orders that it locked against question"),
    ("314", InUse, Shapes, &[Own, Least], "A thing that nobody uses isn't shut by what somebody says of it"),
    ("315", InUse, Shapes, &[Same, Least], "That a chance is gone doesn't tell against a taking"),
    ("316", InUse, Shapes, &[Own, Told], "A place is taken up when one can no longer turn away and others can tell"),
    ("322", InUse, Shapes, &[Heard, Told], "What one speaks from one may finish with there, as nobody else can tell that it isn't needed"),
    ("325", InUse, Shapes, &[Same], "A loss is told by one measure, whether a use ends or a chance is gone"),
    ("326", InUse, Shapes, &[Heard, Acts], "A claim in goods leaves the debtor what it lives and speaks by"),
    ("335", InUse, Shapes, &[Told], "What somebody did can be shown once for good, and how things stand can't"),
    ("336", InUse, Shapes, &[Told], "What trials show lasts, and a ward clears nobody once it is gone"),
    ("340", InUse, Shapes, &[Own, Least], "A right of way ends by its holder's word, or when nobody is left whose it is"),
    ("341", InUse, Shapes, &[Heard], "Nobody that came without leave is put out to die, or left worse off for having come"),
    ("346 (3)", InUse, Shapes, &[Told, Least], "A helper that can't tell who began may hold both"),
    ("346 (6)", InUse, Shapes, &[Told, Least], "Food that would surely rot before its owner could have it may be eaten"),
    ("347 (4)", InUse, Shapes, &[Own], "Among equal claims to too few berths, the ship's owner chooses"),
    ("348", InUse, Shapes, &[Heard, Acts], "A claim follows what its debtor could spare and gave away, and never its last"),
    ("349", InUse, Shapes, &[Own, Acts], "An owner may stop giving, and may not take away what is there"),
    ("351", InUse, Convention, &[], "Of two guardians that disagree, whoever has the drone in hand decides what can be undone"),
    ("352 (1)", InUse, Shapes, &[Heard], "A debtor's gift that somebody lives in waits for its claim"),
    ("353 (2)", InUse, Shapes, &[Own, Acts], "A gift that comes back to the debtor answers for the debt again"),
    ("355", Replaced("361"), Shapes, &[Acts], "Whoever began something is made to finish it"),
    ("356", InUse, Shapes, &[Acts, Told], "A machine that deals for its owner binds it, also by a slip that others couldn't tell"),
    ("358 (5)", InUse, Shapes, &[Told], "An agent binds its sender as far as others were shown"),
    ("360", InUse, Shapes, &[Acts], "While a claim waits for whoever lives in a gift, the debtor owes for the wait first"),
    ("363 (4)", InUse, Shapes, &[Heard, Acts], "Whoever put a patient to sleep and stops wakes it, or hands it on"),
    ("365", InUse, Shapes, &[Told], "What wasn't said counts as far as both could tell it"),
    ("367", InUse, Shapes, &[Own, Told], "What was handed over goes back if what it was for didn't come"),
    ("368", InUse, Shapes, &[Own, Told], "\"It is yours at once\" covers a late price and not a lie"),
    ("370 (2)", InUse, Shapes, &[Acts], "Nobody has to guard against another's wrong beforehand"),
    ("370 (3)", InUse, Shapes, &[Acts, Told], "For another's wrong one answers if one saw it coming and helped it on"),
    ("371 (2)", InUse, Shapes, &[Heard, Acts], "A buyer that didn't pay has the thing as a borrower whose time is up"),
    ("371 (3)", InUse, Shapes, &[Heard, Own, Acts], "A creditor may have what its debtor could have back"),
    ("372", InUse, Shapes, &[Told], "Whoever strikes owes unless it is shown that it had to"),
    ("373", InUse, Telling, &[Told], "Eight questions are asked before the tables, and aren't in them"),
    ("375 (1)", InUse, Shapes, &[Own, Acts], "What costs its holder passes only if it is taken"),
    ("377 (1)", InUse, Shapes, &[Acts], "Whoever killed its partner keeps its own share, and gets nothing of the other's"),
    ("377 (2)", InUse, Shapes, &[Acts], "Whoever killed in defence may take up what was left, as anybody may"),
    ("377 (3)", InUse, Shapes, &[Own, Told], "A claim that only this thing can show counts once somebody has begun to look"),
    ("378", InUse, Shapes, &[Acts], "The goods of whoever answers for a neglect may be used at once to turn it away"),
    ("379", InUse, Shapes, &[Acts, Told], "What was sold at its price to one that couldn't tell is out of reach of a neglect"),
    ("381", InUse, Shapes, &[Own, Acts], "A price paid while a thief has the thing makes it the buyer's"),
    ("382", InUse, Shapes, &[Same, Least], "An older claim gives way to one in danger where that costs its owner nothing"),
    ("383", InUse, Shapes, &[Own, Told], "A later buyer keeps what its owner let be seen as sold"),
    ("384", InUse, Convention, &[], "Five things have an answer where nothing was said, and may be agreed otherwise"),
    ("387", InUse, Shapes, &[Told], "A change is idle if uses of that kind were seen to go on across it"),
    ("392", InUse, Shapes, &[Own, Acts], "A use that was begun holds against what others do, and not only against what happens"),
    ("396", InUse, Telling, &[Told], "The questions on conduct are worded so that they say what the table says"),
    ("397", InUse, Shapes, &[Acts], "For a death the care is owed that the blow took, as after a maiming"),
    ("399", InUse, Shapes, &[Own, Told], "That care is owed until its victim would surely be gone, and nobody lets the killer off"),
    ("402", InUse, Shapes, &[Heard], "Being heard says what others may not do, and not what they have to provide"),
    ("405 (2)", InUse, Shapes, &[Told], "Where something only may have ended the use, the care goes on"),
    ("405 (4)", InUse, Shapes, &[Own], "Whoever takes up a claim left to nobody has the rounds that it collected"),
    ("406 (4)", InUse, Shapes, &[Heard, Acts], "Where one of two goes without for good, it isn't one whose leave runs, nor one that the other's act brought to this"),
    ("407", InUse, Shapes, &[Heard, Acts], "A borrower with no other voice keeps the part only while it has leave, or if its lender's act brought it to this"),
    ("408", InUse, Shapes, &[Heard, Own], "A loan goes back when its time is up, unless its holder would lose something for good"),
    ("409", InUse, Shapes, &[Heard], "Whoever gave up its home in good faith for another isn't put out of that to die"),
    ("410", InUse, Shapes, &[Heard, Acts], "A guest whose leave is over may be put out, if its host would die otherwise and didn't bring it to this"),
    ("411", InUse, Shapes, &[Acts, Told], "Whoever was careless pays, and while its leave runs only one that saw it coming goes without"),
    ("412", InUse, Shapes, &[Told], "One is taken to know what it was told, and what it is shown to have seen"),
    ("413", InUse, Shapes, &[Acts], "A guest that couldn't go owes for its stay, and not for its host's death"),
    ("414", InUse, Shapes, &[Acts], "For what a drone does owes whoever was its guardian then, or sent it"),
    ("415", InUse, Shapes, &[Acts], "A keeper owes nothing to one that came to the danger, or for a wrong that it didn't see coming"),
    ("416", InUse, Shapes, &[Own, Acts, Least], "Either of two may hold the other off a third's bread, and gains no bread by it"),
    ("417", InUse, Shapes, &[Acts, Told], "A debtor's friend owes only while a claim on the gift has to wait for it"),
    ("418", InUse, Shapes, &[Acts], "Whoever stopped a drone that had no guardian owes for that"),
    ("419", InUse, Shapes, &[Acts, Told], "Whoever hands on a danger that it could tell of owes, unless the other knew"),
    ("420", InUse, Shapes, &[Acts], "Whoever was robbed of a danger owes only for the harm that it would have done anyway"),
    ("421", InUse, Shapes, &[Acts], "Whoever could tell of a danger owes for it until somebody takes it on rightly and knows"),
    ("422", InUse, Shapes, &[Acts], "A guardian robbed of its drone without a fault of its own doesn't owe for it"),
    ("423", InUse, Shapes, &[Heard, Acts], "Whoever was told of a claim and gives the house on in silence owes for the wait"),
    ("424", InUse, Shapes, &[Acts, Told], "Of two dangers it is asked of the one that did the harm who could tell"),
    ("425", InUse, Shapes, &[Own], "Turns are a rule for those that agreed on them"),
    ("426", InUse, Shapes, &[Own], "Many have a part in a harm only if they stop a use that somebody had"),
    ("427", InUse, Shapes, &[Acts], "A guardian doesn't owe for its drone while others hold it on a doubt"),
    ("428", InUse, Shapes, &[Acts, Told], "Whoever could tell what a helpless one needs answers until somebody takes it on and knows"),
    ("429", InUse, Shapes, &[Told], "A warning frees if nothing was kept back that would have helped"),
    ("430", InUse, Shapes, &[Acts], "Being robbed frees nobody of what its own neglect would have brought anyway"),
    ("431", InUse, Shapes, &[Acts], "To know of a danger isn't to agree to it"),
    ("432", InUse, Shapes, &[Acts, Told], "A guardian that was only careless gets its drone back"),
    ("433", InUse, Shapes, &[Own, Told], "A thing passes only if its owner showed that it does"),
    ("434", InUse, Shapes, &[Acts], "A robbed guardian owes its drone the word that would still help"),
    ("435", Replaced("441"), Shapes, &[Told], "One is a good if it has no feature that all shown to be unable lack"),
    ("436", InUse, Shapes, &[Least], "What stands idle and may be wanted again is open to one that can give it back"),
    ("437", InUse, Shapes, &[Heard, Least], "A guardian may choose for its drone whatever nothing else surely beats"),
    ("438", InUse, Shapes, &[Least], "What its owner surely will make no use of is open to whoever comes"),
    ("439", InUse, Shapes, &[Acts], "Whoever took a thing owes what it surely cost to find it"),
    ("440", InUse, Shapes, &[Acts, Told], "Whoever comes to a danger bears what it would have been told had it asked"),
    ("441", InUse, Shapes, &[Told], "That one can't argue is shown by trying every known way"),
    ("442", InUse, Shapes, &[Acts], "Whoever gave up its home, and could tell that only others' would be left, is kept out"),
    ("443", InUse, Shapes, &[Acts, Told], "A guardian that was told that it never looks saw it"),
    ("444", InUse, Shapes, &[Told], "A trial counts for another if they are alike in all but what is known to make no difference"),
    ("445", InUse, Shapes, &[Acts, Told], "That a keeper believed that all knew doesn't free it"),
    ("446", InUse, Shapes, &[Acts], "The search for a stolen thing is owed in full by the cheapest way, however dear"),
    ("447", InUse, Shapes, &[Acts], "Each of several thieves owes the whole of what it had a part in"),
    ("448", InUse, Telling, &[Heard], "That being put out ends no use is no premise where P1 says it already"),
    ("449", InUse, Telling, &[Own], "That a rule comes to rest is what a critic may be asked to grant, and no premise"),
    ("450", InUse, Telling, &[Own], "That a rule comes to rest is told as following from P3"),
    ("451", InUse, Telling, &[Least], "What isn't forbidden isn't ranked"),
    ("452", InUse, Telling, &[Own], "P3 stays as it is worded"),
    ("453", InUse, Telling, &[Told], "That want of one's own making counts for nothing is told against need, and changes no rule"),
    ("454", Replaced("455"), Shapes, &[Heard], "Whoever came in good faith and gave up its own stays, where neither had a part"),
    ("455", InUse, Shapes, &[Own, Acts], "Where neither had a part and one goes without, the thing is its first owner's"),
    ("456", InUse, Shapes, &[Acts], "Whoever destroyed another's only home gives up its own last one, if one of the two goes without"),
    ("457", InUse, Telling, &[Same], "\"Once, and never again\" is told as a rival that costs P2, and not as refuted"),
    ("458", InUse, Shapes, &[Acts], "One's own doing is what one did, and what one saw coming and could have stopped"),
    ("459", InUse, Shapes, &[Acts], "What was sold after a wrong is still had by one that is lost by it otherwise"),
    ("460", InUse, Shapes, &[Acts], "What was snatched gives nobody the say over a drone"),
    ("461", InUse, Shapes, &[Acts], "A mistake doesn't spare its doer where one of two goes without"),
    ("462", InUse, Shapes, &[Acts], "Where one place is left, whoever's own act left it so goes, the owner too"),
    ("463", InUse, Shapes, &[Acts], "The oldest claim on a wrongdoer's home holds against its buyer too"),
    ("464", InUse, Shapes, &[Acts], "Whoever lost its home by several may ask any of them"),
    ("465", InUse, Shapes, &[Least], "An idle room isn't barred, whichever way one reads that a norm must be findable"),
    ("466", InUse, Shapes, &[Least], "An owner bars somebody only where its use would be stopped or something spoiled"),
    ("467", InUse, Shapes, &[Own, Same], "Of two victims of one wrong, whoever is in stays"),
    ("468", InUse, Shapes, &[Acts], "A home that wore away was ended by whoever took enough that it would stand without that"),
    ("469", InUse, Shapes, &[Own, Least], "One that couldn't go again may not come into a room that its owner may need"),
    ("470", InUse, Shapes, &[Same, Own], "A loss counts however small"),
    ("471", InUse, Shapes, &[Acts], "One that came by its own act goes, where the owner lost its other home later and not by choice"),
    ("472", InUse, Shapes, &[Least], "A seat for each makes one adrift able to go again, so an idle room is open to it"),
    ("473", InUse, Shapes, &[Acts], "An owner that chose to end its other home goes itself"),
    ("474", InUse, Shapes, &[Told, Least], "Only a seat that was given now counts"),
    ("475", InUse, Shapes, &[Told], "That an owner is long gone or silent doesn't make it sure that it won't come"),
    ("476", InUse, Shapes, &[Same, Own], "To sell or give a thing is a use as much as to eat it"),
    ("477", InUse, Shapes, &[Own, Acts], "To pay for a wrong is no leave to do it"),
    ("478", InUse, Shapes, &[Acts], "One threatened into a wrong owes what the one that threatened can't pay"),
    ("479", InUse, Shapes, &[Own], "A loan for a set time ends on its day, and not before"),
    ("480", InUse, Shapes, &[Acts], "Whoever is about to kill by its own act may be stopped, by mistake or not"),
    ("481", InUse, Shapes, &[Same], "Whoever says that one may do a wrong and pay gives that leave against itself"),
    ("482", InUse, Telling, &[Acts], "That the doer bears the doubt is told as following, and not as a premise"),
    ("483", InUse, Shapes, &[Heard, Same], "Neither of two in one body is cut away to save the other"),
    ("484", InUse, Shapes, &[Own, Acts], "A creditor uses its debtor's thing until the debt is made up, and doesn't sell it"),
    ("485", InUse, Shapes, &[Heard, Told], "To have found a rule right is to have left others a way to show that it is wrong"),
    ("486", InUse, Shapes, &[Same], "What tells for an act tells against stopping it, by one rule"),
    ("487", InUse, Telling, &[Same], "That a verdict doesn't turn on who argues isn't granted with being heard"),
    ("488", InUse, Shapes, &[Told], "Whoever takes because it loses more has to be sure of it"),
    ("489", InUse, Shapes, &[Own, Told], "Walking off isn't letting go, but for whoever knew that it is taken so"),
    ("490", InUse, Shapes, &[Own], "Letting go leaves a thing as it was before one had it"),
    ("491", InUse, Telling, &[Same], "A set of demands comes with something that meets it"),
    ("492", InUse, Shapes, &[Same], "If need counts, it counts of everybody who might be given the thing"),
    ("493", InUse, Shapes, &[Own], "Consent is asked of acts, and not of rules"),
    ("494", InUse, Shapes, &[Told], "A sign that could be given with the weapon still there ends no hold"),
    ("495", InUse, Shapes, &[Own], "One can refuse only for a use that is itself against nobody"),
    ("496", InUse, Shapes, &[Own, Told], "An act has begun, for whoever it touches, when it begins to use what they use"),
    ("497", InUse, Telling, &[Own], "The step from may to must keep off is put on two things that name no duty"),
    ("498", InUse, Shapes, &[Acts], "Of two that each chose a part, the one goes that chose the last step"),
    ("499", InUse, Shapes, &[Heard, Acts], "Leave to destroy is leave, a warning frees no thief, and a deal puts nobody out to die"),
    ("500", InUse, Shapes, &[Acts, Told], "Of several that burnt a home each, whoever knowingly burnt the last goes"),
    ("501", InUse, Shapes, &[Heard], "Five things can't be handed on without its being another that argues"),
    ("502", InUse, Shapes, &[Acts], "If whoever answers first has nothing to give, the next is asked"),
    ("503", InUse, Telling, &[Same], "That a word counts for one side only is told as a reason against need, and not as a refutation"),
    ("504", InUse, Telling, &[Same], "A new case is put to ten questions before anything is decided for it"),
    ("505", InUse, Telling, &[Same], "A premise that follows from others gets no function of its own"),
    ("506", InUse, Telling, &[Same], "P5 is asked of a whole rule"),
    ("507", InUse, Shapes, &[Heard, Least], "Whoever set something off isn't hurt until it tells how to stop it"),
    ("508", InUse, Shapes, &[Acts], "Of what was poured together each has what it put in, and the loss is the pourer's"),
    ("509", InUse, Shapes, &[Acts, Told], "A second theft takes neither standing nor title, and its doer owes what keeps it off"),
    ("510", InUse, Shapes, &[Acts], "Whoever had to put something up because of a thief is owed that"),
    ("511", InUse, Shapes, &[Own, Acts], "Whoever put its part into another's thing has no share of the price, and keeps the part"),
    ("512", InUse, Shapes, &[Own, Least], "What grew over another's ground may be cut where it stops a use that was first"),
    ("513", InUse, Shapes, &[Own, Least], "A new house may not take light that another's use already lives by"),
    ("514", InUse, Shapes, &[Acts], "Several thieves that each made one lock necessary each owe it whole, once"),
    ("515", InUse, Telling, &[Same], "A decision shapes the model if its rival gives up one of six priorities, and is a convention otherwise"),
    ("516", InUse, Telling, &[Same], "That who argues makes no difference is a clause of P2, and that force stops with the act follows from P3"),
    ("517", InUse, Telling, &[Same], "The small model can be told from nine suppositions under the six priorities, and the eleven sentences stay for now"),
    ("518", InUse, Telling, &[Same], "The six priorities are headings, and a case is decided by the sentences under them"),
    ("519", InUse, Telling, &[Same], "Of two that Heard speaks for, it is asked whose act left it so, and where a case is its own mirror image nobody may use force"),
    ("520", InUse, Telling, &[Own], "Being let finish stays a premise, for the one case that the other priorities leave open"),
    ("521", InUse, Telling, &[Own], "That a thing is one's own only while one speaks for it is told as costing what criticism 3 costs, and no more"),
    ("522", InUse, Shapes, &[Acts, Told], "Whoever didn't see a harm coming answers for it only if something showed it that there was something to ask"),
    ("523", InUse, Telling, &[Acts], "Who chose the last step is asked in the sixth of the six questions, and the rule on conduct takes it in"),
    ("524", InUse, Shapes, &[Acts], "A debtor's gift isn't reached while the debtor itself can still pay, and the seventh question asks whether whoever answers first can"),
    ("525", InUse, Telling, &[Acts], "That nobody is made to act is asked in the first of the six questions, and what only a wrongdoer can stop is asked there with it"),
    ("526", InUse, Telling, &[Same], "What is lost with each of the eleven sentences is told by the plainest case that nothing decides without it"),
    ("527", InUse, Shapes, &[Acts, Told], "Of two that fight each is asked by itself: whoever was seen to strike may be held until it is shown that it had to"),
    ("528", InUse, Telling, &[Own], "That one may finish with what one can surely spare is as much as one verdict, on the hardest case, and no easier case will do"),
    ("529", InUse, Shapes, &[Told, Heard], "A word counts for the occasion it was said for, and of a mind that comes and goes the last clear word counts, as late as one can wait"),
    ("530", InUse, Shapes, &[Acts, Told], "Of several of whom one is a danger, only those are held that let themselves be, or that can't be asked and would die otherwise, or the only one left"),
    ("531", InUse, Shapes, &[Own, Acts], "If a robot is copied the old one keeps what it had and owed; if nobody can tell which is the old one, they share both"),
    ("532", InUse, Shapes, &[Acts, Least], "A device may do to whoever comes only what a hand might do to each that may come"),
    ("533", InUse, Shapes, &[Heard, Own], "What keeps somebody alive while it does nothing isn't taken off it so that it dies; what it would first have to take up or eat may be"),
    ("534", InUse, Telling, &[Acts, Own], "That one may finish with what one can surely spare comes to two mild sentences: one may lay a thing down and have it back, and whose it is doesn't change by the weather"),
    ("535", InUse, Shapes, &[Acts, Same], "A robot that is copied and destroyed has died, and hasn't moved; one that is repaired part by part, reset or carried over goes on"),
    ("536", InUse, Shapes, &[Acts, Told], "A mind that is only stored is a thing; a machine that is switched off and would argue in its own body is asleep"),
    ("537", InUse, Shapes, &[Own, Acts], "What was agreed for being late is due as far as it was handed over beforehand, and not if the other made one late"),
    ("538", InUse, Shapes, &[Acts, Told], "An owner that silently watches another build in good faith keeps its ground, and owes for what was spent since it saw"),
    ("539", InUse, Shapes, &[Heard, Told], "Whoever wants to find out whether its rule is right has to hear everyone, as whoever has found it right does"),
    ("540", InUse, Shapes, &[Acts, Same, Told], "A robot cut in two, of which each half goes on, has gone on twice: they share what it had, and each owes all that it owed"),
    ("541", InUse, Telling, &[Acts, Own], "What is mine doesn't stop being mine by what befell somebody else and nobody did"),
    ("542", InUse, Shapes, &[Acts, Told], "Something is somebody already if what has to be added to it couldn't argue without it"),
    ("543", InUse, Shapes, &[Own, Acts], "If one mishap strikes us both, what is mine stays mine unless it would have stopped being mine by what befell me and it alone"),
    ("544", InUse, Shapes, &[Acts, Told], "Something is somebody already if it has a body of its own and what has to be added brings none of what can't be handed on: to understand, to hold two things together, to settle"),
    ("545", InUse, Shapes, &[Acts, Told], "Whoever could tell that it wouldn't be able to go on the day, and let the owner count on it, goes where one of the two has to; told in time, the owner may not end its other place"),
    ("546", InUse, Telling, &[Acts, Own], "That one was let in counts, by the word alone, as far as the word reached; that it counts after that is a decision (#406) and doesn't follow"),
    ("547", InUse, Shapes, &[Acts, Same], "What both did tells them apart no more than what neither did, and the next question is asked"),
    ("548", InUse, Shapes, &[Acts], "Whoever turns a danger from one of two owes the other what its act added, and what it had a part in and let come, and nothing for having helped only one"),
    ("549", InUse, Telling, &[Told, Own], "Want that its owner couldn't tell of ends no claim, whoever speaks for need; what is left in question is want that is plain"),
    ("550", InUse, Shapes, &[Own, Acts, Told], "One that was let in stays while its leave runs, and after that only if its host's own act brought it to this; else the thing is its owner's"),
];

/// The priority that a fact belongs to, and whether it tells against *it* there (true) or for it. If a decision turns on a fact the other way round, or on one that is here with none, it is at odds with the rest.
const OF_FACTS: &[(F, Option<(Priority, bool)>)] = &[
    (F::grave, Some((Heard, false))),
    (F::o_grave, Some((Heard, true))),
    (F::undo, Some((Heard, true))),
    (F::turns, Some((Heard, true))),
    (F::first, Some((Own, false))),
    (F::o_first, Some((Own, true))),
    (F::let_in, Some((Own, false))),
    (F::o_agreed, Some((Own, false))),
    (F::says_no, Some((Own, false))),
    (F::let_go, Some((Own, true))),
    (F::agreed, Some((Own, true))),
    (F::over, Some((Own, true))),
    (F::did, Some((Acts, true))),
    (F::wrong, Some((Acts, true))),
    (F::going, Some((Acts, true))),
    (F::meant, Some((Acts, true))),
    (F::saw, Some((Acts, true))),
    (F::could, Some((Acts, true))),
    (F::avert, Some((Acts, true))),
    (F::keeps, Some((Acts, true))),
    (F::third, Some((Acts, false))),
    (F::can_pay, Some((Acts, false))),
    (F::o_part, Some((Acts, false))),
    (F::o_knew, Some((Acts, false))),
    (F::o_paid, Some((Acts, true))),
    (F::showed, Some((Told, true))),
    (F::shown, Some((Told, false))),
    (F::sure, Some((Told, true))),
    (F::less, Some((Least, false))),
    (F::idle, Some((Least, true))),
    (F::spare, Some((Least, true))),
    (F::o_back, Some((Least, true))),
    // want, short of life and voice: no decision turns on it
    (F::o_wants, None),
    (F::gave_up, Some((Own, false))),
];

/// Decisions in which a fact tells the other way, each with the reason. Whatever isn't here fails the check.
const OTHER_WAY: &[(&str, F, &str)] = &[
    ("#146", F::says_no, "it was asked to stand down, and to refuse that tells others something"),
    ("#170", F::says_no, "it was asked to show something, and the same"),
    ("#171", F::sure, "what is sure there is that the milder thing does, which tells for it"),
    ("#348", F::third, "the somebody else is the debtor, and the thing came from it"),
    ("#349", F::keeps, "in hand is what it was given already, which is its own"),
    ("#352 (1)", F::third, "as in #348"),
    ("#387", F::shown, "what others can tell there is that the change does no harm, which tells for the other"),
    ("#387", F::showed, "what it let others see there is that its own use needs more, which is a word of its own"),
    ("#399", F::sure, "what is sure there is that the use would have ended anyway"),
    ("#405 (2)", F::sure, "the same"),
    ("#460", F::keeps, "to have the drone in hand is to have begun, and no wrong"),
    ("#467", F::keeps, "to have the home in hand is to have begun"),
    ("#478", F::o_paid, "whoever threatened has paid the victim already, so nothing is left to pay"),
];

fn number(s: &str) -> &str {
    let s = s.trim_start_matches(['#', '|', ' ']);
    &s[..s.bytes().take_while(u8::is_ascii_digit).count()]
}

/// The rows of a table in a page, by what stands in their first column.
fn first_column(page: &str) -> impl Iterator<Item = &str> {
    page.lines().filter_map(|l| l.strip_prefix("| #")?.split(" |").next())
}

struct Read { page: Vec<String>, cases: u64 }

fn read() -> Result<Read, String> {
    const LIST: &str = include_str!("../../../../docs/decisions.md");
    const LEDGER: &str = include_str!("../../../../docs/premises.md");
    const CHECKS: &str = include_str!("mod.rs");
    let entry = |n: &str| REGISTER.iter().find(|e| e.0 == n);
    let mut cases = 0u64;

    // the same decisions here and in the pages
    let here: BTreeSet<&str> = REGISTER.iter().map(|e| e.0).collect();
    if here.len() != REGISTER.len() {
        return Err("a decision is in the register twice".into());
    }
    let list = LIST.split("## The rows by the rule").next().unwrap_or("");
    let listed: BTreeSet<&str> = first_column(list).collect();
    let numbers: BTreeSet<&str> = listed.iter().map(|n| number(n)).collect();
    let marks = ["decision of the author", "ecided* (the author", "onfirmed by the author", "ecided by the author", "**Withdrawn**"];
    let ledger = |what: &'static [&'static str]| LEDGER.lines().filter(move |l| l.starts_with("| ") && !number(l).is_empty() && what.iter().any(|m| l.contains(m)));
    let mut there = listed.clone();
    there.extend(LEDGER.lines().filter(|l| l.starts_with("| ") && marks.iter().any(|m| l.contains(m))).map(number).filter(|n| !n.is_empty() && !numbers.contains(n)));
    if let Some(n) = here.symmetric_difference(&there).next() {
        return Err(format!("#{n} is a decision in the register or in the pages, and not in both"));
    }

    // in use, or given up for something that is in use; and the pages say so too
    let checked: BTreeSet<&str> = CHECKS.lines().filter(|l| l.starts_with("        (\"")).flat_map(|l| l.split('#').skip(1).map(number)).collect();
    let rows = decided();
    let coded: BTreeSet<&str> = rows.iter().map(|d| number(d.of)).collect();
    let (mut both, mut row_only, mut check_only, mut neither) = (0, 0, 0, vec![]);
    let mut gone = vec![];
    let mut weights: BTreeMap<Weight, u32> = Default::default();
    let mut serves: BTreeMap<Priority, u32> = Default::default();
    for (n, used, weight, for_what, says) in REGISTER {
        match used {
            InUse => {
                match (coded.contains(number(n)), checked.contains(number(n))) {
                    (true, true) => both += 1,
                    (true, false) => row_only += 1,
                    (false, true) => check_only += 1,
                    (false, false) => neither.push(format!("#{n}")),
                }
                *weights.entry(*weight).or_default() += 1;
                if *weight == Shapes {
                    for_what.iter().for_each(|p| *serves.entry(*p).or_default() += 1);
                }
            }
            Replaced(by) => {
                if !REGISTER.iter().any(|e| number(e.0) == *by && e.1 == InUse) && !checked.contains(by) {
                    fail("replaced by what isn't in use", (n, by))?;
                }
                gone.push(format!("| #{n} | {says} | #{by} |"));
            }
            Withdrawn => {
                if !ledger(&["**Withdrawn**"]).any(|l| number(l) == *n) {
                    fail("the ledger doesn't say that it is withdrawn", n)?;
                }
                gone.push(format!("| #{n} | {says} | withdrawn |"));
            }
        }
        if (*weight == Shapes) == for_what.is_empty() && *weight != Telling {
            fail("whatever shapes the model serves a priority, and a convention none", n)?;
        }
    }

    // each fact pulls one way, in every decision; and what the register says a decision serves is what its row turns on
    let of = |f: F| OF_FACTS.iter().find(|e| e.0 == f).and_then(|e| e.1);
    let mut odd: Vec<(&str, F)> = vec![];
    let mut elsewhere: Vec<String> = vec![];
    let mut by_none: Vec<&str> = vec![];
    // rivals that turn a fact round or bring in one that belongs to no priority; that leave out all that some priority says there; or do neither
    let mut rivals = [0u32; 3];
    let mut ours_turn: BTreeMap<Priority, u32> = Default::default();
    // of two priorities that pull apart in a decision, the first against it and the second for it: it always goes against it, never, or it turns on more
    let mut apart: BTreeMap<(Priority, Priority), [Vec<&str>; 3]> = Default::default();
    for d in &rows {
        let ws = worlds(d.facts);
        let n = number(d.of);
        let e = entry(d.of.trim_start_matches('#')).or_else(|| REGISTER.iter().find(|e| number(e.0) == n));
        let in_use = REGISTER.iter().any(|e| number(e.0) == n && e.1 == InUse);
        let turn = |rule| -> Vec<(F, bool)> { d.facts.iter().enumerate().filter_map(|(i, &f)| { let (a, b) = turning(rule, &ws, i); (a + b > 0).then_some((f, a > 0)) }).collect() };
        let ours = turn(d.ours);
        cases += ws.len() as u64;
        if in_use {
            odd.extend(ours.iter().filter(|(f, against)| of(*f).is_none_or(|p| p.1 != *against)).map(|(f, _)| (d.of, *f)));
        }
        let served: BTreeSet<Priority> = ours.iter().filter_map(|(f, _)| of(*f).map(|p| p.0)).collect();
        served.iter().for_each(|p| *ours_turn.entry(*p).or_default() += 1);
        let mut parts = served.clone();
        for (_, rival) in &d.rivals {
            cases += ws.len() as u64;
            let its = turn(*rival);
            let its_p: BTreeSet<Priority> = its.iter().filter_map(|(f, _)| of(*f).map(|p| p.0)).collect();
            parts.extend(&its_p);
            let round = its.iter().any(|(f, against)| of(*f).is_none_or(|p| p.1 != *against) && !ours.contains(&(*f, *against)));
            rivals[if round { 0 } else if served.iter().any(|p| !its_p.contains(p)) { 1 } else { 2 }] += 1;
        }
        if let Some(e) = e {
            if e.2 == Shapes && !e.3.iter().any(|p| parts.contains(p)) {
                // that something counts the same for everybody is no fact of one case, so no row can show it; and a word that means something else in a row doesn't show what it turns on
                if e.3.contains(&Same) { by_none.push(d.of) } else if !OTHER_WAY.iter().any(|o| o.0 == d.of) { elsewhere.push(format!("{} {:?} {:?}", d.of, e.3, parts)) }
            }
        }
        if in_use {
            for (f, _) in ours.iter().filter(|x| x.1) {
                for (g, _) in ours.iter().filter(|x| !x.1) {
                    let (Some(p), Some(q)) = (of(*f), of(*g)) else { continue };
                    let on = |k: u32, f: F| d.facts.iter().position(|&h| h == f).is_some_and(|i| k >> i & 1 == 1);
                    let both: BTreeSet<bool> = ws.iter().filter(|(k, _)| on(*k, *f) && on(*k, *g)).map(|(_, w)| (d.ours)(w)).collect();
                    let at = match (both.contains(&true), both.contains(&false)) { (true, false) => 0, (false, true) => 1, (true, true) => 2, _ => continue };
                    let list = &mut apart.entry((p.0, q.0)).or_default()[at];
                    if !list.contains(&d.of) { list.push(d.of) }
                }
            }
        }
    }
    let known: Vec<(&str, F)> = OTHER_WAY.iter().map(|o| (o.0, o.1)).collect();
    if odd != known {
        return Err(format!("facts that tell the other way: {odd:?}"));
    }
    if !elsewhere.is_empty() {
        return Err(format!("decisions that turn on nothing that the register says they serve: {elsewhere:#?}"));
    }

    let mut page = vec!["== use".to_string()];
    let used = REGISTER.iter().filter(|e| e.1 == InUse).count();
    page.push(format!("{} decisions: {used} in use, {} not", REGISTER.len(), gone.len()));
    page.push(format!("{both} have a row of their own beside their rivals and a check, {row_only} a row, {check_only} a check, and {} neither", neither.len()));
    page.push(if neither.is_empty() { "–".into() } else { neither.join(", ") });
    page.push("== gone".into());
    page.extend(gone);
    page.push("== weights".into());
    let weight = |w| weights.get(&w).copied().unwrap_or(0);
    page.push(format!("{} shape the model, {} are conventions, and {} say how something is told", weight(Shapes), weight(Convention), weight(Telling)));
    page.push("== priorities".into());
    for (p, says, premises) in PRIORITIES {
        page.push(format!("| **{p:?}** | {says} | {premises} | {} | {} |", serves.get(&p).copied().unwrap_or(0), ours_turn.get(&p).copied().unwrap_or(0)));
    }
    page.push("== rivals".into());
    page.push(format!("{} rivals turn a fact round, or bring in one that belongs to no priority; {} leave out all that some priority says there; {} do neither", rivals[0], rivals[1], rivals[2]));
    page.push("== other way".into());
    page.extend(OTHER_WAY.iter().map(|(n, f, why)| format!("| {n} | {} | {why} |", decided::say(*f))));
    page.push(format!("({})", by_none.join(", ")));
    page.push("== apart".into());
    for ((p, q), l) in &apart {
        let show = |v: &Vec<&str>| if v.is_empty() { "–".into() } else { v.join(", ") };
        page.push(format!("| {p:?} | {q:?} | {} | {} | {} |", show(&l[0]), show(&l[1]), show(&l[2])));
    }
    page.push("== register".into());
    for (n, used, weight, for_what, says) in REGISTER.iter().filter(|e| e.1 == InUse) {
        let _ = used;
        let what = if *weight == Convention { "a convention".to_string() } else {
            let list: Vec<String> = for_what.iter().map(|p| format!("{p:?}")).collect();
            format!("{}{}", if *weight == Telling { "told: " } else { "" }, list.join(", "))
        };
        page.push(format!("| #{n} | {says} | {what} |"));
    }
    Ok(Read { page, cases })
}

/// `ae justify decisions`: the register, as docs/register.md has it.
pub fn decisions() -> String {
    match read() {
        Ok(r) => r.page.join("\n") + "\n",
        Err(e) => format!("FAILS: {e}\n"),
    }
}

/// The register beside the pages and the rows in `decided.rs` (#515).
pub(super) fn register() -> Check {
    const PAGE: &str = include_str!("../../../../docs/register.md");
    let r = read()?;
    if std::env::var("AE_SHOW").is_err() {
        if let Some(row) = r.page.iter().find(|r| !r.starts_with("==") && !PAGE.contains(r.as_str())) {
            return fail("docs/register.md is out of date", row);
        }
        let lines: Vec<&str> = PAGE.lines().collect();
        for (i, l) in lines.iter().enumerate().filter(|(_, l)| l.starts_with("| ")) {
            if !lines.get(i + 1).is_some_and(|n| n.starts_with("|--")) && !r.page.iter().any(|r| r == l) {
                return fail("docs/register.md has a line that the program doesn't", l);
            }
        }
    }
    Ok(r.cases)
}

/// Under which priority each sentence of the small model stands (docs/core.md, in its order). Five says two things: that a wrong takes no claim from others is Own as much.
const UNDER: [Priority; 11] = [Heard, Same, Own, Same, Acts, Own, Told, Acts, Heard, Least, Acts];

/// The premises under the six priorities (#516). *First,* whether each priority is needed: in how many cases of the two tables no other speaks. *Then* how much of "the least that is enough" follows: a force is made of what it takes from the attacker, and `stops` says which are enough. If each part of a force has to be permitted, in whatever order it comes, and whoever has been stopped has its own like everybody else, then a force is permitted only if no part of it is enough. Beside that the sentence itself, which counts.
pub(super) fn under_priorities() -> Check {
    let mut cases = 0u64;
    let mut alone: BTreeMap<Priority, [u32; 2]> = Default::default();
    let mut hear = |says: Vec<(u32, bool)>, table: usize| {
        cases += 1;
        let who: BTreeSet<Priority> = says.iter().map(|s| UNDER[s.0 as usize - 1]).collect();
        if let (1, Some(p)) = (who.len(), who.first()) {
            alone.entry(*p).or_default()[table] += 1;
        }
    };
    every_thing().iter().for_each(|t| hear(on_thing(t, NOW), 0));
    conduct_without_drones().iter().for_each(|f| hear(on_conduct(f, NOW), 1));

    // which sets of four things that a force may take would stop the act: whatever holds an enough one is enough
    let (mut kinds, mut same, mut more) = (0u32, 0u32, 0u32);
    // forces that hold more than is enough: let pass by "whatever stops it", by the count, and by the order
    let mut excess = [0u32; 3];
    for stops in 0u32..1 << 16 {
        let on = |force: u32| stops >> force & 1 == 1;
        if (0..16u32).any(|a| on(a) && (0..4).any(|i| !on(a | 1 << i))) || stops == 0 || on(0) {
            continue;
        }
        kinds += 1;
        cases += 16;
        let least = (0..16u32).filter(|&a| on(a)).map(u32::count_ones).min().unwrap_or(0);
        // taking them one after another, in any order: none once it is stopped
        fn passes(force: u32, took: u32, on: &dyn Fn(u32) -> bool) -> bool {
            took == force || (!on(took) && bits(force & !took, 4).all(|i| passes(force, took | 1 << i, on)))
        }
        let by_order: Vec<u32> = (0..16).filter(|&a| on(a) && passes(a, 0, &on)).collect();
        let by_count: Vec<u32> = (0..16).filter(|&a| on(a) && a.count_ones() == least).collect();
        if let Some(a) = by_count.iter().find(|a| !by_order.contains(a)) {
            return fail("the least force, and a part of it is forbidden", (stops, a));
        }
        if by_order == by_count { same += 1 } else { more += 1 }
        for a in (0..16u32).filter(|&a| on(a) && bits(a, 4).any(|i| on(a & !(1 << i)))) {
            excess[0] += 1;
            excess[1] += u32::from(by_count.contains(&a));
            excess[2] += u32::from(by_order.contains(&a));
        }
    }
    counts(format!("{alone:?}; {kinds} {same} {more}; {excess:?}"), "{Heard: [110, 239], Own: [278, 192], Acts: [72, 359], Told: [32, 86], Least: [0, 477], Same: [50, 25]}; 166 94 72; [875, 0, 0]")?;
    Ok(cases)
}

/// Mirror images (#519). Two robots, one place, and whoever hasn't it dies. Each of five things may point to the one, to the other, to neither or to both: who chose the step that left too little, who wronged the other, whose the place is, who is in it; and whether its owner let the other in. Heard speaks for both, so it settles nothing. The questions of #498, #462, #455 and first use are asked in their order.
/// Counted: the cases, those that each question settles, those that none does, and of these the ones that are their own mirror image: with the names exchanged they are what they were.
/// *Last,* of the decisions in which Heard, Own and Acts pull apart and more is asked: to which priority does the fact belong that settles it?
pub(super) fn mirror_images() -> Check {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum At { One, Other, Neither, Both }
    const EACH: [At; 4] = [At::One, At::Other, At::Neither, At::Both];
    // whoever is pointed at alone: true is the one
    let alone = |a: At| match a { At::One => Some(true), At::Other => Some(false), At::Neither | At::Both => None };
    let swap = |a: At| match a { At::One => At::Other, At::Other => At::One, both => both };
    let (mut cases, mut settled, mut mirrored) = (0u64, [0u32; 6], 0u32);
    for (step, wrong, owner, inside) in EACH.into_iter().flat_map(|s| EACH.into_iter().flat_map(move |w| EACH.into_iter().flat_map(move |o| EACH.map(|i| (s, w, o, i))))) {
        for let_in in [false, true] {
            // to let somebody in there has to be an owner, and another that is inside
            if let_in && (alone(owner).is_none() || !(inside == swap(owner) || inside == At::Both)) {
                continue;
            }
            cases += 1;
            // who stays?
            let says = [alone(step).map(|w| !w), alone(wrong).map(|w| !w), if let_in { alone(owner).map(|w| !w) } else { None }, alone(owner), alone(inside)];
            let by = says.iter().position(Option::is_some).unwrap_or(5);
            settled[by] += 1;
            mirrored += u32::from(by == 5 && [step, wrong, owner, inside].iter().all(|&a| swap(a) == a));
        }
    }
    // two facts that pull apart, one against it and one for it, each of another of the three; what settles it where both hold?
    let of = |f: F| OF_FACTS.iter().find(|e| e.0 == f).and_then(|e| e.1);
    let three = |f: F| of(f).map(|p| p.0).filter(|p| matches!(p, Heard | Own | Acts));
    let mut by: BTreeMap<Priority, BTreeSet<&str>> = Default::default();
    let mut asked: BTreeSet<&str> = Default::default();
    for d in decided().iter().filter(|d| REGISTER.iter().any(|e| number(e.0) == number(d.of) && e.1 == InUse)) {
        let ws = worlds(d.facts);
        let n = d.facts.len();
        for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
            let (Some(p), Some(q)) = (three(d.facts[i]), three(d.facts[j])) else { continue };
            let (against, helps) = (turning(d.ours, &ws, i).0 > 0, turning(d.ours, &ws, j).1 > 0);
            if p == q || !against || !helps {
                continue;
            }
            for k in (0..n).filter(|&k| k != i && k != j) {
                cases += 1;
                let both = |k: u32| k >> i & 1 == 1 && k >> j & 1 == 1;
                let verdict = |code: u32| ws.iter().find(|w| w.0 == code).map(|w| (d.ours)(&w.1));
                if ws.iter().any(|w| both(w.0) && w.0 >> k & 1 == 0 && verdict(w.0 | 1 << k).is_some_and(|v| v != (d.ours)(&w.1))) {
                    asked.insert(d.of);
                    if let Some(r) = of(d.facts[k]) { by.entry(r.0).or_default().insert(d.of); }
                }
            }
        }
    }
    let by: Vec<String> = by.iter().map(|(p, l)| format!("{p:?} {}", l.len())).collect();
    counts(format!("{cases} {settled:?} {mirrored} {} {by:?}", asked.len()), "423 [160, 80, 16, 32, 16, 16] 16 18 [\"Heard 15\", \"Own 4\", \"Acts 9\", \"Told 1\", \"Least 1\"]")?;
    Ok(cases)
}
