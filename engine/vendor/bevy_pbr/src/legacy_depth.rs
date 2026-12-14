// Startup policy shared by material keys and render views. A late pass is
// still subject to the live view's guards (history, viewport, MSAA, etc.).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NvfDepthPolicy {
    pub late_exterior: bool,
    pub late_reflection: bool,
    pub mask_specialization: bool,
}

impl NvfDepthPolicy {
    pub fn from_name(name: Option<&str>) -> Self {
        Self {
            late_exterior: name == Some("e023"),
            late_reflection: !matches!(name, Some("early" | "e021")),
            mask_specialization: name != Some("e021"),
        }
    }

    pub fn current() -> Self {
        static POLICY: std::sync::OnceLock<NvfDepthPolicy> = std::sync::OnceLock::new();
        *POLICY.get_or_init(|| Self::from_name(std::env::var("NVF_LEGACY_DEPTH").ok().as_deref()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_explicit_e023_may_defer_main_depth() {
        let baseline = NvfDepthPolicy {
            late_exterior: false,
            late_reflection: true,
            mask_specialization: true,
        };
        for name in [None, Some(""), Some("late"), Some("e022"), Some("e023 ")] {
            assert_eq!(NvfDepthPolicy::from_name(name), baseline);
        }
        assert_eq!(
            NvfDepthPolicy::from_name(Some("e023")),
            NvfDepthPolicy {
                late_exterior: true,
                ..baseline
            }
        );
        let early = NvfDepthPolicy {
            late_reflection: false,
            ..baseline
        };
        assert_eq!(NvfDepthPolicy::from_name(Some("early")), early);
        assert_eq!(
            NvfDepthPolicy::from_name(Some("e021")),
            NvfDepthPolicy {
                mask_specialization: false,
                ..early
            }
        );
    }
}
