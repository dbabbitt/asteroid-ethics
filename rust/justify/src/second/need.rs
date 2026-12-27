//! Part of `ae justify second` (mod.rs): need, want and surplus against title.

use super::*;

/// The needy first, for a thing nobody uses: where nobody is in need it is shut to all, and one it refuses gets in by wasting
/// what it has.
pub(super) fn need() -> Check {
    let mut cases = 0;
    let first = |has: [u32; 3], y: usize| has[y] == 0;
    let repaired = |has: [u32; 3], y: usize| has[y] == 0 || has.iter().all(|&n| n > 0);
    for code in 0..27u32 {
        let has = [code % 3, code / 3 % 3, code / 9];
        cases += 1;
        if has.iter().all(|&n| n > 0) && ((0..3).any(|y| first(has, y)) || !(0..3).all(|y| repaired(has, y))) {
            return fail("nobody in need", has);
        }
        for y in 0..3 {
            let mut wasted = has;
            wasted[y] = 0;
            if !repaired(wasted, y) {
                return fail("wasting didn't pay", (has, y));
            }
        }
    }
    Ok(cases)
}

/// Up to three free units and up to three robots in need of one: of all 65536 rules on when a robot not in need may take a unit, those
/// that always leave enough, and among them the ones that forbid nothing idly. One is left, "as long as enough is left"; "the
/// needy first" leaves enough and forbids idly.
pub(super) fn spare() -> Check {
    let at = |n: u32, k: u32| 1u32 << (4 * n + k);
    // enough is left if every robot in need can then be handed a unit of its own
    let served = |n: u32, k: u32| (0..k).all(|i| i < n);
    let leaves = |rule: u32| (0..4).all(|n| (0..4).all(|k| rule & at(n, k) == 0 || n > 0 && served(n - 1, k)));
    let good: Vec<u32> = (0..1 << 16).filter(|&r| leaves(r)).collect();
    let tight: Vec<u32> = good.iter().copied().filter(|&r| !good.iter().any(|&m| m != r && sub(r, m))).collect();
    let first = (1..4).fold(0, |m, n| m | at(n, 0));
    if tight.len() != 1 || !good.contains(&first) || tight.contains(&first) || !sub(first, tight[0]) {
        return fail("not one rule, or the needy first is it", (tight, first));
    }
    Ok(1 << 16)
}

/// Need against surplus (#200): three robots with up to four units each, every order of takings by whoever has none from whoever has two or more. A taking leaves
/// nobody else in need, and takings end after as many as there are in need or units to spare. Then one that uses its unit up every round, for up to eight rounds,
/// against a saver of up to nine; and every rule on which of two that can do without alike is taken from.
pub(super) fn need_against_surplus() -> Check {
    fn run(has: [u32; 3], steps: u32) -> Option<u32> {
        let mut most = steps;
        for (x, y) in (0..3).flat_map(|x| (0..3).map(move |y| (x, y))) {
            if x == y || has[y] != 0 || has[x] < 2 {
                continue;
            }
            let mut next = has;
            next[x] -= 1;
            next[y] += 1;
            if (0..3).any(|z| next[z] == 0 && has[z] != 0) {
                return None;
            }
            most = most.max(run(next, steps + 1)?);
        }
        Some(most)
    }
    let mut cases = 0;
    for code in 0..125u32 {
        let has = [code % 5, code / 5 % 5, code / 25];
        cases += 1;
        let needy = has.iter().filter(|&&h| h == 0).count() as u32;
        let spare: u32 = has.iter().map(|&h| h.saturating_sub(1)).sum();
        if run(has, 0) != Some(needy.min(spare)) {
            return fail("takings from surplus", has);
        }
    }
    for (rounds, saved) in (0..=8u32).flat_map(|r| (1..=9u32).map(move |s| (r, s))) {
        cases += 1;
        let (mut saver, mut other) = (saved, 1);
        for _ in 0..rounds {
            other -= 1;
            if saver >= 2 {
                saver -= 1;
                other += 1;
            }
            if other == 0 {
                // nothing left to take: it goes without, and is given its unit back only to be counted next round
                other = 1;
            }
        }
        if saver != saved.saturating_sub(rounds).max(1) {
            return fail("the saver", (rounds, saved, saver));
        }
    }
    for bears in 0..4u32 {
        cases += 1;
        let alike = (bears & 1 == 1) == (bears & 2 == 2);
        if alike && bears != 0 && bears != 3 {
            return fail("why me", bears);
        }
    }
    Ok(cases)
}

/// Claims on what others have to spare (#207): up to eight units, every set of amounts the holder may use, every bound: the claim on what is above the bound lasts
/// exactly if the holder may never use more than the rest. Up to six friends, bounds up to four: what they can hold with none above the bound they can hold so.
pub(super) fn surplus_claims() -> Check {
    let mut cases = 0;
    for have in 0..=8u32 {
        for may in 0..1u32 << (have + 1) {
            for claim in 0..=have {
                cases += 1;
                let uses = || (0..=have).filter(|u| may >> u & 1 == 1);
                if uses().all(|u| have - u >= claim) != (uses().max().unwrap_or(0) <= have - claim) {
                    return fail("bound", (have, may, claim));
                }
            }
        }
        for need in 1..=4u32 {
            cases += 1;
            let taken = |used: u32| need.min(have - used);
            if taken(have) != 0 || (0..have).any(|u| taken(u) == 0) {
                return fail("saver pays", (have, need));
            }
        }
    }
    for friends in 1..=6u32 {
        for bound in 0..=4u32 {
            for have in 0..=friends * bound {
                cases += 1;
                let mut rest = have;
                for _ in 0..friends {
                    rest -= rest.min(bound);
                }
                if rest != 0 {
                    return fail("spread", (friends, bound, have));
                }
            }
        }
    }
    Ok(cases)
}

/// The duty to rescue (#214): every rule on who has to help, by a part in it, a comparable cost and whose fault it is: what the search for norms needs leaves
/// four, his and none among them, and with nothing but a part to count, one. And every rule by how much was given already (up to seven): due at first and never a
/// comparable cost in all, it is due to somebody and not to the next.
pub(super) fn duty_to_help() -> Check {
    let mut cases = 0;
    let (mut passed, mut by_acts) = (Vec::new(), Vec::new());
    for rule in 0..256u32 {
        cases += 1;
        // Bit 0: a part; bit 1: a comparable cost; bit 2: the needy one's own fault.
        let due = |i: u32| rule >> i & 1 == 1;
        if (0..8).any(|i| if i & 1 == 1 { !due(i) } else { i & 2 != 0 && due(i) }) {
            continue;
        }
        passed.push(rule);
        if (0..8).all(|i| due(i) == due(i & 1)) {
            by_acts.push(rule);
        }
    }
    let ours = 0b1010_1010;
    if passed != [ours, ours | 1, ours | 1 << 4, ours | 1 | 1 << 4] || by_acts != [ours] {
        return fail("who has to help", (passed, by_acts));
    }
    for bound in 2..=8u32 {
        for rule in 0..256u32 {
            cases += 1;
            let due = |s: u32| s < 8 && rule >> s & 1 == 1;
            if due(0) && (0..8).all(|s| !due(s) || s + 1 < bound) && !(0..8).any(|s| due(s) && !due(s + 1)) {
                return fail("the next one", (bound, rule));
            }
        }
    }
    Ok(cases)
}

