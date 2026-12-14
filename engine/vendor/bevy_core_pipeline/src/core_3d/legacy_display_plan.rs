//! LR-003. Plan maximal runs of compatible attachments, never sort phase items.
//! Shared by the actual draw path and the standalone CPU tests.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    Linear,
    Add,
    Alpha,
    Multiply,
}

impl Mode {
    pub(super) fn can_follow(self, previous: Self, compact: bool) -> bool {
        // UNORM saturates at every draw. E020 FP16 must round-trip via SDR
        // after positive additions before any operation can attenuate them.
        match (previous, self) {
            (Self::Linear, Self::Linear) => true,
            (Self::Linear, _) | (_, Self::Linear) => false,
            (Self::Add, Self::Add) => true,
            (Self::Add, _) | (_, Self::Add) => compact,
            _ => true,
        }
    }
}

pub(super) const TIMED_PAIRS: usize = 8;

#[derive(Default, Debug)]
pub(super) struct Counts {
    pub add: usize,
    pub alpha: usize,
    pub multiply: usize,
    pub reference: usize,
    pub pending: usize,
    pub pairs: usize,
    pub runs: usize,
    pub e020_pairs: usize,
    last: Option<Mode>,
}

impl Counts {
    pub(super) fn push(&mut self, mode: Mode, compact: bool) {
        match mode {
            Mode::Linear => self.reference += 1,
            Mode::Add => self.add += 1,
            Mode::Alpha => self.alpha += 1,
            Mode::Multiply => self.multiply += 1,
        }
        let previous = self.last.replace(mode);
        if !previous.is_some_and(|p| mode.can_follow(p, compact)) {
            self.runs += 1;
            self.pairs += usize::from(mode != Mode::Linear);
        }
        if mode != Mode::Linear && !previous.is_some_and(|p| mode.can_follow(p, false)) {
            self.e020_pairs += 1;
        }
    }

    pub(super) fn passes(&self, compact: bool) -> usize {
        if compact {
            // Conversion is the first draw of each run, except for a final decode.
            self.runs + usize::from(self.last.is_some_and(|m| m != Mode::Linear))
        } else {
            self.runs + 2 * self.pairs
        }
    }

    // PERF-008. Rotate over long phases without claiming a complete timing.
    pub(super) fn timing(&self, pair: usize, frame: usize, detail: bool) -> Option<(&'static str, &'static str)> {
        // Reserve one pair of spans for two real batches on the detail path.
        let budget = TIMED_PAIRS - usize::from(detail);
        if self.pairs <= budget {
            Some(("legacy_display_encode", "legacy_display_decode"))
        } else {
            let start = frame.wrapping_mul(budget) % self.pairs;
            ((pair + self.pairs - start) % self.pairs < budget)
                .then_some(("legacy_partial_encode", "legacy_partial_decode"))
        }
    }
}

// PERF-008. Select whole batches after the regular batch jumps. Never
// change the order, split instanced draws or count a batch twice.
pub(super) fn sampled_batches(frame: usize, len: usize) -> std::ops::Range<usize> {
    let start = frame.wrapping_mul(2) % len.max(1);
    start..(start + 2).min(len)
}

/// Extend the rotating picks to at most two short, homogeneous, adjacent
/// ranges of whole batches. No search outside the sampled part of the list.
pub(super) fn sampled_groups<K: Eq>(
    frame: usize, len: usize, mut key: impl FnMut(usize) -> K,
) -> [std::ops::Range<usize>; 2] {
    let mut next = sampled_batches(frame, len).start;
    std::array::from_fn(|_| {
        let start = next;
        if start < len {
            let first = key(start);
            next += 1;
            while next < len && next - start < 8 && key(next) == first { next += 1; }
        }
        start..next
    })
}

