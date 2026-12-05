//! Where the scripts' time goes (Nuclear Sunset fork, docs/debug-tools.md): the time each
//! script unit and each part of [`crate::game::Game::tick`] takes itself, without what it calls
//! that is measured too. Off until [`enable`]; then [`take`] gives the totals since the last
//! call, longest first. Diagnostics only: nothing in the game reads them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Instant;

static ON: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Times {
    /// Time of the measured calls inside each open one, seconds.
    inside: Vec<f64>,
    totals: HashMap<usize, Total>,
}

/// What one script or part took.
#[derive(Clone, Debug, Default)]
pub struct Total {
    pub name: String,
    pub seconds: f64,
    pub calls: u32,
    /// The longest single call.
    pub longest: f64,
}

thread_local! {
    static TIMES: RefCell<Times> = RefCell::default();
}

/// Measure from now on, on the thread that runs the scripts.
pub fn enable() {
    ON.store(true, Relaxed);
}

/// Run `f` as the script or part `id` (an address: a unit's or a name's), named by `name`
/// the first time.
#[inline]
pub(crate) fn timed<R>(id: usize, name: impl FnOnce() -> String, f: impl FnOnce() -> R) -> R {
    if !ON.load(Relaxed) {
        return f();
    }
    TIMES.with(|t| t.borrow_mut().inside.push(0.0));
    let began = Instant::now();
    let out = f();
    let took = began.elapsed().as_secs_f64();
    TIMES.with(|t| {
        let mut t = t.borrow_mut();
        let own = took - t.inside.pop().unwrap_or(0.0);
        if let Some(outer) = t.inside.last_mut() {
            *outer += took;
        }
        let total = t.totals.entry(id).or_insert_with(|| Total { name: name(), ..Total::default() });
        total.seconds += own;
        total.calls += 1;
        total.longest = total.longest.max(own);
    });
    out
}

/// [`timed`] for a part of the tick.
#[inline]
pub(crate) fn part<R>(name: &'static str, f: impl FnOnce() -> R) -> R {
    timed(name.as_ptr() as usize, || name.to_string(), f)
}

/// The totals since the last call, longest first.
pub fn take() -> Vec<Total> {
    let mut out: Vec<Total> = TIMES.with(|t| std::mem::take(&mut t.borrow_mut().totals)).into_values().collect();
    out.sort_by(|a, b| b.seconds.total_cmp(&a.seconds));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_keeps_its_own_time_without_the_parts_inside_it() {
        enable();
        let wait = std::time::Duration::from_millis(30);
        part("outer", || part("inner", || std::thread::sleep(wait)));
        let all = take();
        let of = |n: &str| all.iter().find(|t| t.name == n).expect("measured").clone();
        assert!(of("inner").seconds >= 0.03 && of("inner").calls == 1);
        assert!(of("outer").seconds < 0.03, "{all:?}");
    }
}