/// Bread for the starving (#215): every rule on when a taker may be stopped, by whether it dies of that and whether the owner would die of the taking: one is left.
/// Every way that living may hang on the owner's force and on one's own act: the two measures of what force takes agree wherever living takes no act of one's own.
/// And up to ten units, any need, up to twelve takers: the owner is never brought below what it lives on.
pub(super) fn starving() -> Check {
    let mut cases = 0;
    let mut left = Vec::new();
    for rule in 0..16u32 {
        cases += 1;
        // Bit 0: the taker dies of being stopped; bit 1: the owner would die of the taking.
        let may = |dies: u32, owner: u32| rule >> (dies | owner << 1) & 1 == 1;
        if may(0, 0) && may(0, 1) && may(1, 1) && !may(1, 0) {
            left.push(rule);
        }
    }
    if left != [0b1101] {
        return fail("one rule", left);
    }
    for lives in 0..16u32 {
        cases += 1;
        let alive = |force: u32, acts: u32| lives >> (force | acts << 1) & 1 == 1;
        let by_force = alive(0, 1) && !alive(1, 1);
        let by_still = alive(0, 0) && !alive(1, 0);
        let no_act_needed = alive(0, 0) == alive(0, 1) && alive(1, 0) == alive(1, 1);
        if no_act_needed && by_force != by_still {
            return fail("two measures", lives);
        }
    }
    for units in 0..=10u32 {
        for need in 0..=units {
            for takers in 0..=12u32 {
                cases += 1;
                let rest = (0..takers).fold(units, |n, _| if need < n { n - 1 } else { n });
                if rest < need {
                    return fail("never below", (units, need, takers));
                }
            }
        }
    }
    Ok(cases)
}

/// A winter whose length nobody knows (#224): up to eight units, up to eight taken, every set of lengths up to six that can't be ruled out. The owner eats one a round. It
/// surely lives exactly if what is left lasts the longest winter; if it might keep only what it surely needs, it is left short in some winter wherever two lengths are open.
pub(super) fn unknown_winter() -> Check {
    let mut cases = 0;
    let lives = |mut has: u32, rounds: u32| {
        (0..rounds).all(|_| {
            let eats = has > 0;
            has = has.saturating_sub(1);
            eats
        })
    };
    for poss in 1..128u32 {
        let open = || (0..7u32).filter(move |l| poss >> l & 1 == 1);
        let mut starves = false;
        for (n, k) in (0..=8u32).flat_map(|n| (0..=n).map(move |k| (n, k))) {
            cases += 1;
            let spare = open().all(|l| lives(n - k, l));
            if spare != (open().max().unwrap_or(0) + k <= n) {
                return fail("the longest winter", (poss, n, k));
            }
            // the rival: it may stop a taker only if it would surely die of the taking
            starves |= open().any(|l| lives(n - k, l)) && !spare && open().all(|l| lives(n, l));
        }
        if starves != (poss.count_ones() > 1) {
            return fail("only what it surely needs", poss);
        }
    }
    Ok(cases)
}

/// Two that starve and one loaf to spare (#229): every course of up to six acts, in which the owner may give the loaf to one of them, once, and each may take it from
/// wherever it is. Who may use force goes by title: at most one of the two may, neither before the owner's word, and leaving out the takings changes nothing. If it went by
/// who has the loaf, that would change it.
pub(super) fn two_starve() -> Check {
    let mut cases = 0;
    let mut by_having_moves = 0;
    // 0 the owner, 1 and 2 the two that starve; may `x` keep `y` from it by force?
    let title = |acts: &[u32]| acts.iter().find(|a| **a < 2).map_or(0, |a| a + 1);
    let holder = |acts: &[u32]| acts.iter().fold(0, |h, a| match a {
        2 | 3 => a - 1,
        _ => h,
    });
    let may = |owner: u32, x: u32, y: u32| owner == x && (y == 0 || x != 0);
    for n in 0..=6u32 {
        for code in 0..5u32.pow(n) {
            cases += 1;
            // 0, 1 given to the one or the other; 2, 3 taken by the one or the other; 4 nothing
            let acts: Vec<u32> = (0..n).map(|i| code / 5u32.pow(i) % 5).collect();
            let without: Vec<u32> = acts.iter().copied().filter(|a| !(2..4).contains(a)).collect();
            let owner = title(&acts);
            let (one, other) = (may(owner, 1, 2), may(owner, 2, 1));
            if (one && other) || (one || other) != (owner != 0) || may(0, 0, 1) || may(0, 0, 2) {
                return fail("who may use force", acts);
            }
            if owner != title(&without) {
                return fail("takings left out", acts);
            }
            by_having_moves += u32::from(holder(&acts) != holder(&without));
        }
    }
    if by_having_moves == 0 {
        return fail("by who has it", 0);
    }
    Ok(cases)
}

/// The last water hole (#232): what flows, what the first draw, the least they live on, and what another needs, each up to six, and whether it would die without. Others may
/// drink by the model where that takes nothing from the first, or they would die otherwise and the first live. Against a rule that lets everybody drink where there is enough for
/// all to live on: they part only where the first would have to draw less and nobody would die. Then every rule on whether a use stands, by four states of nature and four of
/// what others did: those secure against others' acts may still turn on nature.
pub(super) fn water_hole() -> Check {
    let (mut cases, mut parts, mut only_need) = (0, 0, 0);
    for (flow, draws, least, needs) in (0..=6u32).flat_map(|f| (0..=6u32).flat_map(move |d| (0..=d).flat_map(move |l| (1..=6u32).map(move |n| (f, d, l, n))))) {
        for dies in [false, true] {
            cases += 1;
            let enough = least + needs <= flow;
            let takes_nothing = draws + needs <= flow;
            let model = takes_nothing || (dies && enough);
            if model && !enough {
                return fail("more than there is", (flow, draws, least, needs));
            }
            if enough != model {
                parts += 1;
                if dies || takes_nothing {
                    return fail("where they part", (flow, draws, least, needs, dies));
                }
            }
        }
    }
    for rule in 0..65536u32 {
        cases += 1;
        let holds = |nature: u32, others: u32| rule >> (nature * 4 + others) & 1 == 1;
        let secure = (0..4).all(|n| (0..4).all(|a| holds(n, a) == holds(n, 0)));
        only_need += u32::from(secure && (0..4).any(|n| holds(n, 0) != holds(0, 0)));
    }
    if parts == 0 || only_need != 14 {
        return fail("nature alone", (parts, only_need));
    }
    Ok(cases)
}

