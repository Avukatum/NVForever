# Launcher themes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Three launcher themes (Classic, Mojave amber, Phosphor green) switched live from a top-bar dropdown, with a scanlines switch, remembered in `NVForever.ini`.

**Architecture:** `theme.rs` gains a `Palette`/`Theme` table and an atomic current index read through `theme::p()`; every colour constant use in the launcher reads the palette; `top_bar` hosts the dropdown; a foreground painter draws scanlines.

**Tech Stack:** Rust, eframe/egui (crate `nvf-launcher`, feature `desktop`).

**Spec:** `docs/design/launcher-themes.md`

## Global Constraints

- Theme ids `classic`, `mojave`, `phosphor`; names "Classic", "Mojave amber", "Phosphor green".
- Authors: Classic "NVForever"; the other two "Original None (Discord)"; inspired_by "Fallout: New Vegas" / "Fallout 3".
- Tooltip text: "Inspired by <game>. Theme by <author>" or "Theme by <author>".
- INI: `[Launcher] Theme=<id>` (unknown/missing = classic), `[Launcher] Scanlines=0|1` (default 1).
- Classic palette = today's constant values exactly; `theme::android()` output unchanged.
- Contrast: text and weak ≥ 4.5:1 on bg, panel, card; on_gold on gold ≥ 4.5:1; gold_dim and line ≥ 3:1 on every background.
- No game art, fonts or text; no trademarks as names.

## Review Focus

- An INI with `Theme=Mojave` (wrong case) or junk: expect Classic, never a panic. Test in Task 1.
- Switching theme while a modal (FOMOD installer, update dialog) is open: everything repaints in the new colours next frame (same ctx; checked by eye).
- Scanlines must never block clicks or text boxes: painter-only layer (checked by eye in Task 4).
- Classic must look byte-for-byte as before: Classic palette equals the old constants. Test in Task 1.
- Winner/loser/bad colours stay distinguishable in each theme. Contrast test in Task 1 checks good vs bad vs accent differ.

---

### Task 1: Palette, theme table, current theme

**Files:** Modify `crates/nvf-launcher/src/theme.rs`.

**Interfaces:**
- Produces: `pub struct Palette { pub gold, on_gold, bg, panel, card, button, text, weak, gold_hover, gold_dim, gold_text, button_hover, button_active, selected, selection, line, bad, good, winner, loser, separator: Color32, pub corner: u8, pub upper_headings: bool, pub glow: bool, pub scanlines: bool }`; `pub struct Theme { pub id, name: &'static str, pub inspired_by: Option<&'static str>, pub author: &'static str, pub palette: Palette }`; `pub const THEMES: &[Theme]`; `pub fn p() -> &'static Palette`; `pub fn current() -> &'static Theme`; `pub fn set(id: &str)`; `pub fn tooltip(t: &Theme) -> String`; `pub fn contrast(a: Color32, b: Color32) -> f32`.

- [ ] Tests: `classic_matches_old_constants`, `ids_unique_and_authored`, `set_unknown_is_classic` (`set("Mojave")`, `set("x")` → `current().id == "classic"`), `every_theme_readable` (the Global contrast rules), `android_unchanged`.
- [ ] Implement; keep the old `const`s only where `android()`/Classic need them; `apply(ctx)` reads `p()` and sets corner radius from `p().corner`.
- [ ] `cargo test --release --locked -p nvf-launcher --lib theme` passes. Commit.

### Task 2: Every colour use reads the palette

**Files:** Modify `crates/nvf-launcher/src/app.rs` (and any other file using `theme::`/imported colour names).

- [ ] Replace `use crate::theme::{self, BAD, CARD, GOLD, GOOD, LINE, WEAK}` uses and `theme::X` with `theme::p().x`.
- [ ] `cargo check --release --locked -p nvf-launcher --all-targets` and clippy clean. Commit.

### Task 3: Dropdown and INI

**Files:** Modify `app.rs` (`top_bar`, `IniForm`, start-up).

- [ ] Test `ini_theme_round_trip`: `IniForm::read("[Launcher]\nTheme=phosphor\nScanlines=0\n")` gives `theme == "phosphor"`, `scanlines == false`; missing keys give `"classic"`, `true`.
- [ ] `IniForm` gains `theme: String`, `scanlines: bool`; start-up calls `theme::set` then `theme::apply`.
- [ ] `top_bar`: under the title, "Launcher" plus `ComboBox` (`id_salt("theme")`, width ~140) with one entry per `THEMES` (tooltip `theme::tooltip`), a separator, and a "Scanlines" checkbox enabled only when `p().scanlines`; changes call `set`, `apply`, and `write_ini` for the two keys.
- [ ] Tests pass. Commit.

### Task 4: Terminal touches

**Files:** Modify `theme.rs` (`pub fn scanlines(ctx: &egui::Context)`, `pub fn glow(painter: &egui::Painter, rect: Rect)`), `app.rs` (call sites).

- [ ] `scanlines`: `ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("scanlines")))`, a 1 px line of `Color32::from_black_alpha(20)` every 3 px over `ctx.content_rect()`; called at the end of the frame when `p().scanlines && App.scanlines`.
- [ ] `glow`: three rects around `rect`, expanded 1/2/3 px, accent at alpha 60/35/15; used on the selected nav button and open tab when `p().glow`.
- [ ] Headings: the uppercase-able headings (`h.to_uppercase()` already at the small headings; page titles via `RichText::heading`) go through `theme::heading_text(&str) -> String`.
- [ ] Build, run, look. Commit.
