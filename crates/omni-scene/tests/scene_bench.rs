//! `bench-1000.json` is exactly what the seeded generator produces.
//! Set `OMNI_REGEN_BENCH=1` to rewrite the file instead. Owner: W3 scene.

#[path = "../../../assets/scenes/gen/bench_gen.rs"]
mod bench_gen;

use std::path::PathBuf;

fn bench_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/scenes/bench-1000.json")
}

#[test]
fn bench_scene_matches_seeded_generator() {
    let generated = bench_gen::generate();
    if std::env::var_os("OMNI_REGEN_BENCH").is_some() {
        std::fs::write(bench_path(), &generated).expect("write bench-1000.json");
    }
    let committed = std::fs::read_to_string(bench_path()).expect("read bench-1000.json");
    assert!(
        committed == generated,
        "bench-1000.json differs from the generator; rerun with OMNI_REGEN_BENCH=1"
    );
}

#[test]
fn generator_is_deterministic() {
    assert_eq!(bench_gen::generate(), bench_gen::generate());
}

#[test]
fn bench_scene_builds_with_the_expected_entity_count() {
    let scene = omni_scene::load(&bench_gen::generate()).unwrap();
    assert_eq!(scene.seed, bench_gen::SEED);
    let world = omni_scene::build_world(&scene).unwrap();
    assert_eq!(world.entities().len(), bench_gen::ENTITY_COUNT);
    let movers = world
        .entities()
        .iter()
        .filter(|e| e.motion != omni_core::Motion::Static)
        .count();
    assert_eq!(movers, 99);
}