/// Need that doesn't end (#234). One that needs `need` each round, earns `wage` if it works, and may take from two owners as long as each keeps what it needs itself. Work, its
/// own goods and what it earned come first, and what it has beyond its need pays its debts. Played out for twelve rounds: no owner goes short; whoever can live by its work takes
/// nothing; what is owed is what was taken less what was paid; and any cap on the number of takings leaves it without at a time when somebody has to spare.
pub(super) fn need_without_end() -> Check {
    let (mut cases, mut capped, mut down) = (0, 0, 0);
    for code in 0..13 * 13 * 4 * 3 * 5 * 2 * 4u32 {
        let (a, code) = (code % 13, code / 13);
        let (b, code) = (code % 13, code / 13);
        let (keep, code) = (code % 4, code / 4);
        let (need, code) = (code % 3 + 1, code / 3);
        let (wage, code) = (code % 5, code / 5);
        let (income, cap) = (code % 2, [0, 1, 3, 99][(code / 2) as usize]);
        cases += 1;
        let mut has = [a, b];
        let start = has;
        let (mut own, mut taken, mut paid, mut takings) = (0u32, 0u32, 0u32, 0u32);
        let mut without_though = false;
        for _ in 0..12 {
            has.iter_mut().for_each(|h| *h += income);
            own += wage;
            if own < need {
                let lacks = need - own;
                let spare = (0..2).find(|i| has[*i] >= keep + lacks);
                match spare {
                    Some(i) if takings < cap => {
                        has[i] -= lacks;
                        taken += lacks;
                        takings += 1;
                        own = 0;
                    }
                    Some(_) => {
                        without_though = true;
                        own = 0;
                    }
                    None => own = 0,
                }
            } else {
                own -= need;
                let pays = own.min(taken - paid);
                own -= pays;
                paid += pays;
            }
        }
        if (0..2).any(|i| start[i] >= keep && has[i] < keep) {
            return fail("an owner goes short", (a, b, keep, need, wage, income, cap));
        }
        if has.iter().sum::<u32>() + taken != a + b + 24 * income {
            return fail("what is owed", (a, b, keep, need, wage, income, cap));
        }
        if wage >= need && (taken > 0 || without_though) {
            return fail("one that can work", (a, b, keep, need, wage, income, cap));
        }
        if cap == 99 && without_though {
            return fail("without a cap", (a, b, keep, need, wage, income));
        }
        capped += u32::from(without_though);
        down += u32::from(cap == 99 && income == 0 && taken > 0 && (0..2).all(|i| has[i] < keep + need));
    }
    if capped == 0 || down == 0 {
        return fail("a cap, and an owner brought down", (capped, down));
    }
    Ok(cases)
}

/// The extortionate offer (#235): every loss and price up to twenty, and every bound on the price up to which an offer counts. Asking for more than the loss brings the owner
/// nothing, and an offer up to it is a way out, exactly if the bound is the loss; and then nobody in need pays more than that.
pub(super) fn extortionate_offer() -> Check {
    let mut cases = 0;
    for loss in 0..=20u32 {
        let mut left = vec![];
        for bound in 0..=21u32 {
            cases += 21;
            let counts = |ask: u32| ask <= bound;
            // what the owner gets: the price if the offer counts, and else what a taking owes
            let gets = |ask: u32| if counts(ask) { ask } else { loss };
            if (0..=20).all(|ask| gets(ask) <= loss) && (0..=loss).all(counts) {
                left.push(bound);
            }
        }
        if left != [loss] && loss != 20 {
            return fail("which offers count", (loss, left));
        }
    }
    Ok(cases)
}

/// The exception for hunger dropped (#237): how long somebody lives without the act that is being stopped (`a`), with it (`w`), kept from the thing (`k`), shot (`s`), and with an
/// old wrong of its own left out too (`o`), each up to four rounds. Leaving out the act never protects anybody in more than it would have had, whoever is put back loses
/// nothing, the time that a shot takes counts, and whoever gains nothing by the act is as safe as by the measure before. Leaving out old wrongs too would outlaw somebody.
pub(super) fn hunger_dropped() -> Check {
    let (mut cases, mut apart, mut outlawed) = (0, 0, 0);
    for code in 0..5u32.pow(5) {
        let [a, w, k, s, o] = [1, 5, 25, 125, 625].map(|p| code / p % 5);
        if s > k || k > w || o > a {
            continue;
        }
        cases += 1;
        let loss = |without: u32, left: u32| without.saturating_sub(left);
        if loss(a, k) > a || (a <= k && loss(a, k) != 0) || (s < a) != (loss(a, s) > 0) {
            return fail("put back, or shot", (a, w, k, s));
        }
        if a == w && loss(a, k) != loss(w, k) {
            return fail("one that gains nothing by its act", (a, w, k, s));
        }
        apart += u32::from(loss(a, k) == 0 && loss(w, k) > 0);
        outlawed += u32::from(loss(a, s) > 0 && loss(o, s) == 0);
    }
    if apart == 0 || outlawed == 0 {
        return fail("the starving one, and the outlaw", (apart, outlawed));
    }
    Ok(cases)
}

/// Can need be shown without assuming it (#238)? All 256 rules on who has a loaf, by who was first and which of two needs it. Those that treat both alike and give it to the
/// first where need doesn't tell them apart are four, title and "to whoever needs it" among them; only one of them doesn't look at need.
pub(super) fn need_unproved() -> Check {
    let (mut fit, mut blind) = (vec![], vec![]);
    for rule in 0..256u32 {
        let at = |f: u32, n: u32| rule >> (f * 4 + n) & 1;
        let other = |n: u32| (n >> 1) | (n & 1) << 1;
        let alike = (0..2).all(|f| (0..4).all(|n| at(1 - f, other(n)) == 1 - at(f, n)));
        let first = (0..2).all(|f| [0, 3].iter().all(|n| at(f, *n) == f));
        if alike && first {
            fit.push(rule);
            if (0..2).all(|f| (0..4).all(|n| at(f, n) == at(f, 0))) {
                blind.push(rule);
            }
        }
    }
    let table = |g: &dyn Fn(u32, u32) -> u32| (0..8).fold(0, |t, i| t | g(i / 4, i % 4) << i);
    let title = table(&|f, _| f);
    let need = table(&|f, n| if n >> (1 - f) & 1 == 1 && n >> f & 1 == 0 { 1 - f } else { f });
    if fit.len() != 4 || !fit.contains(&need) || blind != [title] {
        return fail("which rules fit", (fit, blind));
    }
    Ok(256)
}

/// A ground for looking at acts (#239): three robots, each with three. One moves up to three from one to one, and up to four are given back by whoever moved it, out of what comes to
/// it later. The loss is the mover's own exactly if it moves its own goods, or gives back all of it, whether it moves them to itself or to another.
pub(super) fn whoever_moves_a_loss() -> Check {
    let mut cases = 0;
    for code in 0..27 * 4 * 5u32 {
        let [mover, from, to] = [1, 3, 9].map(|p| (code / p % 3) as usize);
        let (k, r) = (code / 27 % 4, code / 108);
        if from == to || r > k {
            continue;
        }
        cases += 1;
        let mut has = [3i32; 3];
        has[from] -= k as i32;
        has[to] += k as i32;
        has[mover] -= r as i32;
        has[from] += r as i32;
        let on_doer = (0..3).all(|x| x == mover || has[x] >= 3);
        if on_doer != (from == mover || r >= k) {
            return fail("whose loss it is", (mover, from, to, k, r));
        }
    }
    Ok(cases)
}

