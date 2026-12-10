//! Regression tests for ToggleDisableSaves keying by the calling script's plugin (#7229):
//! JAM's bullet time runs it from a key handler and a main-loop callback, neither with a
//! quest or self_ref, so the old reference-based owner keyed both to 0xFF and the block
//! never cleared when the mod later called it with 0.

use crate::common::*;
use crate::game::{Game, GameConfig, RunCtx};
use crate::GameData;
use fnv_esm::{LoadOrder, Plugin, Schema};
use fnv_script::vm::XVal;
use fnv_script::FunctionTable;
use fnv_sim::{FormStore, RefTable, SimConfig, World};
use serde_json::Value as Json;

/// Two plugins, so a test can tell one mod's block from another's.
fn game_fixture() -> (GameData, FormStore, RefTable) {
    let bytes = [tes4(), top(b"NPC_", &record(b"NPC_", 0, 0x7, &[sub(b"EDID", z("Player"))]))].concat();
    let plugins = vec![
        Plugin::parse(&bytes, "Jam.esm".into()).unwrap(),
        Plugin::parse(&tes4(), "Other.esm".into()).unwrap(),
    ];
    let lo = LoadOrder::new(&plugins).unwrap();
    let schema = Schema::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../schemas/fnv")).unwrap();
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/script/functions.json");
    let j: Json = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    let table = FunctionTable::load(&p).unwrap();
    let forms = FormStore::build(&lo, &schema);
    let refs = RefTable::build(&lo, &schema);
    let data = GameData::build(&lo, &schema, table, &j, &refs);
    (data, forms, refs)
}

fn game(f: &(GameData, FormStore, RefTable)) -> Game<'_> {
    let (data, forms, refs) = f;
    let world = World::new(forms, refs, SimConfig::default());
    Game::new(data, world, GameConfig { strict: true, ..GameConfig::default() })
}

/// Call ToggleDisableSaves as a script of `plugin` would: other.plugin is the calling
/// script's plugin (set per call, game.rs), and the run-on reference is none — a key
/// handler or main-loop callback has no quest or self_ref (#7229).
fn toggle(g: &mut Game, plugin: &str, on: bool) {
    g.other.plugin = plugin.into();
    let ctx = RunCtx::default();
    // The dispatcher lowercases the name before it reaches the batch (nvse.rs); call it
    // the way it arrives here.
    crate::nvse_jg7::call(g, &ctx, "toggledisablesaves", None, &[XVal::Num(if on { 1.0 } else { 0.0 })])
        .expect("ToggleDisableSaves is handled")
        .expect("no error");
}

#[test]
fn one_mod_disables_then_enables_saving() {
    let f = game_fixture();
    let mut g = game(&f);
    assert!(!g.saves_disabled());
    // JAM's key handler disables, its main-loop callback enables — same plugin, no ref.
    toggle(&mut g, "jam.esm", true);
    assert!(g.saves_disabled(), "the mod blocks saving");
    toggle(&mut g, "jam.esm", false);
    assert!(!g.saves_disabled(), "the same mod unblocks it");
}

#[test]
fn two_mods_block_until_both_enable() {
    let f = game_fixture();
    let mut g = game(&f);
    toggle(&mut g, "jam.esm", true);
    toggle(&mut g, "other.esm", true);
    assert!(g.saves_disabled());
    // One mod enabling leaves the other's block.
    toggle(&mut g, "jam.esm", false);
    assert!(g.saves_disabled(), "other.esm still blocks");
    toggle(&mut g, "other.esm", false);
    assert!(!g.saves_disabled(), "both have enabled");
}

#[test]
fn loading_a_save_clears_the_block() {
    let f = game_fixture();
    let mut g = game(&f);
    toggle(&mut g, "jam.esm", true);
    assert!(g.saves_disabled());
    // A blocked save, snapshotted and restored: the block is session state (OtherState is
    // not saved), so the restored game starts clear.
    let snap = g.snapshot();
    let (data, forms, refs) = &f;
    let world = World::restore(forms, refs, &snap.sim).unwrap();
    let back = Game::restore(data, world, g.cfg, &snap).unwrap();
    assert!(!back.saves_disabled(), "a load clears the block");
}