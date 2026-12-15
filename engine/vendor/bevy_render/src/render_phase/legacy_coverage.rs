//! PERF-008. Count issued commands for a sampled opaque/cutout pass. Indirect
//! calls count once, regardless of how many draws survive GPU culling.

#[derive(Default, Debug)]
enum Family {
    Lit,
    ReferenceSettings,
    ReferenceBase,
    ReferenceView,
    ReferenceSurface,
    ReferenceUnknown,
    #[default]
    Other,
}

#[derive(Default, Debug)]
pub struct LegacyDrawCoverage {
    pub lit_commands: u64,
    pub other_commands: u64,
    pub indirect_max_draws: u64,
    pub settings: u64,
    pub base_material: u64,
    pub view: u64,
    pub surface_or_shader: u64,
    pub unknown: u64,
    /// Overlaps the lit/reference totals. By originating geometry.
    pub land: [u64; 5],
    /// Separate LAND for this phase (base in opaque, painted layers in Blend).
    /// Both numbers are issued commands. Zero does not imply zero GPU time.
    pub separate: [u64; 2],
    /// NIF, actor material, special NIF, sky material, unclassified.
    pub surfaces: [u64; 5],
    /// E025 categories: lit, eligible control, settings, view, rejected.
    pub premul_commands: [u64; 5],
    pub premul_instances: [u64; 5],
    pub premul_indirect_max: [u64; 5],
    premul: Option<usize>,
    geometry: Option<usize>,
    family: Family,
}

impl LegacyDrawCoverage {
    pub fn sample_frame(frame: u32) -> bool {
        static INTERVAL: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        let every = *INTERVAL.get_or_init(|| {
            if !std::env::var("NVF_RENDERER").is_ok_and(|v| v == "legacy") { return 0; }
            if std::env::var_os("NVF_LEGACY_COMPARE").is_some() || std::env::var("NVF_LEGACY_HOME_TIMING").is_ok_and(|v| v == "1") { return 60; }
            if std::env::var_os("NVF_PLAY_TEST_PIPELINE_LOG").is_some()
                || std::env::var("NVF_LEGACY_GPU_PASSES").is_ok_and(|v| v == "1") { 120 } else { 0 }
        });
        every != 0 && frame % every == 1
    }

    pub fn reference_commands(&self) -> u64 {
        self.settings + self.base_material + self.view + self.surface_or_shader + self.unknown
    }

    // Classification by final shader definition and the marker written by
    // specialize_legacy_lit. Unlabelled pipelines are not assumed to be NIFs.
    pub(crate) fn select(&mut self, lit: bool, label: Option<&str>) {
        self.premul = label.and_then(|s| s.split_whitespace().find_map(|part| match part {
            "e025-premul:lit" if lit => Some(0),
            "e025-premul:control" => Some(1),
            "e025-premul:settings" => Some(2),
            "e025-premul:view" => Some(3),
            "e025-premul:rejected" => Some(4),
            _ => None,
        }));
        self.geometry = match label.and_then(|s| s.split_whitespace().next()) {
            Some("legacy-terrain") => Some(0),
            Some("legacy-grass") => Some(1),
            Some("legacy-leaves") => Some(2),
            Some("legacy-bark") => Some(3),
            Some("legacy-billboards") => Some(4),
            Some("legacy-land") => Some(if lit { 5 } else { 6 }),
            Some("legacy-nif") => Some(7),
            Some("legacy-actor") => Some(8),
            Some("legacy-special") => Some(9),
            Some("legacy-sky") => Some(10),
            _ => None,
        };
        self.family = if lit {
            Family::Lit
        } else {
            match label.and_then(|s| s.rsplit_once(" legacy-lit-reference:")) {
                Some((_, "settings")) => Family::ReferenceSettings,
                Some((_, "base-material")) => Family::ReferenceBase,
                Some((_, "view")) => Family::ReferenceView,
                Some((_, "surface-or-shader")) => Family::ReferenceSurface,
                Some(_) => Family::ReferenceUnknown,
                None => Family::Other,
            }
        };
    }

