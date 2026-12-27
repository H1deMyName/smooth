//! Pure stopwatch state helpers: lap splits, ring progress, and time formatting.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lap {
    pub total_ms: u64,
    pub split_ms: u64,
}

/// Records a lap at `elapsed_ms`, computing the split from the previous lap.
pub fn record_lap(laps: &mut Vec<Lap>, elapsed_ms: u64) -> Lap {
    let prev = laps.last().map_or(0, |l| l.total_ms);
    let lap = Lap { total_ms: elapsed_ms, split_ms: elapsed_ms.saturating_sub(prev) };
    laps.push(lap);
    lap
}

/// Ring progress cycling from `0.0` to `1.0` each minute.
pub fn ring_progress(elapsed_ms: u64) -> f32 {
    let secs = (elapsed_ms / 1000) % 60;
    if elapsed_ms > 0 && secs == 0 {
        1.0
    } else {
        secs as f32 / 60.0
    }
}

/// Formats milliseconds with tenths for lap rows: `0:12.4`, `1:05.8`, `1:02:03.4`.
pub fn format_tenths(ms: u64) -> String {
    let tenths = (ms / 100) % 10;
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}.{tenths}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}.{tenths}", s / 60, s % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laps_track_total_and_split() {
        let mut laps = vec![];
        let a = record_lap(&mut laps, 12_400);
        assert_eq!(a, Lap { total_ms: 12_400, split_ms: 12_400 });
        let b = record_lap(&mut laps, 27_900);
        assert_eq!(b, Lap { total_ms: 27_900, split_ms: 15_500 });
        let c = record_lap(&mut laps, 27_900);
        assert_eq!(c, Lap { total_ms: 27_900, split_ms: 0 });
    }

    #[test]
    fn formats_tenths_and_ring() {
        assert_eq!(format_tenths(0), "0:00.0");
        assert_eq!(format_tenths(12_450), "0:12.4");
        assert_eq!(format_tenths(65_890), "1:05.8");
        assert_eq!(format_tenths(3_723_400), "1:02:03.4");
        assert_eq!(ring_progress(0), 0.0);
        assert!((ring_progress(30_000) - 0.5).abs() < 1e-6);
        assert_eq!(ring_progress(60_000), 1.0);
        assert!((ring_progress(75_000) - 0.25).abs() < 1e-6);
    }
}
