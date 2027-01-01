//! What we have to say to what the program finds in the decisions. It is printed beside it, in docs/decisions-as-code.md and docs/priorities.md. Each note says by facts and numbers what it is about, so one that is missing, or that is about nothing any more, fails the check.

use super::decided::{Kind::{self, *}, F};

/// Two facts that pull apart, and that no decision asks together: what settles them, or why it needn't be settled.
#[rustfmt::skip]
pub(super) const UNASKED: &[(Kind, F, F, &str)] = &[
    (Goes, F::did, F::first, "who had it first, and did the other a wrong since, goes (#456); who bought it before that, and helped the wrong on: #502 (4)"),
    (Force, F::did, F::o_agreed, "what one agreed to is no wrong to it (#363, #431)"),
    (Goes, F::wrong, F::first, "the same (#456)"),
    (Goes, F::wrong, F::less, "#508: if it can be parted, it needn't give up the whole, whoever did it"),
    (Force, F::going, F::o_agreed, "the same, for as long as one can still say no (#493)"),
    (Goes, F::saw, F::says_no, "to refuse counts for one's body, whatever one saw (#284); for a thing it changes nothing"),
    (Goes, F::saw, F::o_agreed, "whoever agreed bears it (#431), so it doesn't go; #499 (1)"),
    (Owes, F::avert, F::third, "#370 (3): it owes only if it helped the wrong on"),
    (Owes, F::avert, F::o_knew, "#440 and #445, which ask it as \"could have told\""),
    (Goes, F::over, F::first, "can't both be: to whom it was given, that one wasn't first"),
    (Goes, F::let_go, F::first, "nothing hangs on it: it was first, and let go (R5)"),
    (Goes, F::let_go, F::let_in, "nothing hangs on it: what one has let go isn't one's own"),
    (Goes, F::let_go, F::less, "nothing hangs on it (R5)"),
    (Goes, F::let_go, F::o_agreed, "nothing hangs on it"),
    (Goes, F::spare, F::first, "P3: who was first keeps also what it can spare (#393, #497)"),
    (Goes, F::spare, F::let_in, "who has it by leave goes by the leave (#82, #479)"),
    (Goes, F::spare, F::grave, "can't both be: what one lives by can't be spared"),
    (Goes, F::spare, F::less, "what is milder goes first (#557)"),
    (Goes, F::spare, F::o_agreed, "a debt that was forgiven (#397)"),
    (Goes, F::idle, F::first, "#113: it is open to who can give it back"),
    (Goes, F::idle, F::let_in, "goes by the leave (#82, #479)"),
    (Goes, F::idle, F::grave, "#469: it counts as needed"),
    (Goes, F::idle, F::less, "the same: whoever could do with less has no ground to ask for more (#113)"),
    (Goes, F::idle, F::o_agreed, "nothing hangs on it"),
    (Goes, F::sure, F::first, "goes by what is sure (#438)"),
    (Goes, F::sure, F::let_in, "goes by the leave"),
    (Goes, F::sure, F::grave, "#341: that it is sure makes no difference"),
    (Goes, F::o_first, F::first, "can't both be"),
    (Goes, F::o_first, F::says_no, "a body was nobody's before (#284); for a thing it changes nothing"),
    (Goes, F::o_first, F::o_part, "#473, #498: whose step came last"),
    (Goes, F::o_first, F::o_agreed, "goes by what it agreed to (#82, #431)"),
    (Force, F::o_grave, F::shown, "one that others can tell is no danger is a bystander (#174, #206)"),
    (Force, F::o_grave, F::o_agreed, "the same (#493)"),
    (Goes, F::o_back, F::first, "#113"),
    (Goes, F::o_back, F::let_in, "goes by the leave"),
    (Goes, F::o_back, F::says_no, "its body isn't lent against its word, not for a moment (#284, #493)"),
    (Goes, F::o_back, F::grave, "its own use goes first (#469)"),
    (Goes, F::o_back, F::less, "the same"),
    (Goes, F::o_back, F::o_agreed, "nothing hangs on it"),
];

/// What follows if a question of `priorities.rs` has an answer, and where that comes from; in their order.
pub(super) const SO: [(&str, &str); 10] = [
    ("nobody is made to serve", "#355, #361"),
    ("then it is open to the other", "#113, #436"),
    ("then it stays", "#341"),
    ("then it is bound by that", "R5, #195"),
    ("then the other bears it", "#498, #431, #440"),
    ("then no more than that, or nothing", "#557, #160, #339"),
    ("then that one is asked", "#370, #500; #502, #524"),
    ("then it goes against it", "#155, R31"),
    ("then it doesn't", "R31"),
    ("then it is left alone", "#156, R25"),
];

/// Where a decision says otherwise than the first question that has an answer: the decision, the question, and why.
#[rustfmt::skip]
pub(super) const OTHERWISE: &[(&str, usize, &str)] = &[
    ("#135", 5, "holding ends only if it is shown to be over *and* its victim lets it go, since others may be in danger"),
    ("#135", 6, "holding ends only if it is shown to be over *and* its victim lets it go, since others may be in danger"),
    ("#146", 8, "whoever only has a weapon, and hasn't been asked or hasn't said no, has begun nothing"),
    ("#157", 5, "whoever has somewhere to go loses nothing for good, so what the other brought on doesn't matter, and the room goes back"),
    ("#166", 10, "its own wrong made the doubt, and the row doesn't say so"),
    ("#186", 6, "what is shown there is that the *no* is its own word, and not that a danger is over"),
    ("#284", 8, "it had a part in the other's being there, and a body answers for nothing (#145)"),
    ("#285", 3, "it would die of it, and it is in the body of one that says no (#284)"),
    ("#311", 4, "it says yes since its maker locked that in, so the yes isn't its own"),
    ("#406 (4)", 5, "the same, of whoever can do without the thing; and where both had a part in it, neither counts (#547)"),
    ("#407", 5, "the same: whoever can wait gives the part back (#408)"),
    ("#410", 5, "the same, of a guest that can live elsewhere"),
    ("#467", 7, "the wrongdoer favoured one of two victims, and answers for nothing by that"),
    ("#481", 8, "the wrong is over, so what it did is no part in what is asked"),
];