/// Adding up losses over people (#251): up to five dangers that attack or did no wrong, sent or not, against up to three that are threatened, each with a limb or a life at stake. #249 asks
/// of each; the rivals bar what takes more in all than it saves: counting everybody, whoever did no wrong, or whoever did none and wasn't sent.
pub(super) fn adding_up() -> Check {
    let mut cases = 0u64;
    let (mut gang, mut sent_more, mut left) = (0, 0, 0);
    for n in 1..6usize {
        for code in 0..3u32.pow(n as u32) {
            // 0 an attacker, 1 a drone that was sent, 2 a danger by nobody's wrong
            let kinds: Vec<u32> = (0..n as u32).map(|i| code / 3u32.pow(i) % 3).collect();
            let count = |of: &[u32]| kinds.iter().filter(|k| of.contains(k)).count();
            for saved in 1..4usize {
                cases += 1;
                // all are needed, each threatens the like of what stopping it takes, and nothing milder does: #249 permits it
                let sums = [count(&[0, 1, 2]) <= saved, count(&[1, 2]) <= saved, count(&[2]) <= saved];
                if (sums[0] && !sums[1]) || (sums[1] && !sums[2]) {
                    return fail("each rival is milder than the one before", (kinds, saved));
                }
                gang += u32::from(!sums[0] && count(&[0]) == n);
                sent_more += u32::from(!sums[1] && count(&[2]) == 0);
                left += u32::from(!sums[2]);
            }
        }
    }
    // one that is threatened again and again, by one or two at a time
    for code in 0..243u32 {
        let waves: Vec<u32> = (0..5).map(|i| code / 3u32.pow(i) % 3).collect();
        cases += 1;
        let total: u32 = waves.iter().sum();
        let forgets = waves.iter().all(|w| *w <= 1);
        let remembers = total <= 1;
        // forgetting, the same number passes in one order of coming and not in another; remembering, nobody is saved twice
        if (total == 2 && forgets == waves.contains(&2)) || (total >= 2 && remembers) {
            return fail("now or ever", waves);
        }
    }
    if (gang, sent_more, left) != (9, 71, 245) {
        return fail("what the sums cost", (cases, gang, sent_more, left));
    }
    Ok(cases)
}

/// Worse off than if you had never come (#264). Up to four came one after another and each took one or two of what nobody had; then a stranger comes, who dies without one.
/// Is there one of them without whom it would have had something? And if several are asked at once?
pub(super) fn if_you_had_never_come() -> Check {
    let (mut cases, mut nobody, mut one, mut together) = (0u64, 0, 0, 0);
    for n in 1..=4u32 {
        for wants in 0..1u32 << n {
            for things in 1..=8u32 {
                let left = |there: u32| (0..n).filter(|i| there >> i & 1 == 1).fold(things, |l, i| l.saturating_sub(1 + (wants >> i & 1)));
                let all = (1 << n) - 1;
                cases += 1;
                if left(all) > 0 {
                    continue;
                }
                // sets without whom something would be left, least ones only
                let blame: Vec<u32> = (1..=all).filter(|s| left(all & !s) > 0).collect();
                let least = blame.iter().map(|s| s.count_ones()).min().unwrap();
                if least == 1 { one += 1 } else { nobody += 1 }
                // whoever is alone can always be told so, and all together always can
                if !blame.contains(&all) || (n == 1 && least != 1) {
                    return fail("somebody took it", (n, wants, things));
                }
                together += u32::from(blame.iter().filter(|s| s.count_ones() == least).count() > 1);
            }
        }
    }
    // one thing, everybody wanting one: one that came is to blame only if no other came
    for n in 1..=6u32 {
        cases += 1;
        let blamed = (0..n).filter(|i| (0..n).filter(|j| j != i).count() == 0).count();
        if (blamed == 1) != (n == 1) {
            return fail("only alone", n);
        }
    }
    if nobody == 0 || one == 0 || together == 0 {
        return fail("never come", (nobody, one, together));
    }
    Ok(cases)
}

/// What a loss is told from (#268). Up to four would each draw something from one well. Whoever is served last: is it worse off than if the others had never come? And which rules that treat two alike settle
/// who has to give way: by who can say so, by what each stands to lose, by who drew there before, or by the last two together?
pub(super) fn told_from_what() -> Check {
    let mut cases = 0u64;
    for well in 1..=8u32 {
        for n in 2..=4u32 {
            for code in 0..well.pow(n) {
                let draws: Vec<u32> = (0..n).map(|i| code / well.pow(i) % well + 1).collect();
                let all: u32 = draws.iter().sum();
                cases += 1;
                let worse = draws.iter().filter(|x| well.saturating_sub(all - **x) < **x).count() as u32;
                // everybody can say it, or nobody can
                if worse != if all > well { n } else { 0 } {
                    return fail("worse off than if they had never come", (well, draws));
                }
            }
        }
    }
    // what is known of two in a conflict: (what each stands to lose, 0 to 2; whether the first had it before). Both can say "but for you"
    let conflicts: Vec<(u32, u32, u32)> = (0..18).map(|c| (c % 3, c / 3 % 3, c / 9)).collect();
    // a rule reads some of it, and for each thing it can read it picks the first or the second, or nobody
    let mut settle = vec![];
    for (stakes, before) in [(false, false), (true, false), (false, true), (true, true)] {
        let read = |(x, y, b): (u32, u32, u32)| (if stakes { (x, y) } else { (0, 0) }, if before { b } else { 0 });
        let swapped = |(x, y, b): (u32, u32, u32)| read((y, x, 1 - b));
        // treated alike, what it says of a case is the opposite of what it says of the case swapped: so one free choice for each such pair, and none where the two look the same
        let mut pairs = std::collections::BTreeSet::new();
        let mut stuck = 0;
        for c in &conflicts {
            cases += 1;
            let (k, l) = (read(*c), swapped(*c));
            if k == l {
                stuck += 1;
            }
            pairs.insert(k.min(l));
        }
        settle.push(if stuck > 0 { (stuck, 0u32) } else { (0, 1 << pairs.len()) });
    }
    // by who can say it: no case is settled. By what is at stake: not the six where it is alike. By who was there: two rules, the first or the newcomer. By both: 512, that all come back to who was there where the stakes are alike
    if settle != [(18, 0), (6, 0), (0, 2), (0, 512)] {
        return fail("what settles a conflict", settle);
    }
    Ok(cases)
}

