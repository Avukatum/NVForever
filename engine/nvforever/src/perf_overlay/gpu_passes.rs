//! Legacy GPU pass report: conditional per-path means over distinct imported frames.
//! Root spans, nested spans and the frame wall span are separate; never add them together.
//! The existing recorder already sums multiple occurrences of the same path in a frame.

use std::collections::{BTreeMap, BTreeSet};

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

// Keep dynamic view identifiers within one import. Persist only bounded
// role aggregates. Frame wall and nested Mask remain independent.
#[derive(Default)]
struct ViewPairs {
    both: Stats,
    depth_only: usize,
    opaque_only: usize,
    late: Stats,
    no_depth: Stats,
}

#[derive(Default)]
pub(super) struct PassWindow {
    imported: usize,
    views: BTreeMap<String, ViewPairs>,
    missing_view_imports: usize,
    lag: Stats,
    root_sum: Stats,
    wall: Stats,
    rejected_wall: Stats,
    rejected_pairs: u64,
    roots: BTreeMap<String, Stats>,
    nested: BTreeMap<String, Stats>,
    depth: BTreeMap<String, Stats>,
    transparent_runs: BTreeMap<String, Stats>,
    transparent_coarse: BTreeMap<String, Stats>,
    transparent_partition: Stats,
    transparent_parent_matched: Stats,
    transparent_total: Stats,
    conversion_total: Stats,
    conversion_parent_matched: Stats,
    conversion_partial: Stats,
    rejected_conversions: usize,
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
        let mut view_pairs = BTreeMap::<(&str, u64), (Option<f64>, Option<f64>)>::new();
        let mut view_present = false;
        let mut root_sum = None;
        let mut transparent_sum = None;
        let mut transparent_parent = None;
        // PERF-008 / LR-003. The recorder sums identical paths for all views
        // in this import. Match parent and children before averaging frames.
        let mut encode = None;
        let mut decode = None;
        let mut partial = None;
        let previous_rejections = self.rejected_pairs;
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
            if let Some(tag) = name.strip_prefix("legacy-view/") {
                let mut fields = tag.split_whitespace();
                let (Some(kind), Some(role), Some(id)) = (fields.next(), fields.next(), fields.next()) else { continue };
                let Ok(view) = id.parse::<u64>() else { continue };
                match kind {
                    "depth" => view_pairs.entry((role, view)).or_default().0 = Some(ms),
                    "opaque" => view_pairs.entry((role, view)).or_default().1 = Some(ms),
                    "late" => self.views.entry(role.to_owned()).or_default().late.add(ms),
                    "no-depth" => self.views.entry(role.to_owned()).or_default().no_depth.add(ms),
                    _ => continue,
                }
                view_present = true;
                continue;
            }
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
            match name {
                "main_transparent_pass_3d" => transparent_parent = Some(ms),
                "main_transparent_pass_3d/legacy_display_encode" => encode = Some(ms),
                "main_transparent_pass_3d/legacy_display_decode" => decode = Some(ms),
                "main_transparent_pass_3d/legacy_partial_encode"
                | "main_transparent_pass_3d/legacy_partial_decode" => {
                    *partial.get_or_insert(0.0) += ms;
                }
                _ => {}
            }
            if name.starts_with("main_transparent_pass_3d/legacy-run ")
                || name.starts_with("main_transparent_pass_3d/legacy-coarse ")
            {
                *transparent_sum.get_or_insert(0.0) += ms;
            }
            // The compact path samples individual batches. They can identify
            // hot entities but never constitute a partition of the parent.
            let group = if name.starts_with("main_transparent_pass_3d/legacy-run ")
                || name.starts_with("main_transparent_pass_3d/legacy-batch ")
            {
                &mut self.transparent_runs
            } else if name.starts_with("main_transparent_pass_3d/legacy-coarse ") {
                &mut self.transparent_coarse
            } else if name.ends_with("/legacy_depth_opaque") || name.ends_with("/legacy_depth_mask") {
                &mut self.depth
            } else if name.contains('/') {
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
        self.missing_view_imports += usize::from(!view_present);
        for ((role, _), (depth, opaque)) in view_pairs {
            let pair = self.views.entry(role.to_owned()).or_default();
            match (depth, opaque) {
                (Some(d), Some(o)) => pair.both.add(d + o),
                (Some(_), None) => pair.depth_only += 1,
                (None, Some(_)) => pair.opaque_only += 1,
                _ => {}
            }
        }
        if let (Some(partition), Some(parent)) = (transparent_sum, transparent_parent) {
            self.transparent_partition.add(partition);
            self.transparent_parent_matched.add(parent);
        }
        if let Some(parent) = transparent_parent {
            self.transparent_total.add(parent);
        }
        if encode.is_some() || decode.is_some() || partial.is_some() {
            // A mixed import with even one budget-limited view cannot provide
            // a complete sum. Never infer conversion cost by subtracting draws.
            let measured = encode.unwrap_or_default() + decode.unwrap_or_default()
                + partial.unwrap_or_default();
            match transparent_parent {
                Some(parent) if self.rejected_pairs == previous_rejections
                    && measured <= parent + 1e-6 =>
                {
                    if partial.is_some() {
                        self.conversion_partial.add(measured);
                    } else if encode.is_some() && decode.is_some() {
                        self.conversion_total.add(measured);
                        self.conversion_parent_matched.add(parent);
                    } else {
                        self.rejected_conversions += 1;
                    }
                }
                _ => self.rejected_conversions += 1,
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

    // Coverage counts only valid imported detailed GPU timings, not planned spans
    // or coarse timings. Indices describe each frame's sorted run sequence:
    // moving views/objects may change its membership even if total count is equal.
    fn transparent_coverage(&self) -> String {
        let mut views = BTreeMap::<(&str, usize), BTreeSet<usize>>::new();
        for path in self.transparent_runs.keys() {
            let Some(label) = path.strip_prefix("main_transparent_pass_3d/legacy-run ") else { continue };
            let mut fields = label.split_whitespace();
            let Some(view) = fields.next().and_then(|v| v.strip_prefix("v=")) else { continue };
            let Some((index, count)) = fields.next().and_then(|r| r.strip_prefix("r=")).and_then(|r| r.split_once("-of-")) else { continue };
            let (Ok(index), Ok(count)) = (index.parse::<usize>(), count.parse::<usize>()) else { continue };
            if index < count {
                views.entry((view, count)).or_default().insert(index);
            }
        }
        if views.is_empty() {
            return "unavailable".into();
        }
        let lines: Vec<_> = views.iter().take(8).map(|((view, count), indices)| {
            format!("v={view} {}/{count} run-indices", indices.len())
        }).collect();
        format!("{} of {} view/count combinations: {}", lines.len(), views.len(), lines.join(", "))
    }

    /// Rank expensive single-call/single-instance runs by their conditional mean,
    /// retaining one entry per main entity and camera. Multi-instance batches cannot identify
    /// individual contributors from a single timing, so do not attribute them.
    pub(super) fn hot_entities(&self) -> Vec<(u64, u64, f64, usize)> {
        let mut candidates: Vec<_> = self.transparent_runs.iter().filter_map(|(name, stats)| {
            let field = |key: &str| name.split_whitespace().find_map(|s| s.strip_prefix(key));
            if field("calls=") != Some("1") || field("instances=") != Some("1") {
                return None;
            }
            let bits = field("main_bits=")?.parse::<u64>().ok()?;
            let view = field("view_bits=")?.parse::<u64>().ok()?;
            let mean = stats.mean()?;
            (mean >= 5.0).then_some((bits, view, mean, stats.n))
        }).collect();
        candidates.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.0.cmp(&b.0)).then_with(|| a.1.cmp(&b.1)).then_with(|| b.3.cmp(&a.3)));
        let mut seen = BTreeSet::new();
        candidates.retain(|(bits, view, _, _)| seen.insert((*bits, *view)));
        candidates.truncate(8);
        candidates
    }

    pub(super) fn report(&self, seconds: f64) -> String {
        let pairs = self.views.iter().map(|(role, p)| {
            let partial = p.depth_only + p.opaque_only;
            let share = 100.0 * partial as f64 / (partial + p.both.n).max(1) as f64;
            format!("{role} paired_depth_plus_opaque={} depth_only={} opaque_only={} incomplete={share:.1}% late_opaque={} without_prepass={}",
                p.both.describe(), p.depth_only, p.opaque_only, p.late.describe(), p.no_depth.describe())
        }).collect::<Vec<_>>().join(", ");
        format!(
            "import_window={seconds:.2}s imported={} root_frames={} record_to_import={} measured_root_sum={} frame_gpu_wall={} rejected_gpu_wall={} rejected_timestamp_pairs={} | roots [{}] | nested (not added) [{}] | LR-004 nested depth [{}] views [{pairs}] imports_without_view={} | LR-003 transparent={} conversion_sum={} matched_transparent={} partial_conversion_sample={} rejected_conversion_frames={} | transparent matched_parent={} partition_sum={} | transparent coverage [{}] | transparent detailed (not added) [{}] | transparent coarse (not added) [{}]",
            self.imported, self.root_sum.n, self.lag.describe(), self.root_sum.describe(),
            self.wall.describe(), self.rejected_wall.describe(), self.rejected_pairs, Self::ranked(&self.roots, 12), Self::ranked(&self.nested, 8), Self::ranked(&self.depth, 4), self.missing_view_imports,
            self.transparent_total.describe(), self.conversion_total.describe(),
            self.conversion_parent_matched.describe(), self.conversion_partial.describe(), self.rejected_conversions,
            self.transparent_parent_matched.describe(), self.transparent_partition.describe(),
            self.transparent_coverage(), Self::ranked(&self.transparent_runs, 32), Self::ranked(&self.transparent_coarse, 8),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARENT: &str = "render/main_transparent_pass_3d/elapsed_gpu";
    const ENCODE: &str = "render/main_transparent_pass_3d/legacy_display_encode/elapsed_gpu";
    const DECODE: &str = "render/main_transparent_pass_3d/legacy_display_decode/elapsed_gpu";

    #[test]
    fn e024_never_pairs_across_views_imports_or_skipped_prepasses() {
        let mut w = PassWindow::default();
        const D: &str = "render/legacy-view/depth outside 12/elapsed_gpu";
        const O: &str = "render/legacy-view/opaque outside 12/elapsed_gpu";
        w.note_frame(180.0, [(D, 20.0), (O, 10.0), ("render/early prepass/elapsed_gpu", 20.0),
            ("render/main_opaque_pass_3d/elapsed_gpu", 10.0), ("render/early prepass/legacy_depth_mask/elapsed_gpu", 8.0)]);
        w.note_frame(180.0, [(D, 21.0), ("render/legacy-view/opaque outside 13/elapsed_gpu", 40.0)]);
        w.note_frame(180.0, [(D, f64::NAN), (O, 40.0), ("render/legacy-view/late reflection 11/elapsed_gpu", 7.0)]);
        w.note_frame(180.0, []);
        let p = &w.views["outside"];
        assert_eq!((p.both.mean(), p.both.n, p.depth_only, p.opaque_only), (Some(30.0), 1, 1, 2));
        assert_eq!(w.views["reflection"].late.mean(), Some(7.0));
        assert_eq!(w.root_sum.mean(), Some(30.0));
        assert_eq!(w.missing_view_imports, 1);
        assert!(w.report(5.0).contains("incomplete=75.0%"));
    }

    #[test]
    fn compact_samples_can_identify_a_single_draw_but_never_fill_partition_or_conversion() {
        let mut w = PassWindow::default();
        w.note_frame(80.0, [
            (PARENT, 34.0),
            ("render/main_transparent_pass_3d/legacy-batch calls=1 instances=1 main_bits=17 view_bits=42 mode=Add family=unlit/elapsed_gpu", 7.0),
            ("render/main_transparent_pass_3d/legacy-batch calls=1 instances=3 main_bits=18 view_bits=42 mode=Linear family=other/elapsed_gpu", 10.0),
        ]);
        assert_eq!(w.hot_entities(), [(17, 42, 7.0, 1)]);
        assert_eq!(w.root_sum.mean(), Some(34.0));
        assert_eq!(w.transparent_partition.mean(), None);
        assert_eq!(w.conversion_total.mean(), None);
        assert_eq!(w.transparent_coverage(), "unavailable");
    }

    #[test]
    fn depth_detail_is_partial_and_never_part_of_the_root_sum() {
        let mut w = PassWindow::default();
        w.note_frame(50.0, [("render/early prepass/elapsed_gpu", 12.0),
            ("render/early prepass/legacy_depth_opaque/elapsed_gpu", 7.0),
            ("render/early prepass/legacy_depth_mask/elapsed_gpu", 3.0)]);
        w.note_frame(50.0, [("render/early prepass/elapsed_gpu", 8.0)]);
        assert_eq!(w.root_sum.mean(), Some(10.0));
        assert_eq!(w.depth["early prepass/legacy_depth_mask"].n, 1);
        assert!(w.report(1.0).contains("legacy_depth_opaque"));
    }

    #[test]
    fn conversions_use_matching_frame_totals_without_adding_children_to_roots() {
        let mut w = PassWindow::default();
        w.note_frame(60.0, [(ENCODE, 2.0), (DECODE, 3.0), (PARENT, 30.0)]);
        w.note_frame(60.0, [(PARENT, 10.0), (DECODE, 1.0), (ENCODE, 0.0)]);
        w.note_frame(60.0, [(PARENT, 5.0)]);
        assert_eq!(w.root_sum.mean(), Some(15.0));
        assert_eq!(w.transparent_total.mean(), Some(15.0));
        assert_eq!(w.conversion_parent_matched.mean(), Some(20.0));
        assert_eq!(w.conversion_total.mean(), Some(3.0));
        assert_eq!(w.conversion_total.n, 2);
        assert_eq!(w.transparent_partition.n, 0);
    }

    #[test]
    fn partial_unpaired_and_rejected_conversions_never_inflate_complete_coverage() {
        let mut w = PassWindow::default();
        w.note_frame(60.0, [
            (PARENT, 30.0), (ENCODE, 1.0), (DECODE, 2.0),
            ("render/main_transparent_pass_3d/legacy_partial_encode/elapsed_gpu", 3.0),
            ("render/main_transparent_pass_3d/legacy_partial_decode/elapsed_gpu", 4.0),
        ]);
        w.note_frame(60.0, [(PARENT, 30.0), (ENCODE, 1.0), (DECODE, f64::NAN)]);
        w.note_frame(60.0, [(ENCODE, 1.0), (DECODE, 1.0)]);
        w.note_frame(60.0, [(PARENT, 1.0), (ENCODE, 1.0), (DECODE, 1.0)]);
        w.note_frame(60.0, [
            (PARENT, 30.0), (ENCODE, 1.0), (DECODE, 1.0),
            ("render/zz:invalid_timestamp_pairs", 1.0),
        ]);
        assert_eq!(w.conversion_partial.mean(), Some(10.0));
        assert_eq!(w.rejected_conversions, 4);
        assert!(w.report(5.0).contains("conversion_sum=unavailable"));
        w.note_frame(60.0, [(PARENT, 30.0), (ENCODE, 0.0), (DECODE, 0.0)]);
        assert_eq!(w.conversion_total.mean(), Some(0.0));
        assert_eq!(w.conversion_total.n, 1);
    }

    #[test]
    fn hot_entities_are_ranked_deduplicated_and_single_instance_only() {
        let mut w = PassWindow::default();
        w.note_frame(200.0, [
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=0-of-5 calls=1 instances=1 main_bits=17 view_bits=42/elapsed_gpu", 60.0),
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=1-of-5 calls=1 instances=1 main_bits=18 view_bits=42/elapsed_gpu", 83.0),
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=2-of-5 calls=1 instances=1 main_bits=17 view_bits=42/elapsed_gpu", 52.0),
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=3-of-5 calls=1 instances=2 main_bits=19 view_bits=42/elapsed_gpu", 90.0),
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=4-of-5 calls=1 instances=1 main_bits=20 view_bits=42/elapsed_gpu", 1.0),
        ]);
        assert_eq!(w.hot_entities(), vec![(18, 42, 83.0, 1), (17, 42, 60.0, 1)]);
    }

    #[test]
    fn hot_entities_cap_and_view_identity() {
        let mut w = PassWindow::default();
        let paths: Vec<_> = (0..12u64).map(|i| format!(
            "render/main_transparent_pass_3d/legacy-run v=5v1 r={i}-of-12 calls=1 instances=1 main_bits={} view_bits={}/elapsed_gpu",
            i / 2 + 1, i % 2 + 10
        )).collect();
        w.note_frame(200.0, paths.iter().enumerate().map(|(i, p)| (p.as_str(), 10.0 + i as f64)).chain([
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=0-of-12 calls=1 instances=1 main_bits=bad view_bits=42/elapsed_gpu", 500.0),
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=0-of-12 calls=1 instances=1 main_bits=99/elapsed_gpu", 500.0),
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=0-of-12 calls=1 instances=1 main_bits=99 view_bits=42/elapsed_gpu", f64::NAN),
        ]));
        let hot = w.hot_entities();
        assert_eq!(hot.len(), 8);
        assert_eq!(hot[0], (6, 11, 21.0, 1));
        assert_eq!(hot[1], (6, 10, 20.0, 1));
        assert_eq!(hot[7], (3, 10, 14.0, 1));
    }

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

    #[test]
    fn transparent_coverage_counts_unique_valid_indices_and_separates_coarse() {
        let mut w = PassWindow::default();
        w.note_frame(200.0, [
            ("render/main_transparent_pass_3d/elapsed_gpu", 150.0),
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=0-of-3 calls=2/elapsed_gpu", 1.0),
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=1-of-3 calls=1/elapsed_gpu", 3.0),
            ("render/main_transparent_pass_3d/legacy-coarse v=5v1 r=2..3-of-3/elapsed_gpu", 146.0),
        ]);
        w.note_frame(200.0, [
            ("render/main_transparent_pass_3d/elapsed_gpu", 150.0),
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=1-of-3 calls=3/elapsed_gpu", 2.0),
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=2-of-3 calls=1/elapsed_gpu", f64::NAN),
        ]);
        assert_eq!(w.root_sum.mean(), Some(150.0));
        assert_eq!(w.transparent_runs.len(), 3);
        assert_eq!(w.transparent_partition.mean(), Some(76.0));
        assert_eq!(w.transparent_parent_matched.mean(), Some(150.0));
        assert_eq!(w.transparent_partition.n, 2);
        assert_eq!(w.transparent_coarse.len(), 1);
        assert!(w.nested.is_empty());
        assert!(w.report(5.0).contains("v=5v1 2/3 run-indices"));
        w.note_frame(200.0, [
            ("render/main_transparent_pass_3d/legacy-run v=5v1 r=2-of-3 calls=1/elapsed_gpu", 146.0),
        ]);
        assert!(w.report(5.0).contains("v=5v1 3/3 run-indices"));
    }
}
