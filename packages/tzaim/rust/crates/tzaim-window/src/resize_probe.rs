use std::time::{Duration, Instant};
const SETTLE: Duration = Duration::from_millis(180);
const MAX_SAMPLES: usize = 4096;

#[derive(Debug)]
pub struct Report {
    pub samples: usize,
    pub interval_p95_ms: f64,
    pub interval_max_ms: f64,
    pub update_p95_ms: f64,
    pub update_max_ms: f64,
    pub final_size: [u32; 2],
}
#[derive(Default)]
pub struct Probe {
    last_size: Option<[u32; 2]>,
    last_frame: Option<Instant>,
    last_change: Option<Instant>,
    intervals: Vec<f64>,
    updates: Vec<f64>,
}
fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}
fn stats(xs: &mut [f64]) -> (f64, f64) {
    if xs.is_empty() {
        return (0.0, 0.0);
    }
    xs.sort_unstable_by(f64::total_cmp);
    (xs[(xs.len() * 95).div_ceil(100) - 1], xs[xs.len() - 1])
}
impl Probe {
    pub fn begin(&mut self, size: [u32; 2], now: Instant) -> bool {
        let changed = self.last_size.is_some_and(|old| old != size) && !size.contains(&0);
        if changed {
            if self.last_change.is_none() {
                self.intervals.clear();
                self.updates.clear();
            } else if let Some(last) = self.last_frame
                && self.intervals.len() < MAX_SAMPLES
            {
                self.intervals.push(ms(now.saturating_duration_since(last)));
            }
            self.last_change = Some(now);
        }
        self.last_size = Some(size);
        self.last_frame = Some(now);
        self.last_change
            .is_some_and(|last| now.saturating_duration_since(last) < SETTLE)
    }
    pub fn finish(&mut self, now: Instant, update: Duration) -> Option<Report> {
        let last = self.last_change?;
        if now.saturating_duration_since(last) < SETTLE {
            if self.updates.len() < MAX_SAMPLES {
                self.updates.push(ms(update));
            }
            return None;
        }
        self.last_change = None;
        let (interval_p95_ms, interval_max_ms) = stats(&mut self.intervals);
        let (update_p95_ms, update_max_ms) = stats(&mut self.updates);
        Some(Report {
            samples: self.intervals.len(),
            interval_p95_ms,
            interval_max_ms,
            update_p95_ms,
            update_max_ms,
            final_size: self.last_size.unwrap_or_default(),
        })
    }
    pub fn settle_after(&self) -> Option<Duration> {
        self.last_change
            .map(|last| SETTLE.saturating_sub(last.elapsed()))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_slow_frame_interval_from_cheap_ui_work() {
        let t = Instant::now();
        let mut p = Probe::default();
        assert!(!p.begin([600, 400], t));
        for i in 1..=20 {
            let now = t + Duration::from_millis(i * 50);
            assert!(p.begin([600 + i as u32, 400], now));
            assert!(p.finish(now, Duration::from_millis(2)).is_none());
        }
        let end = t + Duration::from_millis(1200);
        assert!(!p.begin([620, 400], end));
        let report = p.finish(end, Duration::from_millis(2)).unwrap();
        assert_eq!(report.samples, 19);
        assert_eq!(report.interval_p95_ms, 50.0);
        assert_eq!(report.update_p95_ms, 2.0);
        assert_eq!(report.final_size, [620, 400]);
    }
}