/// Need first, then title, beside title (#269). Two want one thing, and what each stands to lose comes in two, three or four grades: every rule that says for each pair whether the first keeps the thing.
/// How many don't turn on the grades; how many never hold more to lose against one and let the first keep it where both would lose alike; and how many of those never send three round in a ring?
pub(super) fn need_then_title() -> Check {
    let mut cases = 0u64;
    let mut found = vec![];
    for n in 2..=4usize {
        let (mut blind, mut fair, mut straight) = (0, 0, 0);
        for rule in 0..1u32 << (n * n) {
            cases += 1;
            let keeps = |x: usize, y: usize| rule >> (x * n + y) & 1 == 1;
            // somewhere the verdict turns though only one of the two came to stand to lose something else
            let turns = (0..n).any(|x| (0..n).any(|y| (0..n).any(|z| keeps(x, y) != keeps(x, z) || keeps(y, x) != keeps(z, x))));
            if !turns {
                blind += 1;
            }
            let more = (1..n).all(|x| (0..n).all(|y| (!keeps(x - 1, y) || keeps(x, y)) && (!keeps(y, x) || keeps(y, x - 1))));
            if !more || !(0..n).all(|x| keeps(x, x)) {
                continue;
            }
            fair += 1;
            if (0..n).any(|x| (0..n).any(|y| !keeps(x, y) && y <= x)) {
                return fail("parts from title where the newcomer doesn't lose more", (n, rule));
            }
            // three, one after another: is there always one that goes before both others?
            let ring = (0..n * n * n).any(|c| {
                let s = [c % n, c / n % n, c / n / n];
                let goes = |i: usize, j: usize| if i < j { keeps(s[i], s[j]) } else { !keeps(s[j], s[i]) };
                !(0..3).any(|i| (0..3).all(|j| i == j || goes(i, j)))
            });
            if ring {
                continue;
            }
            straight += 1;
            // what is left is lines between neighbouring grades: a newcomer goes first exactly if a line lies between the two
            let line: Vec<bool> = (1..n).map(|g| !keeps(g - 1, g)).collect();
            if (0..n).any(|x| (0..n).any(|y| keeps(x, y) == (x < y && line[x..y].iter().any(|l| *l)))) {
                return fail("lines", (n, rule));
            }
        }
        found.push((blind, fair, straight));
    }
    // title and its opposite; 2, 5, 14; and one rule for each choice of lines: 2, 4, 8, title being the one without any
    if found != [(2, 2, 2), (2, 5, 4), (2, 14, 8)] {
        return fail("need first", found);
    }
    Ok(cases)
}

/// What need can't end (#273). Two robots, a record of what they do and of who comes to be in want, of up to five entries, and whoever is arguing. Five rules: title (0); a thing nobody has goes to those in want, then
/// title (1); a use yields to one in want (2); the same, but not while its user argues (3); a set time of two entries (4). Which let everyone finish that began to argue, and which look at who argues?
pub(super) fn need_cant_end() -> Check {
    const USE: u8 = 0; // 0, 1: robot 0, 1 uses it; 2, 3: lets go; 4, 5: comes to be in want
    fn allowed(rule: u8, argues: u8, h: &[u8]) -> u8 {
        let (mut holder, mut want, mut since) = (None::<u8>, 0u8, 0);
        let open = |holder: Option<u8>, want: u8, since: i32| -> u8 {
            let start = if rule == 1 && want != 0 { want } else { 3 };
            match holder {
                None => start,
                Some(_) if rule == 4 && since >= 2 => 3,
                Some(z) if want >> (1 - z) & 1 == 1 && want >> z & 1 == 0 && (rule == 2 || (rule == 3 && argues >> z & 1 == 0)) => 1 << (1 - z),
                Some(z) => 1 << z,
            }
        };
        for e in h {
            since += (*e < 4) as i32; // a set time counts what is done
            let who = e % 2;
            match e / 2 {
                USE if open(holder, want, since) >> who & 1 == 1 => {
                    if holder != Some(who) || (rule == 4 && since >= 2) {
                        since = 0;
                    }
                    holder = Some(who);
                }
                1 if holder == Some(who) => holder = None,
                2 => want |= 1 << who,
                _ => {}
            }
        }
        open(holder, want, since + 1)
    }
    let mut cases = 0u64;
    let mut records: Vec<Vec<u8>> = vec![vec![]];
    let mut from = 0;
    for _ in 0..5 {
        let to = records.len();
        for i in from..to {
            for e in 0..6 {
                let mut h = records[i].clone();
                h.push(e);
                records.push(h);
            }
        }
        from = to;
    }
    let (mut finishes, mut blind, mut wants) = ([true; 5], [true; 5], [false; 5]);
    for rule in 0..5u8 {
        for h in &records {
            for argues in 0..4u8 {
                cases += 1;
                blind[rule as usize] &= allowed(rule, argues, h) == allowed(rule, 0, h);
                // wherever somebody that argues rightly began and hasn't let go, the thing is its alone
                for i in 0..h.len() {
                    let x = h[i];
                    if x < 2 && argues >> x & 1 == 1 && allowed(rule, argues, &h[..i]) >> x & 1 == 1 && !h[i + 1..].contains(&(x + 2)) {
                        finishes[rule as usize] &= allowed(rule, argues, h) == 1 << x;
                    }
                }
            }
            let without: Vec<u8> = h.iter().copied().filter(|e| *e < 4).collect();
            wants[rule as usize] |= allowed(rule, 0, h) != allowed(rule, 0, &without);
        }
    }
    // only the first two do both, and the second still looks at want: before anybody has begun
    if finishes != [true, true, false, true, false] || blind != [true, true, true, false, true] || wants != [false, true, true, true, false] {
        return fail("what need can end", (finishes, blind, wants));
    }
    Ok(cases)
}

/// When the want came (#275). One thing and two robots. A rule says who may take what nobody has, by who is in want, and whether a user keeps it, by who is in want: 4096 rules, each on every record of up to four
/// entries (uses, letting go, coming to be in want). Of those that let whoever began finish and leave the thing to all while nobody is in want, how many don't care whether the want came before or after the taking?
pub(super) fn when_want_came() -> Check {
    // events: 0, 1 robot uses; 2, 3 lets go; 4, 5 comes to be in want. A state: who has it (2: nobody), who is in want
    type State = (u8, u8);
    fn may(open: u32, keep: u8, (has, want): State) -> u8 {
        if has == 2 {
            return (open >> (2 * want) & 3) as u8;
        }
        let own = want >> has & 1;
        let other = want >> (1 - has) & 1;
        if keep >> (2 * own + other) & 1 == 1 { 1 << has } else { 1 << (1 - has) }
    }
    fn step(open: u32, keep: u8, (has, want): State, e: u8) -> State {
        let who = e % 2;
        match e / 2 {
            0 if may(open, keep, (has, want)) >> who & 1 == 1 => (who, want),
            1 if has == who => (2, want),
            2 => (has, want | 1 << who),
            _ => (has, want),
        }
    }
    let mut records: Vec<Vec<u8>> = vec![vec![]];
    let mut from = 0;
    for _ in 0..4 {
        let to = records.len();
        for i in from..to {
            for e in 0..6 {
                let mut h = records[i].clone();
                h.push(e);
                records.push(h);
            }
        }
        from = to;
    }
    let (mut cases, mut finishing, mut same_too, mut shuts) = (0u64, 0, Vec::new(), 0);
    for open in 0..256u32 {
        for keep in 0..16u8 {
            let (mut finishes, mut same) = (true, true);
            for h in &records {
                cases += 1;
                let s = h.iter().fold((2, 0), |s, e| step(open, keep, s, *e));
                finishes &= s.0 == 2 || may(open, keep, s) == 1 << s.0;
                for x in 0..2 {
                    for c in 4..6 {
                        let before = step(open, keep, step(open, keep, s, c), x);
                        let after = step(open, keep, step(open, keep, s, x), c);
                        same &= may(open, keep, before) >> x & 1 == may(open, keep, after) >> x & 1;
                    }
                }
            }
            if finishes && same {
                // want never takes away the leave to begin
                shuts += (0..4u8).any(|w| (0..2).any(|c| may(open, keep, (2, w)) & !may(open, keep, (2, w | 1 << c)) != 0)) as u32;
            }
            if finishes && open & 3 == 3 {
                finishing += 1;
                if same {
                    same_too.push((open, keep));
                }
            }
        }
    }
    // one is left, and it is title
    if finishing != 64 || same_too != [(255, 15)] || shuts != 0 {
        return fail("when the want came", (finishing, same_too, shuts));
    }
    Ok(cases)
}