    pub(crate) fn count_instances(&mut self, instances: u32) {
        if let Some(i) = self.premul { self.premul_instances[i] += u64::from(instances); }
    }

    pub(crate) fn count(&mut self, indirect_max: u32) {
        let counter = match self.family {
            Family::Lit => &mut self.lit_commands,
            Family::ReferenceSettings => &mut self.settings,
            Family::ReferenceBase => &mut self.base_material,
            Family::ReferenceView => &mut self.view,
            Family::ReferenceSurface => &mut self.surface_or_shader,
            Family::ReferenceUnknown => &mut self.unknown,
            Family::Other => &mut self.other_commands,
        };
        *counter += 1;
        match self.geometry {
            Some(i @ 0..=4) => self.land[i] += 1,
            Some(i @ 5..=6) => self.separate[i - 5] += 1,
            Some(i @ 7..=10) => self.surfaces[i - 7] += 1,
            _ => self.surfaces[4] += 1,
        }
        self.indirect_max_draws += u64::from(indirect_max);
        if let Some(i) = self.premul {
            self.premul_commands[i] += 1;
            self.premul_indirect_max[i] += u64::from(indirect_max);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e025_premul_counts_executed_commands_not_selection() {
        let mut c = LegacyDrawCoverage::default();
        c.select(true, Some("legacy-nif e025-premul:lit"));
        c.count(0);
        c.count_instances(7);
        c.select(false, Some("legacy-nif e025-premul:control legacy-lit-reference:settings"));
        c.count(4);
        c.select(false, Some("legacy-nif e025-premul:rejected"));
        c.select(false, None);
        c.count(0);
        assert_eq!(c.premul_commands, [1, 1, 0, 0, 0]);
        assert_eq!(c.premul_instances, [7, 0, 0, 0, 0]);
        assert_eq!(c.premul_indirect_max, [0, 4, 0, 0, 0]);
    }

    #[test]
    fn e024_separate_land_is_distinct_from_folded_and_skipped_work() {
        let mut sample = LegacyDrawCoverage::default();
        for (lit, label) in [(true, "legacy-land"), (false, "legacy-land legacy-lit-reference:settings"),
            (true, "legacy-terrain"), (false, "legacy-actor legacy-lit-reference:surface-or-shader"),
            (false, "legacy-sky"), (false, "unclassified")] {
            sample.select(lit, Some(label));
            sample.count(0);
        }
        sample.select(true, Some("legacy-land"));
        assert_eq!(sample.separate, [1, 1]);
        assert_eq!(sample.land, [1, 0, 0, 0, 0]);
        assert_eq!(sample.surfaces, [0, 1, 0, 1, 1]);
        assert_eq!((sample.reference_commands(), sample.lit_commands), (2, 2));
    }

    #[test]
    fn classify_only_executed_commands_and_separate_indirect_capacity() {
        let mut sample = LegacyDrawCoverage::default();
        sample.select(false, Some("nif legacy-lit-reference:view"));
        // A skipped item emits no command, and must not contribute.
        sample.select(true, Some("legacy-grass"));
        sample.count(0);
        sample.count(42);
        for reason in ["view", "settings", "base-material", "surface-or-shader", "new"] {
            sample.select(false, Some(&format!("nif legacy-lit-reference:{reason}")));
            sample.count(0);
        }
        sample.select(false, None);
        sample.count(1);
        assert_eq!(sample.lit_commands, 2);
        assert_eq!(sample.land, [0, 2, 0, 0, 0]);
        assert_eq!(sample.reference_commands(), 5);
        assert_eq!(sample.view, 1);
        assert_eq!(sample.settings, 1);
        assert_eq!(sample.base_material, 1);
        assert_eq!(sample.surface_or_shader, 1);
        assert_eq!(sample.unknown, 1);
        assert_eq!(sample.other_commands, 1);
        assert_eq!(sample.indirect_max_draws, 43);
    }
}
