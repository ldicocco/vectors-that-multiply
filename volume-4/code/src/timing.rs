//! The stopwatch of Appendix B.

use std::fmt;
use std::hint::black_box;
use std::time::Instant;

/// Do the arguments of the program ask for times?
pub fn wanted() -> bool {
    std::env::args().skip(1).any(|argument| argument == "times")
}

/// The time for one item, in nanoseconds.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub fastest: f64,
    pub median: f64,
    pub slowest: f64,
}

impl fmt::Display for Timing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            fastest,
            median,
            slowest,
        } = self;
        write!(f, "{median:9.2} ns   ({fastest:.2} to {slowest:.2})")
    }
}

/// Runs `work`, which handles `items` things, and returns the time for one of them.
///
/// It takes 21 samples of a few milliseconds each, after one that is thrown away.
pub fn measure<R>(items: usize, mut work: impl FnMut() -> R) -> Timing {
    let mut batch = |calls: u32| {
        let start = Instant::now();
        for _ in 0..calls {
            black_box(work());
        }
        start.elapsed().as_secs_f64()
    };
    // Enough calls for about five milliseconds. This run is the warm-up, too.
    let calls = (0.005 / (batch(10) / 10.0).max(1e-9)).ceil().min(1e7) as u32;
    let per_item = 1e9 / f64::from(calls) / items as f64;
    let mut times: Vec<f64> = (0..21).map(|_| batch(calls) * per_item).collect();
    times.sort_by(f64::total_cmp);
    Timing {
        fastest: times[0],
        median: times[times.len() / 2],
        slowest: times[times.len() - 1],
    }
}