/// Title from being let finish (#279). A thing two robots may want, and one happening, whatever it is. A rule says who may use the thing, by who has it (either, nobody) and whether the thing has happened: 4096 rules. Letting go leaves it as
/// if it hadn't been used, and a forbidden use changes nothing. Three conditions are put to each rule and each is left out in turn. Then every way three courses may meet three demands, and which of these count.
pub(super) fn let_finish() -> Check {
    let mut cases = 0u64;
    // a state: who has it (2: nobody), and whether it has happened
    let step = |rule: u32, (has, done): (u32, u32), e: u32| match e {
        0 | 1 if rule >> (2 * (2 * has + done) + e) & 1 == 1 => (e, done),
        2 | 3 if has == e - 2 => (2, done),
        4 => (has, 1),
        _ => (has, done),
    };
    let mut left = [0u32; 4];
    for rule in 0u32..4096 {
        let may = |(has, done): (u32, u32)| rule >> (2 * (2 * has + done)) & 3;
        let mut seen = vec![(2, 0)];
        let mut i = 0;
        while i < seen.len() {
            for e in 0..5 {
                cases += 1;
                let s = step(rule, seen[i], e);
                if !seen.contains(&s) {
                    seen.push(s);
                }
            }
            i += 1;
        }
        // a state that is never reached is counted once
        if (0..6).any(|k| !seen.contains(&(k / 2, k % 2)) && may((k / 2, k % 2)) != 0) {
            continue;
        }
        let start = may((2, 0)) == 3;
        let finish = seen.iter().all(|&s| s.0 == 2 || may(s) == 1 << s.0);
        let same = seen.iter().all(|&s| (0..2).all(|x| may(step(rule, step(rule, s, 4), x)) >> x & 1 == may(step(rule, step(rule, s, x), 4)) >> x & 1));
        let title = seen.iter().all(|&s| may(s) == if s.0 == 2 { 3 } else { 1 << s.0 });
        for (n, ok) in [start && finish && same, finish && same, start && same, start && finish].into_iter().enumerate() {
            left[n] += ok as u32;
        }
        if start && finish && same && !title {
            return fail("a rule that isn't title", rule);
        }
    }
    if left[0] != 1 || left[1..].iter().any(|&n| n < 2) {
        return fail("rules left", left);
    }
    for meets in 0u32..512 {
        for counts in 0u32..8 {
            cases += 1;
            let met = |k: u32, d: u32| meets >> (3 * k + d) & 1 == 1;
            let counted: Vec<u32> = (0..3).filter(|d| counts >> d & 1 == 1).collect();
            let free = (0..3).any(|k| counted.iter().all(|&d| met(k, d)));
            let apart = counted.iter().any(|&d| counted.iter().any(|&e| (0..3).all(|k| !(met(k, d) && met(k, e)))));
            if apart && free {
                return fail("two demands met that never are", (meets, counts));
            }
        }
    }
    Ok(cases)
}

/// Want that was foreseen (#280). Three robots, for each of whom want comes in one of three rounds or never, and a rule that closes a thing to whoever takes it while want is coming to another within so many rounds; then every order in which
/// the taker hears of it, takes, tells, and the want comes, judged by what others knew at the taking and by what the taker knew.
pub(super) fn foreseen_want() -> Check {
    let mut cases = 0u64;
    let mut open_to_the_one = 0;
    for when in 0u32..64 {
        let at = |r: u32| when >> (2 * r) & 3; // 0: never
        for ahead in 0..4 {
            cases += 1;
            let coming = |r: u32| at(r) != 0 && at(r) <= ahead;
            let may = |r: u32| (0..3).all(|z| z == r || !coming(z));
            let (some, need) = ((0..3).filter(|&r| may(r)).count(), (0..3).filter(|&r| coming(r)).count());
            // nobody's want coming: open to all; one's: open to that one alone; two or three: to nobody
            if some != [3, 1, 0, 0][need] {
                return fail("who may take", (when, ahead));
            }
            open_to_the_one += (need == 1) as u32;
        }
    }
    let (mut public, mut private) = (Vec::new(), Vec::new());
    for order in 0u32..256 {
        let at = |e: u32| order >> (2 * e) & 3; // 0 hears, 1 takes, 2 tells, 3 the want comes
        if (0..4).any(|e| (0..e).any(|d| at(d) == at(e))) || at(0) > at(2) {
            continue; // nobody tells what it hasn't heard
        }
        cases += 1;
        let seen = (at(1) < at(2), at(1) < at(3), at(2) < at(3)); // all that others see
        public.push((seen, at(1) < at(2)));
        private.push((seen, at(1) < at(0)));
    }
    let apart = |v: &Vec<((bool, bool, bool), bool)>| v.iter().any(|a| v.iter().any(|b| a.0 == b.0 && a.1 != b.1));
    if open_to_the_one == 0 || apart(&public) || !apart(&private) {
        return fail("what a forecast closes", (open_to_the_one, apart(&public), apart(&private)));
    }
    Ok(cases)
}

