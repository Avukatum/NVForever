//! Opt-in language overlays for the fixed, installed Legacy master list.
//! All masters precede their translations; unrelated ESPs are never auto-enabled.
pub(crate) fn language_plugins(masters: &[String], present: impl Fn(&str) -> bool) -> Vec<String> {
    masters.iter().filter_map(|master| {
        let stem = master.strip_suffix(".esm")?;
        let name = format!("{stem}_lang.esp");
        present(&name).then_some(name)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_installed_master_overlays_in_master_order() {
        let masters = ["FalloutNV.esm", "DeadMoney.esm", "CaravanPack.esm"].map(str::to_owned);
        let installed = ["FalloutNV_lang.esp", "CaravanPack_lang.esp", "HonestHearts_lang.esp", "Other.esp"];
        assert_eq!(language_plugins(&masters, |n| installed.contains(&n)), ["FalloutNV_lang.esp", "CaravanPack_lang.esp"]);
        assert!(language_plugins(&masters, |_| false).is_empty());
    }
}
