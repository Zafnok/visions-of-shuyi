use std::collections::BTreeMap;

use super::*;

/// At 95% the interval is the engine's, which the report prints (0532).
#[test]
fn the_95_percent_interval_is_the_engines() {
    for count in 0..=120 {
        for successes in 0..=count {
            assert_eq!(
                interval(successes, count, Z_SQUARED_95),
                Band::interval(successes, count),
                "{successes}/{count}"
            );
        }
    }
    // So many tries that no whole percent passes: the share's own, both
    // ends, as the engine's.
    for (successes, count) in [(505_000, 1_000_000), (2_507_000, 5_000_000)] {
        let own = interval(successes, count, Z_SQUARED_95);
        assert_eq!(own, Band::interval(successes, count));
        assert_eq!(own, Some((50, 50)));
    }
}

/// The 99% interval is wider than the 95% one, and holds it.
#[test]
fn the_99_percent_interval_is_wider() {
    for (s, n) in [(4, 20), (10, 40), (26, 100), (50, 100)] {
        let (low, high) = interval(s, n, Z_SQUARED_99).unwrap();
        let (low95, high95) = interval(s, n, Z_SQUARED_95).unwrap();
        assert!(low < low95 && high > high95, "{s}/{n}");
    }
    assert_eq!(interval(4, 20, Z_SQUARED_99), Some((7, 48)));
}

/// Sure only when the interval is wholly inside or wholly outside the
/// band: an interval touching an edge, from either side, isn't.
#[test]
fn an_interval_touching_the_bands_edge_is_not_sure() {
    let band = |min, max| Band { min, max };
    // 4 of 20: 7–48 at 99%.
    assert_eq!(judge(band(49, 75), 4, 20), Some(Sure::Outside));
    assert_eq!(judge(band(48, 75), 4, 20), None);
    assert_eq!(judge(band(0, 6), 4, 20), Some(Sure::Outside));
    assert_eq!(judge(band(0, 7), 4, 20), None);
    assert_eq!(judge(band(6, 49), 4, 20), Some(Sure::Inside));
    assert_eq!(judge(band(7, 49), 4, 20), None);
    assert_eq!(judge(band(6, 48), 4, 20), None);
    assert_eq!(judge(band(40, 65), 0, 0), None);
}

fn won(seed: u64, won: bool) -> Tried {
    Tried {
        seed,
        outcome: None,
        turns: 1,
        measures: BTreeMap::from([("won".to_owned(), i64::from(won))]),
    }
}

fn rate(entrant: &str, min: u32, max: u32) -> Check {
    let text = format!(
        "Rate(entrant: \"{entrant}\", success: [(measure: \"won\", min: Some(1))], \
         band: (min: {min}, max: {max}))"
    );
    ron::from_str(&text).unwrap()
}

/// Whether try `i` wins: one in `every`.
fn wins_one_in(every: u32) -> impl Fn(u32) -> bool {
    move |i| i % every == 0
}

/// The stop of 100 tries, each won as `wins` says, taken in `order`.
fn stop(band: (u32, u32), wins: &dyn Fn(u32) -> bool, order: &[u32]) -> Option<(u32, Sure)> {
    let checks = [rate("normal", band.0, band.1), rate("casual", 0, 100)];
    let mut stopper = Stopper::new("normal", &checks, 100);
    for &i in order {
        if stopper.wants(i) {
            stopper.add(i, &won(u64::from(i), wins(i)));
        }
    }
    stopper.stopped()
}

/// 0528's kind of miss, 1 win in 10 against a 50–75 band, stops at the
/// first check, outside; a share in the band plays on to the end.
#[test]
fn a_clear_miss_stops_and_a_share_in_the_band_plays_on() {
    let order: Vec<u32> = (0..100).collect();
    assert_eq!(
        stop((50, 75), &wins_one_in(10), &order),
        Some((20, Sure::Outside))
    );
    // 9 in 10 against 50–100: wholly inside at the first check.
    let nine_in_ten = |i: u32| !i.is_multiple_of(10);
    assert_eq!(
        stop((50, 100), &nine_in_ten, &order),
        Some((20, Sure::Inside))
    );
    // 1 in 2 against 70–90: not sure at 20 or 30, sure once the interval
    // narrows below 70.
    let stopped = stop((70, 90), &wins_one_in(2), &order);
    assert!(
        stopped.is_some_and(|(at, sure)| at > 20 && sure == Sure::Outside),
        "{stopped:?}"
    );
    // 1 in 2 against 35–60: never wholly inside or outside before 100.
    assert_eq!(stop((35, 60), &wins_one_in(2), &order), None);
}

/// Tries come in any order on the threads; the stop is the one their seed
/// order gives, and a check waits for every try before it.
#[test]
fn the_stop_is_the_same_whatever_order_the_tries_come_in() {
    let in_order: Vec<u32> = (0..100).collect();
    let reversed: Vec<u32> = (0..100).rev().collect();
    let shuffled: Vec<u32> = (0..100).map(|i| (i * 37) % 100).collect();
    let wins = |i: u32| i.is_multiple_of(3) || i > 60;
    let want = stop((70, 90), &wins, &in_order);
    assert!(want.is_some());
    assert_eq!(stop((70, 90), &wins, &reversed), want);
    assert_eq!(stop((70, 90), &wins, &shuffled), want);
    // Tries 0..19 but one: no check yet.
    let missing: Vec<u32> = (0..100).filter(|&i| i != 7).collect();
    assert_eq!(stop((50, 75), &wins_one_in(10), &missing), None);
}

/// Once stopped, the tries from the stop on aren't wanted, the ones
/// before it are.
#[test]
fn a_stopped_entrant_wants_only_the_tries_before_its_stop() {
    let checks = [rate("normal", 50, 75)];
    let mut stopper = Stopper::new("normal", &checks, 100);
    for i in 0..20 {
        assert!(stopper.wants(i));
        stopper.add(i, &won(u64::from(i), false));
    }
    assert_eq!(stopper.stopped(), Some((20, Sure::Outside)));
    assert!(stopper.wants(19));
    assert!(!stopper.wants(20));
    assert!(!stopper.wants(99));
}

/// The last try is the full run's: no check there, however sure.
#[test]
fn there_is_no_check_at_the_last_try() {
    for runs in [FIRST, FIRST + STEP] {
        let checks = [rate("normal", 50, 75)];
        let mut stopper = Stopper::new("normal", &checks, runs);
        for i in 0..runs {
            stopper.add(i, &won(u64::from(i), false));
        }
        let want = (runs > FIRST).then_some((FIRST, Sure::Outside));
        assert_eq!(stopper.stopped(), want, "{runs}");
    }
}

/// An entrant with no rate check runs every try.
#[test]
fn an_entrant_without_a_band_runs_every_try() {
    let mut stopper = Stopper::new("hardcore", &[rate("normal", 50, 75)], 100);
    for i in 0..100 {
        assert!(stopper.wants(i));
        stopper.add(i, &won(u64::from(i), false));
    }
    assert_eq!(stopper.stopped(), None);
}