/// What the moment tells against (#283). First the 4096 rules of #279 for a thing, two robots and one happening, with "going on and beginning get the same verdict" in the place of the condition on the moment.
/// Then every way to judge by grounds: want, that nobody had begun yet, and something that tells for having begun. Which of them let want close a beginning and not a going on?
pub(super) fn going_on() -> Check {
    let mut cases = 0u64;
    let step = |rule: u32, (has, done): (u32, u32), e: u32| match e {
        0 | 1 if rule >> (2 * (2 * has + done) + e) & 1 == 1 => (e, done),
        2 | 3 if has == e - 2 => (2, done),
        4 => (has, 1),
        _ => (has, done),
    };
    let mut left = [0u32; 3];
    for rule in 0u32..4096 {
        let may = |(has, done): (u32, u32)| rule >> (2 * (2 * has + done)) & 3;
        let mut seen = vec![(2, 0)];
        let mut i = 0;
        while i < seen.len() {
            for e in 0..5 {
                cases += 1;
                let s = step(rule, seen[i], e);
                if !seen.contains(&s) {
                    seen.push(s);
                }
            }
            i += 1;
        }
        if (0..6).any(|k| !seen.contains(&(k / 2, k % 2)) && may((k / 2, k % 2)) != 0) {
            continue;
        }
        let start = may((2, 0)) == 3;
        let finish = seen.iter().all(|&s| s.0 == 2 || may(s) == 1 << s.0);
        let going = seen.iter().all(|&s| (0..2).all(|x| may(step(rule, s, 4)) >> x & 1 == may(step(rule, step(rule, s, x), 4)) >> x & 1));
        let title = seen.iter().all(|&s| may(s) == if s.0 == 2 { 3 } else { 1 << s.0 });
        for (n, ok) in [start && finish && going, start && finish, start && going].into_iter().enumerate() {
            left[n] += ok as u32;
        }
        if start && finish && going && !title {
            return fail("a rule that isn't title", rule);
        }
    }
    if left[0] != 1 || left[1..].iter().any(|&n| n < 2) {
        return fail("rules left", left);
    }
    // a rule: which sets of want (1), nobody had begun (2), and one's having begun (4) permit
    let mut parts = [0u32; 4];
    for rule in 0u32..256 {
        let ok = |g: u32| rule >> g & 1 == 1;
        for sees in 0..4u32 {
            cases += 1;
            // what the rule may look at besides want: the moment as a ground against, and having begun as a ground for
            let (new, old) = ((sees & 1) * 2, (sees >> 1) * 4);
            let begin = |want: u32| ok(want | new);
            let go_on = |want: u32| ok(want | old);
            parts[sees as usize] += (begin(0) && go_on(0) && go_on(1) && !begin(1)) as u32;
        }
    }
    if parts[0] != 0 || parts[1..].iter().any(|&n| n == 0) {
        return fail("want before and not after", parts);
    }
    Ok(cases)
}

/// Can something tell for an act (#287)? What may tell for one: what the act saves for the one it touches, that its doer has begun, what somebody gains by it; every choice of the three, on every small loss, saving and gain.
/// Somebody begins on a thing or goes on with it while another is in want; the one in want takes it from its holder; somebody is moved out of a danger.
pub(super) fn for_an_act() -> Check {
    let mut cases = 0u64;
    for code in 0..8u32 {
        let (saved, begun, gain) = (code & 1 == 1, code & 2 == 2, code & 4 == 4);
        let (mut closes, mut ends, mut takes, mut rescued) = (false, false, false, true);
        for (loss, other) in (1..=4u32).flat_map(|l| (0..=4u32).map(move |o| (l, o))) {
            cases += 1;
            let weigh = |against: u32, spared: u32, has_begun: bool, gains: u32| against <= u32::from(saved) * spared + if begun && has_begun { 9 } else { 0 } + u32::from(gain) * gains;
            // want tells against a use, as its defender has it
            closes |= !weigh(loss, 0, false, other);
            ends |= !weigh(loss, 0, true, other);
            takes |= weigh(loss, 0, false, other);
            rescued &= other < loss || weigh(loss, other, false, 0);
        }
        // want ends no use only if to have begun tells for it, and closes a beginning all the same; a holder is safe only if gain doesn't tell
        if !closes || ends == begun || takes != gain || rescued != saved {
            return fail("what tells for an act", (saved, begun, gain, closes, ends, takes, rescued));
        }
    }
    Ok(cases)
}

/// What one could tell (#290). An act uses another's thing, or only its doer's own; what it does to somebody comes about directly, or by way of what nobody has (weather, animals, chance). Its doer saw it coming by itself, was told, would have been told had it asked, or nobody could tell.
/// Three measures of what is owed: whatever came of it; what its doer saw or was told; what it could have found out by asking. And then dangers that are more than one can guard.
pub(super) fn what_one_could_tell() -> Check {
    let mut cases = 0u64;
    let mut faults = [[0u32; 3]; 3];
    for (measure, uses, by_nature, sees) in (0..3 * 2 * 2 * 4u32).map(|c| (c % 3, c / 3 % 2 == 1, c / 6 % 2 == 1, c / 12)) {
        if uses && by_nature {
            continue;
        }
        cases += 1;
        let owes = |sees: u32| match measure {
            0 => true,
            1 => sees < 2,
            _ => uses || !by_nature || sees < 3,
        };
        // it pays not to look, or not to listen
        faults[measure as usize][0] += u32::from(sees < 2 && owes(sees) && !owes(2));
        // somebody's thing is used, and it bears that itself
        faults[measure as usize][1] += u32::from(uses && !owes(sees));
        // an act on one's own that nobody could tell was a wrong is one afterwards
        faults[measure as usize][2] += u32::from(by_nature && sees == 3 && owes(sees));
    }
    if faults != [[0, 0, 1], [6, 2, 0], [0, 0, 0]] {
        return fail("what each measure gets wrong", faults);
    }
    // n dangers, k can be guarded: if what is left unguarded is neglected, whoever chooses is at fault as soon as n > k
    for (n, k) in (1..=6u32).flat_map(|n| (0..=n).map(move |k| (n, k))) {
        cases += 1;
        let clean = (0..1u32 << n).any(|c| c.count_ones() <= k && c.count_ones() == n);
        if clean != (k == n) {
            return fail("more than one can", (n, k));
        }
    }
    Ok(cases)
}

/// Lent reason (#292). A robot argues with parts that serve it for that: some its own, some lent, some to be had in a shop. Step by step it sells one of its own, gives a lent one back, or gets one from the shop, up to five steps. Three rules on giving back and selling:
/// the word given is all that counts; whatever one argues with is one's body; only what nothing else at hand could replace is (#145). Counted: starts from which somebody ends with nothing to argue with, and starts from which a lent part never comes back though something else would do.
pub(super) fn lent_reason() -> Check {
    let (mut cases, mut silenced, mut never_back) = (0u64, [0u32; 3], [0u32; 3]);
    for (rule, own, lent, shop) in (0..3 * 4 * 4 * 4usize).map(|c| (c % 3, c / 3 % 4, c / 12 % 4, c / 48)) {
        if own + lent == 0 {
            continue;
        }
        let (mut seen, mut now) = (std::collections::BTreeSet::from([(own, lent, shop)]), vec![(own, lent, shop)]);
        for _ in 0..5 {
            let mut next = vec![];
            for (o, l, s) in now {
                cases += 1;
                let may = match rule {
                    0 => true,
                    1 => false,
                    _ => o + l + s > 1,
                };
                // whoever gives away what it argues with, and has another only in the shop, gets that one first
                let swap = o + l == 1 && s > 0 && rule == 2;
                let mut to = vec![];
                if s > 0 {
                    to.push((o + 1, l, s - 1));
                }
                if may && o > 0 {
                    to.push(if swap { (o, l, s - 1) } else { (o - 1, l, s) });
                }
                if may && l > 0 {
                    to.push(if swap { (o + 1, l - 1, s - 1) } else { (o, l - 1, s) });
                }
                next.extend(to.into_iter().filter(|x| x.0 + x.1 > 0 || rule < 2).filter(|x| seen.insert(*x)));
                if rule == 2 && may && o + l == 1 && s == 0 {
                    return fail("one part, and leave to give it up", (o, l, s));
                }
            }
            now = next;
        }
        silenced[rule] += u32::from(seen.iter().any(|x| x.0 + x.1 == 0));
        never_back[rule] += u32::from(lent > 0 && own + lent + shop > 1 && !seen.iter().any(|x| x.1 < lent));
    }
    if silenced[1..] != [0, 0] || silenced[0] == 0 || never_back[0] != 0 || never_back[1] == 0 || never_back[2] != 0 {
        return fail("what each rule does", (cases, silenced, never_back));
    }
    Ok(cases)
}