/// Follow SortedRenderPhase::render_range. No copies of empty items or the
/// remaining instances covered by an earlier indirect or instanced command.
pub(super) fn batches(len: usize, mut size: impl FnMut(usize) -> usize) -> impl Iterator<Item = usize> {
    let mut index = 0;
    std::iter::from_fn(move || {
        while index < len {
            let current = index;
            let batch = size(current);
            index = index.saturating_add(batch.max(1));
            if batch != 0 {
                return Some(current);
            }
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::{Counts, Mode::*, TIMED_PAIRS, batches};

    #[test]
    fn mixed_modes_keep_order_and_reference_boundaries() {
        let modes = [Add, Alpha, Multiply, Add, Linear, Linear, Alpha, Add, Linear];
        let mut compact = Counts::default();
        let mut float = Counts::default();
        for m in modes {
            compact.push(m, true);
            float.push(m, false);
        }
        assert_eq!(
            (compact.add, compact.alpha, compact.multiply, compact.reference),
            (3, 2, 1, 3)
        );
        assert_eq!((compact.pairs, compact.passes(true)), (2, 4));
        assert_eq!((float.pairs, float.passes(false)), (5, 17));
        assert_eq!(compact.e020_pairs, float.pairs);
        compact.push(Add, true);
        assert_eq!(compact.passes(true), 6); // last display run needs its own decode
        let lengths = [2, 42, 0, 1, 3, 3, 3, 0, 10];
        assert_eq!(
            batches(lengths.len(), |i| lengths[i]).collect::<Vec<_>>(),
            [0, 3, 4, 8]
        );
        assert_eq!(batches(0, |_| unreachable!()).count(), 0);
    }

    #[test]
    fn every_short_sequence_keeps_every_batch_and_decodes_before_linear() {
        for mask in 0..4096 {
            let mut stats = Counts::default();
            let mut inside = false;
            let mut transitions = 0;
            for shift in 0..6 {
                let mode = [Linear, Add, Alpha, Multiply][(mask >> (2 * shift)) & 3];
                if !inside && mode != Linear {
                    transitions += 1;
                }
                inside = mode != Linear;
                stats.push(mode, true);
            }
            assert_eq!(stats.pairs, transitions);
            assert_eq!(stats.reference + stats.add + stats.alpha + stats.multiply, 6);
            assert!(stats.pairs <= stats.e020_pairs);
        }
    }

    #[test]
    fn batch_samples_share_the_budget_and_rotate_through_odd_and_even_lengths() {
        for len in [0, 1, 2, 7, 8, 9, 203, 242] {
            let stats = Counts { pairs: len, ..Counts::default() };
            let mut seen = vec![false; len];
            for frame in 0..=len / 2 {
                let picks = super::sampled_batches(frame, len);
                let timed = (0..len).filter_map(|pair| stats.timing(pair, frame, true)).collect::<Vec<_>>();
                assert!(2 * timed.len() + picks.len() <= 2 * TIMED_PAIRS);
                assert!(timed.iter().all(|(label, _)| label.contains("partial") == (len >= TIMED_PAIRS)));
                for pick in picks { seen[pick] = true; }
            }
            assert!(seen.iter().all(|&v| v));
        }
    }

    #[test]
    fn e024_groups_preserve_batch_order_and_mode_boundaries() {
        for len in 0..=50 {
            let key = |i: usize| (i / 11, i / 7, i / 13);
            let mut seen = vec![false; len];
            for frame in 0..=len {
                let picks = super::sampled_groups(frame, len, key);
                assert!(picks[0].end <= picks[1].start);
                let mut emitted = Vec::new();
                for i in 0..len {
                    if let Some(window) = picks.iter().find(|r| r.contains(&i)) {
                        assert!(window.len() <= 8);
                        assert_eq!(key(i), key(window.start));
                        seen[i] = true;
                    }
                    emitted.push(i);
                }
                assert_eq!(emitted, (0..len).collect::<Vec<_>>());
            }
            assert!(seen.iter().all(|&v| v));
        }
    }

    #[test]
    fn timed_windows_never_extrapolate_or_exceed_the_budget() {
        let mut stats = Counts::default();
        stats.pairs = 31;
        let mut seen = [false; 31];
        for frame in 0..4 {
            let mut timed = 0;
            for (p, hit) in seen.iter_mut().enumerate() {
                if let Some(labels) = stats.timing(p, frame, false) {
                    assert!(labels.0.contains("partial") && labels.1.contains("partial"));
                    *hit = true;
                    timed += 1;
                }
            }
            assert_eq!(timed, TIMED_PAIRS);
        }
        assert!(seen.iter().all(|v| *v));
    }

    #[test]
    fn srgb_roundtrip_preserves_every_untouched_byte_and_alpha() {
        for byte in 0..=255 {
            let x = byte as f32 / 255.0;
            let linear = if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            };
            let encoded = if linear <= 0.0031308 {
                linear * 12.92
            } else {
                1.055 * linear.powf(1.0 / 2.4) - 0.055
            };
            assert_eq!((encoded * 255.0).round() as i32, byte);
            assert_eq!((x * 255.0).round() as i32, byte);
        }
    }

    #[test]
    fn saturation_precedes_alpha_and_multiply() {
        let q = |v: f32| (v.clamp(0., 1.) * 255.).round() / 255.;
        let add = q(0.9 + 0.8 * 0.5);
        let alpha = q(0.2 * 0.5 + add * 0.5);
        let multiply = q(alpha * (0.5 * 0.6) + alpha * (1. - 0.6));
        assert_eq!(add, 1.);
        assert!((multiply - 0.42).abs() <= 0.5 / 255.);
        assert!(q((0.2 * 0.5 + 1.3 * 0.5) * 0.7) > multiply);
    }
}
