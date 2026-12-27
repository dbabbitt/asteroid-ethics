//! Every horizon, with the promises left out of the state (kernel.md §9.1, open question 014).

use ae_engine::ctx::{Ctx, Norm};
use ae_engine::params::Params;
use ae_engine::search::{hidden_by_forgetting, reach, reach_forgetting, Key};
use ae_engine::state::State;

fn world(options: &str) -> Ctx {
    Ctx::new(Params::parse(&options.split_whitespace().map(String::from).collect::<Vec<_>>()).0)
}

/// Every set of promises between the units that are alive.
fn promises(ctx: &Ctx, s: &State) -> Vec<u128> {
    let mut all = vec![];
    for (holder, bound) in (0..ctx.nu).flat_map(|h| (0..ctx.nu).map(move |b| (h, b))) {
        if holder != bound && s.alive >> holder & 1 == 1 && s.alive >> bound & 1 == 1 {
            all.extend((0..2 * ctx.nc).map(|i| ctx.mask(Norm { holder, bound, kind: i % 2, class: i / 2 })));
        }
    }
    all
}

#[test]
fn nothing_fails_at_any_horizon() {
    for (options, round, states) in [("", 5, 152), ("--nf 3", 10, 5520), ("--slips 1", 5, 520), ("--nf 3 --classes 1 --pledge 1", 10, 10656)] {
        let r = reach_forgetting(&world(options), None);
        assert_eq!((r.closed, r.depth, r.seen.len(), r.fails.len()), (true, round, states, 0), "{options}");
    }
}

/// With two functional units and one class: every state of the search, with every set of promises there could be.
#[test]
fn forgetting_hides_nothing_in_the_smallest_world() {
    let ctx = world("--classes 1");
    let mut states: Vec<Key> = vec![];
    for (s, r) in &reach_forgetting(&ctx, None).seen {
        let all = promises(&ctx, s);
        states.extend((0..1u32 << all.len()).map(|pick| (State { norms: (0..all.len()).filter(|i| pick >> i & 1 == 1).fold(0, |m, i| m | all[i]), ..*s }, *r)));
    }
    assert_eq!(states.len(), 263_552);
    assert_eq!(hidden_by_forgetting(&ctx, &states), 0);
}

/// With more: sets of promises drawn at random, few, half or most of those there could be; and the states that play leads to.
#[test]
fn forgetting_hides_nothing_in_larger_worlds() {
    for (options, tries, rounds) in [("", 100, 3), ("--nf 3", 3, 2), ("--slips 1", 6, 2), ("--pledge 1", 6, 2), ("--prepared on", 20, 2)] {
        let ctx = world(options);
        let mut x = 88172645463325252u64;
        let mut states: Vec<Key> = reach(&ctx, Some(rounds)).seen.into_iter().collect();
        for (s, r) in &reach_forgetting(&ctx, None).seen {
            let all = promises(&ctx, s);
            for j in 0..tries {
                let norms = all.iter().filter(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    x % 6 < [1, 3, 5][j % 3]
                });
                states.push((State { norms: norms.fold(0, |m, n| m | n), ..*s }, *r));
            }
        }
        assert_eq!(hidden_by_forgetting(&ctx, &states), 0, "{options}");
    }
}

/// How strong a D can be and still be stopped, whatever the horizon: two less than its enforcers have together (§9.13). If a killer that shows itself safe is let go, it is the enforcers that are left after a kill.
#[test]
fn the_cut_in_strength_at_every_horizon() {
    let stopped = |options: String| reach_forgetting(&world(&options), None).fails.is_empty();
    for n in [2, 3] {
        for strength in 1..=2 * n {
            assert_eq!(stopped(format!("--nf {n} --classes 1 --strength {strength} --showing off")), strength <= 2 * n - 2, "{n} {strength}");
            assert_eq!(stopped(format!("--nf {n} --classes 1 --strength {strength}")), strength + 4 <= 2 * n, "{n} {strength}, let go");
        }
    }
}