/// The robbed and those a drought struck (#293). An answer says whether somebody in want may take from a stranger: want by a robber that can pay, by one that can't, by a drought. All eight, against four conditions: whoever has the same loss with nobody to make it good is treated alike;
/// a wrong changes nothing for strangers; where somebody can make it good, that one does; a robber doesn't get at strangers by way of its victim.
pub(super) fn the_robbed() -> Check {
    let mut cases = 0u64;
    let (mut left, mut without) = (vec![], [0u32; 4]);
    for code in 0..8u32 {
        cases += 1;
        let (rich, poor, drought) = (code & 1 == 1, code & 2 == 2, code & 4 == 4);
        // three robots: the first may rob the second, which may then take from the third; who ends with less?
        let mut through = false;
        for robber_has in 0..=2u32 {
            cases += 1;
            let may = if robber_has > 0 { rich } else { poor };
            let third = 1 - u32::from(may);
            through |= third == 0;
        }
        let meets = [poor == drought, !rich && !poor, !rich, !through];
        if meets.iter().all(|m| *m) {
            left.push(code);
        }
        for (i, w) in without.iter_mut().enumerate() {
            *w += u32::from(meets.iter().enumerate().all(|(j, m)| i == j || *m));
        }
    }
    if (cases, &left[..], without) != (32, &[0][..], [2, 1, 1, 1]) {
        return fail("what is left", (cases, left, without));
    }
    Ok(cases)
}

/// Title by dates (#294): each thing is a new thing at every date, and at a date whoever is in want comes first. Periods of one to twelve rounds, acts of one to twelve begun at any round of the first period, somebody in want or not at the date.
/// An act is cut off exactly if it runs over a date at which another is in want; so with no date at all it is title, and no period is safe for every act.
pub(super) fn by_dates() -> Check {
    let (mut cases, mut cut) = (0u64, [0u32; 12]);
    for (p, len, start, want) in (0..12 * 12 * 12 * 2u32).map(|c| (1 + c % 12, 1 + c / 12 % 12, c / 144 % 12, c / 1728 == 1)) {
        if start >= p {
            continue;
        }
        cases += 1;
        let stopped = (start + 1..start + len).any(|t| t % p == 0 && want);
        if stopped != (want && start + len > p) {
            return fail("cut off at a date", (p, len, start, want));
        }
        cut[(p - 1) as usize] += u32::from(stopped);
        // however long the period, an act longer than it never gets through where there is want
        if want && len > p && !stopped {
            return fail("longer than its period", (p, len, start));
        }
    }
    if cut.iter().any(|c| *c == 0) || cases != 1872 {
        return fail("a safe period", (cases, cut));
    }
    Ok(cases)
}

/// Who may lose by a wrong (#295). First: three robots with a thing each; one acts, and afterwards the things may be anybody's. If no claim ends by another's act, whoever lost is the doer, and nobody else got anything but from the doer; if only the doer gains nothing, others lose.
/// Then all 32 rules on want: want of one's own making, by an agreed robbery, by a robber that can pay or can't, by a drought; does it open a stranger's bread? What do four conditions leave, and which are needed?
pub(super) fn who_may_lose() -> Check {
    let mut cases = 0u64;
    let (mut by_own, mut doer_only, mut hurt) = (0u32, 0u32, 0u32);
    let owners = |c: u32| [c % 3, c / 3 % 3, c / 9 % 3];
    for (before, after, doer) in (0..27 * 27 * 3u32).map(|c| (owners(c % 27), owners(c / 27 % 27), c / 729)) {
        cases += 1;
        let changed: Vec<usize> = (0..3).filter(|t| before[*t] != after[*t]).collect();
        if changed.iter().all(|t| before[*t] == doer) {
            by_own += 1;
        }
        if changed.iter().all(|t| after[*t] != doer) {
            doer_only += 1;
            hurt += u32::from(changed.iter().any(|t| before[*t] != doer));
        }
    }
    let mut left = [0u32; 5];
    let mut rules = vec![];
    for code in 0..32u32 {
        cases += 1;
        let [own, agreed, rich, poor, drought] = [0, 1, 2, 3, 4].map(|i| code >> i & 1 == 1);
        if own || agreed {
            continue;
        }
        let by_another = !rich && !poor;
        let alike = poor == drought;
        let seen = agreed == poor;
        left[0] += 1;
        left[1] += u32::from(by_another);
        left[2] += u32::from(by_another && alike);
        left[3] += u32::from(seen);
        left[4] += u32::from(seen && alike && !rich);
        if by_another {
            rules.push(code);
        }
    }
    if (by_own, doer_only, hurt, left, &rules[..]) != (375, 1029, 654, [8, 2, 1, 4, 1], &[0, 16][..]) {
        return fail("who loses", (cases, by_own, doer_only, hurt, left, rules));
    }
    Ok(cases)
}

/// Small losses, over and over (#296). Two to four robots; each comes into danger from the others, none of whom does wrong, up to three times. Each time every other one may be made to lose a little (1 to 3) to save the one in danger much (1 to 8), as #249 has it: no one more than is saved.
/// Who has lost more in the end than it was saved? Would all have gained by adding up (#251)? And if every loss is paid by whoever is saved, does anybody but that one ever end with less?
pub(super) fn over_and_over() -> Check {
    let (mut cases, mut all_worse, mut barred_against_some) = (0u64, 0u32, 0u32);
    for (n, code, small, much) in (2..=4u32).flat_map(|n| (1..4u32.pow(n)).flat_map(move |c| (1..=3u32).flat_map(move |s| (s..=8).map(move |b| (n, c, s, b))))) {
        cases += 1;
        let turns: Vec<u32> = (0..n).map(|i| code / 4u32.pow(i) % 4).collect();
        let all: u32 = turns.iter().sum();
        // each time, what the others lose together against what is saved
        let adds_up = (n - 1) * small <= much;
        let ends = |i: usize| (turns[i] * much) as i64 - ((all - turns[i]) * small) as i64;
        let worse = (0..n as usize).filter(|i| ends(*i) < 0).count() as u32;
        if worse == n {
            all_worse += 1;
            // then a rule that adds up would have barred every one of these acts,
            if adds_up {
                return fail("all worse off, though each act saved more than it cost", (turns, small, much));
            }
        }
        if !adds_up && worse < n {
            barred_against_some += 1;
        }
        // paid: the one saved pays each other one its loss, and does it only if it still gains
        for i in 0..n as usize {
            let gains = much as i64 - ((n - 1) * small) as i64;
            if (gains >= 0) != adds_up {
                return fail("paid, and not the sum", (i, small, much));
            }
        }
    }
    if (cases, all_worse, barred_against_some) != (6993, 799, 2639) {
        return fail("counts", (cases, all_worse, barred_against_some));
    }
    Ok(cases)
}
