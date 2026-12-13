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
    geometry: Option<usize>,
    family: Family,
}

impl LegacyDrawCoverage {
    pub fn reference_commands(&self) -> u64 {
        self.settings + self.base_material + self.view + self.surface_or_shader + self.unknown
    }

    // Classification by final shader definition and the marker written by
    // specialize_legacy_lit. Unlabelled pipelines are not assumed to be NIFs.
    pub(crate) fn select(&mut self, lit: bool, label: Option<&str>) {
        self.geometry = match label {
            Some("legacy-terrain") => Some(0),
            Some("legacy-grass") => Some(1),
            Some("legacy-leaves") => Some(2),
            Some("legacy-bark") => Some(3),
            Some("legacy-billboards") => Some(4),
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
        if let Some(i) = self.geometry { self.land[i] += 1; }
        self.indirect_max_draws += u64::from(indirect_max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
