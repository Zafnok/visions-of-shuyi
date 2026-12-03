//! `--until-sure` (ticket 0537): an entrant stops once its share of
//! successes is clearly inside its band or clearly outside it, judged on
//! its first tries by seed, every [`STEP`] tries from [`FIRST`] on, with a
//! 99% Wilson interval: checking often, a 95% one would stop wrongly too
//! often. The report then judges the tries played, with the engine's 95%
//! interval, as it judges a full run.
//!
//! The stop depends only on the tries before it in seed order, so it is
//! the same on any thread count.

use shuyi_platform::prelude::test::{Band, Check, Condition, Tried};

/// The first check, in tries.
pub const FIRST: u32 = 20;

/// Tries between two checks.
pub const STEP: u32 = 10;

/// z² of a 99% interval, 2.576², in ten-thousandths.
pub const Z_SQUARED_99: u128 = 66_358;

/// z² of a 95% interval, 1.96², in ten-thousandths: the engine's.
#[cfg(test)]
pub const Z_SQUARED_95: u128 = 38_416;

/// Where an entrant's share is, once sure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sure {
    /// Every interval wholly inside its band.
    Inside,
    /// An interval wholly outside its band.
    Outside,
}

impl Sure {
    /// `inside` or `outside`, as the report says it.
    pub fn name(self) -> &'static str {
        match self {
            Sure::Inside => "inside",
            Sure::Outside => "outside",
        }
    }
}

/// The Wilson score interval of `successes` of `count` tries with `z²`
/// (in ten-thousandths), in whole percents, worked out as the engine's
/// `Band::interval` works out its 95% one: the lowest and the highest `k`
/// in `0..=100` with `(100·s − k·n)² · 10 000 ≤ z² · n · k · (100 − k)`.
/// `None` for 0 tries; the share's own percent if no `k` passes.
pub fn interval(successes: u32, count: u32, z_squared: u128) -> Option<(u32, u32)> {
    if count == 0 {
        return None;
    }
    let s = u128::from(successes.min(count));
    let n = u128::from(count);
    let passes = |k: &u32| {
        let k128 = u128::from(*k);
        let off = (100 * s).abs_diff(k128 * n);
        off * off * 10_000 <= z_squared * n * k128 * (100 - k128)
    };
    let own = || u32::try_from(100 * s / n).unwrap_or(100);
    let low = (0..=100).find(passes).unwrap_or_else(own);
    let high = (0..=100).rev().find(passes).unwrap_or_else(own);
    Some((low, high))
}

/// Where the 99% interval of `successes` of `count` lies against `band`:
/// sure only when it is wholly inside or wholly outside it, an interval
/// touching an edge isn't.
pub fn judge(band: Band, successes: u32, count: u32) -> Option<Sure> {
    let (low, high) = interval(successes, count, Z_SQUARED_99)?;
    if high < band.min || low > band.max {
        Some(Sure::Outside)
    } else if low > band.min && high < band.max {
        Some(Sure::Inside)
    } else {
        None
    }
}

/// One entrant's stop: its rate checks, its tries as they come in, and
/// where it stopped.
#[derive(Debug, Clone)]
pub struct Stopper {
    runs: u32,
    /// Each band of the entrant's rate checks, and what a success is.
    rates: Vec<(Band, Vec<Condition>)>,
    /// Whether each try (by index from the first seed) met each rate's
    /// success, once it is in.
    done: Vec<Option<Vec<bool>>>,
    /// The next check, in tries.
    next: u32,
    stopped: Option<(u32, Sure)>,
}

impl Stopper {
    /// The stop of entrant `name` over `runs` tries, by its rate checks
    /// among `checks`. An entrant with none runs every try.
    pub fn new(name: &str, checks: &[Check], runs: u32) -> Self {
        let rates = checks
            .iter()
            .filter_map(|check| match check {
                Check::Rate {
                    entrant,
                    success,
                    band,
                    ..
                } if entrant == name => Some((*band, success.clone())),
                _ => None,
            })
            .collect();
        Stopper {
            runs,
            rates,
            done: vec![None; usize::try_from(runs).unwrap_or(0)],
            next: FIRST,
            stopped: None,
        }
    }

    /// Where it stopped: the tries it keeps, and on which side it was
    /// sure.
    pub fn stopped(&self) -> Option<(u32, Sure)> {
        self.stopped
    }

    /// Whether try `index` (from the first seed) is still to be played.
    pub fn wants(&self, index: u32) -> bool {
        self.stopped.is_none_or(|(at, _)| index < at)
    }

    /// Takes in try `index`, and checks every check now due whose tries
    /// are all in.
    pub fn add(&mut self, index: u32, tried: &Tried) {
        let met = self
            .rates
            .iter()
            .map(|(_, success)| success.iter().all(|c| c.met_by(&tried.measures)))
            .collect();
        if let Some(slot) = usize::try_from(index)
            .ok()
            .and_then(|i| self.done.get_mut(i))
        {
            *slot = Some(met);
        }
        while self.stopped.is_none() && self.next < self.runs && !self.rates.is_empty() {
            let count = usize::try_from(self.next).unwrap_or(usize::MAX);
            let Some(first) = self.done.get(..count) else {
                break;
            };
            let Some(first) = first.iter().map(Option::as_ref).collect::<Option<Vec<_>>>() else {
                break;
            };
            let sure: Option<Vec<Sure>> = self
                .rates
                .iter()
                .enumerate()
                .map(|(i, (band, _))| {
                    let met = first.iter().filter(|m| m.get(i) == Some(&true)).count();
                    judge(*band, u32::try_from(met).unwrap_or(0), self.next)
                })
                .collect();
            if let Some(sure) = sure {
                let side = if sure.contains(&Sure::Outside) {
                    Sure::Outside
                } else {
                    Sure::Inside
                };
                self.stopped = Some((self.next, side));
            } else {
                self.next += STEP;
            }
        }
    }
}

#[cfg(test)]
mod tests;
