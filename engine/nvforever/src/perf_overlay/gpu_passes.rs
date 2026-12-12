//! Legacy GPU pass report: conditional per-path means over distinct imported frames.
//! Root spans, nested spans and the frame wall span are separate; never add them together.
//! The existing recorder already sums multiple occurrences of the same path in a frame.

use std::collections::BTreeMap;

#[derive(Default)]
struct Stats {
    sum: f64,
    max: f64,
    n: usize,
}

impl Stats {
    fn add(&mut self, value: f64) {
        self.sum += value;
        self.max = self.max.max(value);
        self.n += 1;
    }

    fn mean(&self) -> Option<f64> {
        (self.n != 0).then(|| self.sum / self.n as f64)
    }

    fn describe(&self) -> String {
        self.mean().map_or_else(
            || "unavailable".into(),
            |mean| format!("{mean:.2}ms mean/{:.2}ms max (n={})", self.max, self.n),
        )
    }
}

#[derive(Default)]
pub(super) struct PassWindow {
    imported: usize,
    lag: Stats,
    root_sum: Stats,
    wall: Stats,
    rejected_wall: Stats,
    rejected_pairs: u64,
    roots: BTreeMap<String, Stats>,
    nested: BTreeMap<String, Stats>,
}

impl PassWindow {
    /// One imported frame, unique diagnostic paths. Missing timings are not zeros.
    /// The sum includes only measured root spans of this frame and is not GPU utilisation
    /// or necessarily the complete frame. Independent spans may overlap.
    pub(super) fn note_frame<'a>(
        &mut self,
        lag_ms: f64,
        values: impl IntoIterator<Item = (&'a str, f64)>,
    ) {
        self.imported += 1;
        if lag_ms.is_finite() && lag_ms >= 0.0 {
            self.lag.add(lag_ms);
        }
        let mut root_sum = None;
        for (path, ms) in values {
            if path == "render/zz:invalid_timestamp_pairs" {
                if ms.is_finite() && ms >= 0.0 { self.rejected_pairs = self.rejected_pairs.saturating_add(ms as u64); }
                continue;
            }
            if !ms.is_finite() || ms < 0.0 {
                continue;
            }
            let Some(name) = path.strip_prefix("render/").and_then(|p| p.strip_suffix("/elapsed_gpu")) else {
                continue;
            };
            if name == "zz:rejected_gpu_wall" {
                self.rejected_wall.add(ms);
                continue;
            }
            if name == "zz:frame_gpu_wall" {
                if lag_ms.is_finite() && lag_ms >= 0.0 && ms > lag_ms + (lag_ms * 0.05).max(5.0) {
                    self.rejected_wall.add(ms);
                } else {
                    self.wall.add(ms);
                }
                continue;
            }
            if name.is_empty() || name.starts_with("enc:") || name.starts_with("zz:") {
                continue;
            }
            let group = if name.contains('/') {
                &mut self.nested
            } else {
                *root_sum.get_or_insert(0.0) += ms;
                &mut self.roots
            };
            // Reuse the path's allocation for each subsequent measured frame.
            if let Some(stats) = group.get_mut(name) {
                stats.add(ms);
            } else {
                let mut stats = Stats::default();
                stats.add(ms);
                group.insert(name.to_owned(), stats);
            }
        }
        if let Some(total) = root_sum {
            self.root_sum.add(total);
        }
    }

    /// Compact, bounded output. Sort conditional means descending; ties by path for
    /// deterministic logs. A path's n is its measured frames, not all imported frames.
    fn ranked(group: &BTreeMap<String, Stats>, limit: usize) -> String {
        let mut ranked: Vec<_> = group.iter().collect();
        ranked.sort_by(|(a, x), (b, y)| {
            y.mean().unwrap_or_default().total_cmp(&x.mean().unwrap_or_default()).then_with(|| a.cmp(b))
        });
        if ranked.is_empty() {
            return "unavailable".into();
        }
        let lines: Vec<_> = ranked.iter().take(limit).map(|(name, stats)| format!("{name} {}", stats.describe())).collect();
        format!("{} of {}: {}", lines.len(), ranked.len(), lines.join(", "))
    }

    pub(super) fn report(&self, seconds: f64) -> String {
        format!(
            "import_window={seconds:.2}s imported={} root_frames={} record_to_import={} measured_root_sum={} frame_gpu_wall={} rejected_gpu_wall={} rejected_timestamp_pairs={} | roots [{}] | nested (not added) [{}]",
            self.imported, self.root_sum.n, self.lag.describe(), self.root_sum.describe(),
            self.wall.describe(), self.rejected_wall.describe(), self.rejected_pairs, Self::ranked(&self.roots, 12), Self::ranked(&self.nested, 8),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_are_summed_per_frame_and_children_and_wall_are_separate() {
        let mut w = PassWindow::default();
        w.note_frame(300.0, [
            ("render/opaque/elapsed_gpu", 100.0),
            ("render/opaque/material/elapsed_gpu", 70.0),
            ("render/ui/elapsed_gpu", 10.0),
            ("render/zz:frame_gpu_wall/elapsed_gpu", 120.0),
            ("render/enc:frame/elapsed_gpu", 200.0),
            ("render/zz:gaps/elapsed_gpu", 30.0),
            ("render/opaque/elapsed_cpu", 99.0),
        ]);
        w.note_frame(50.0, [("render/opaque/elapsed_gpu", 80.0)]);
        w.note_frame(60.0, [("render/ui/elapsed_gpu", f64::NAN), ("render/bad/elapsed_gpu", -1.0)]);
        assert_eq!(w.imported, 3);
        assert_eq!(w.root_sum.n, 2);
        assert_eq!(w.root_sum.mean(), Some(95.0));
        assert_eq!(w.roots["opaque"].mean(), Some(90.0));
        assert_eq!(w.roots["ui"].n, 1);
        assert_eq!(w.nested["opaque/material"].mean(), Some(70.0));
        assert_eq!(w.wall.mean(), Some(120.0));
        assert_eq!(w.wall.n, 1);
        assert_eq!(w.roots.len(), 2);
        assert_eq!(w.root_sum.max, 110.0);
    }

    #[test]
    fn impossible_wall_does_not_hide_valid_passes() {
        let mut w = PassWindow::default();
        w.note_frame(450.0, [
            ("render/transparent/elapsed_gpu", 153.0),
            ("render/opaque/elapsed_gpu", 25.0),
            ("render/zz:frame_gpu_wall/elapsed_gpu", 68573.0),
        ]);
        assert_eq!(w.wall.n, 0);
        assert_eq!(w.rejected_wall.n, 1);
        assert_eq!(w.root_sum.mean(), Some(178.0));
    }

    #[test]
    fn no_data_is_unavailable_and_real_zero_is_a_measurement() {
        let mut w = PassWindow::default();
        assert!(w.report(5.0).contains("measured_root_sum=unavailable"));
        w.note_frame(1.0, [("render/empty/elapsed_gpu", 0.0)]);
        assert_eq!(w.root_sum.mean(), Some(0.0));
        assert_eq!(w.root_sum.n, 1);
    }

    #[test]
    fn report_is_ranked_and_bounded() {
        let mut w = PassWindow::default();
        let data: Vec<_> = (0..20).map(|i| (format!("render/pass{i:02}/elapsed_gpu"), f64::from(i))).collect();
        w.note_frame(1.0, data.iter().map(|(p, t)| (p.as_str(), *t)));
        let report = w.report(5.0);
        assert!(report.contains("roots [12 of 20: pass19"));
        assert!(!report.contains("pass00"));
    }
}
