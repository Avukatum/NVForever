//! Bounded rotating transparent diagnostics. Pure planning, no render state changes.
use std::ops::Range;

// Split unusually long same-pipeline runs too, without splitting any actual draw batch.
const MAX_CALLS_PER_RUN: usize = 16;
const DETAIL_RUNS: usize = 11;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub start: usize,
    pub end: usize,
    pub calls: usize,
    pub instances: usize,
}

// The callback returns the same pipeline/draw key and batch_range.len() used by
// SortedRenderPhase::render_range. Empty items are skipped; a nonempty batch is
// traversed once, even if it extends beyond the end of the item array.
pub(crate) fn runs<K: Eq>(
    len: usize,
    mut item: impl FnMut(usize) -> (K, usize),
) -> Vec<Run> {
    let mut out = Vec::new();
    let mut index = 0;
    while index < len {
        let (key, batch) = item(index);
        if batch == 0 {
            index += 1;
            continue;
        }
        let start = index;
        let mut calls = 0;
        let mut instances = 0usize;
        while index < len {
            let (next_key, batch) = item(index);
            if batch == 0 {
                index += 1;
                continue;
            }
            if next_key != key || calls == MAX_CALLS_PER_RUN {
                break;
            }
            calls += 1;
            instances = instances.saturating_add(batch);
            index = index.saturating_add(batch).min(len);
        }
        out.push(Run { start, end: index, calls, instances });
    }
    out
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Window {
    pub runs: Range<usize>,
    pub detailed: bool,
}

// Every nonempty run is in exactly one span every frame. Up to eleven individual
// runs plus at most two coarse spans: no increase over E011's thirteen spans.
pub(crate) fn windows(count: usize, cursor: &mut usize) -> Vec<Window> {
    if count == 0 {
        *cursor = 0;
        return Vec::new();
    }
    let start = if *cursor < count { *cursor } else { 0 };
    let end = start.saturating_add(DETAIL_RUNS).min(count);
    *cursor = if end == count { 0 } else { end };
    let mut out = Vec::with_capacity(DETAIL_RUNS + 2);
    if start > 0 {
        out.push(Window { runs: 0..start, detailed: false });
    }
    for i in start..end {
        out.push(Window { runs: i..i + 1, detailed: true });
    }
    if end < count {
        out.push(Window { runs: end..count, detailed: false });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_match_sorted_phase_batch_iteration() {
        let items = [(0, 0), (1, 3), (9, 0), (9, 0), (1, 1),
                     (2, 1), (2, 0), (2, 5)];
        let r = runs(items.len(), |i| items[i]);
        assert_eq!(r, [
            Run { start: 1, end: 5, calls: 2, instances: 4 },
            Run { start: 5, end: 8, calls: 2, instances: 6 },
        ]);
        assert_eq!(runs(3, |_| (0, 0)), []);
    }

    #[test]
    fn long_same_pipeline_is_subdivided_only_at_draw_boundaries() {
        let r = runs(67, |_| (0, 2));
        assert_eq!(r.iter().map(|x| x.calls).collect::<Vec<_>>(), [16, 16, 2]);
        assert_eq!(r.iter().map(|x| (x.start, x.end)).collect::<Vec<_>>(),
                   [(0, 32), (32, 64), (64, 67)]);
    }

    #[test]
    fn every_run_is_covered_each_frame_and_detailed_over_a_cycle() {
        let count = 103;
        let mut cursor = 0;
        let mut seen = vec![0; count];
        loop {
            let spans = windows(count, &mut cursor);
            assert!(spans.len() <= 13);
            let mut end = 0;
            for span in spans {
                assert_eq!(span.runs.start, end);
                end = span.runs.end;
                if span.detailed {
                    assert_eq!(span.runs.len(), 1);
                    seen[span.runs.start] += 1;
                }
            }
            assert_eq!(end, count);
            if cursor == 0 { break; }
        }
        assert!(seen.iter().all(|n| *n == 1));
    }

    #[test]
    fn small_and_changed_phase_reset_cursor() {
        let mut cursor = 99;
        let spans = windows(3, &mut cursor);
        assert_eq!(spans.len(), 3);
        assert!(spans.iter().all(|s| s.detailed));
        assert_eq!(cursor, 0);
        assert!(windows(0, &mut cursor).is_empty());
    }
}
