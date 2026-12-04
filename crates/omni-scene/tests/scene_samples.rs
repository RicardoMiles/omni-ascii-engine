//! The shipped schema-v2 sample scenes: both layouts share the asset
//! libraries and the API, the lamp variants differ only where intended,
//! and every sample renders without truncation with its walker visible.
//! Owner: content worker (wt/vq-content).

use std::path::PathBuf;

use omni_core::{render, Camera, Cell, CharacterFrame, ObjectId, Rgb, SimConfig, Simulation};
use omni_scene::{load_path, LoadedScene};

fn scene(name: &str) -> LoadedScene {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/scenes")
        .join(name);
    load_path(&p).unwrap_or_else(|e| panic!("{name}: {e}"))
}

const SAMPLES: [&str; 4] = [
    "lantern-lane.json",
    "lantern-lane-lamp-off.json",
    "lantern-lane-lamp-blocked.json",
    "hill-corner.json",
];

fn id_of(s: &LoadedScene, label: &str) -> ObjectId {
    s.world
        .entities()
        .iter()
        .find(|e| e.label.as_deref() == Some(label))
        .unwrap_or_else(|| panic!("no {label}"))
        .id
}

#[test]
fn layouts_share_libraries_and_assets() {
    let a = scene("lantern-lane.json");
    let b = scene("hill-corner.json");
    assert_eq!(a.desc.uses, b.desc.uses);
    assert!(a.desc.uses.iter().all(|u| u.starts_with("../models/")));
    // Library assets are the shared ones; scene-local assets are only flat
    // ground/path slabs (one box part each).
    for s in [&a, &b] {
        assert!(s.desc.assets.iter().all(|x| x.parts.len() == 1));
        assert_eq!(s.desc.version, 2);
        let wanderer = s.world.visual(id_of(s, "wanderer")).unwrap();
        assert!(s
            .world
            .visual_asset(wanderer.asset)
            .unwrap()
            .walk()
            .is_some());
    }
    let used = |s: &LoadedScene| {
        let mut v: Vec<String> = s
            .desc
            .entities
            .iter()
            .filter_map(|e| e.visual.as_ref().map(|v| v.asset.clone()))
            .filter(|n| !s.desc.assets.iter().any(|x| &x.id == n))
            .collect();
        v.sort();
        v.dedup();
        v
    };
    let (ua, ub) = (used(&a), used(&b));
    for shared in ["steep-house", "terrace", "lamp-post", "wanderer", "conifer"] {
        assert!(ua.iter().any(|n| n == shared) && ub.iter().any(|n| n == shared));
    }
    assert_ne!(a.desc.entities.len(), b.desc.entities.len());
}

#[test]
fn lamp_variants_differ_only_where_intended() {
    let base = scene("lantern-lane.json");
    let off = scene("lantern-lane-lamp-off.json");
    let blocked = scene("lantern-lane-lamp-blocked.json");
    assert_eq!(base.desc.camera, off.desc.camera);
    assert_eq!(base.desc.camera, blocked.desc.camera);
    assert_eq!(base.desc.entities, off.desc.entities);
    let door = base
        .desc
        .lights
        .iter()
        .position(|l| l.id.as_deref() == Some("lamp-door"))
        .unwrap();
    // The door lamp's low ground-pool light switches with it.
    let pool = base
        .desc
        .lights
        .iter()
        .position(|l| l.id.as_deref() == Some("lamp-door-pool"))
        .unwrap();
    assert_eq!(base.world.lights().len(), off.world.lights().len());
    for (i, (a, b)) in base
        .world
        .lights()
        .iter()
        .zip(off.world.lights())
        .enumerate()
    {
        let switched = i == door || i == pool;
        assert_eq!(a.enabled && !switched, b.enabled, "light {i}");
        assert_eq!(a.pos, b.pos);
    }
    assert!(base.world.lights()[door].enabled);
    assert!(base.world.lights()[pool].enabled);
    assert_eq!(base.world.lights(), blocked.world.lights());
    assert_eq!(
        blocked.desc.entities.len(),
        base.desc.entities.len() + 1,
        "one blocker"
    );
    // The blocker stands between the door lamp and the house front.
    let lamp = base.world.lights()[door].pos;
    let b = blocked
        .world
        .entity(id_of(&blocked, "blocker"))
        .unwrap()
        .aabb;
    let house = base.world.entity(id_of(&base, "house")).unwrap().aabb;
    assert!(b.max.y > lamp.y && b.min.y < house.min.y);
}

#[test]
fn samples_render_untruncated_with_the_walker_in_view() {
    for name in SAMPLES {
        let s = scene(name);
        let walker = id_of(&s, "wanderer");
        let camera = Camera::new(s.desc.camera_desc()).unwrap();
        let mut sim = Simulation::new(s.world, SimConfig { seed: s.desc.seed });
        let mut frame = CharacterFrame::new(s.desc.frame_size()).unwrap();
        let bg = Cell::empty(Rgb::default(), Rgb::default());
        for step in [0, 300, 600] {
            while sim.tick() < step {
                sim.step();
            }
            let stats = render(sim.world(), &camera, bg, &mut frame);
            assert!(!stats.truncated, "{name} at {step}");
            let walker_cells = frame
                .cells()
                .iter()
                .filter(|c| c.object == Some(walker))
                .count();
            assert!(walker_cells > 20, "{name} at {step}: {walker_cells} cells");
        }
    }
}

#[test]
fn controlled_character_moves_on_a_v2_scene() {
    use omni_core::{Input, Motion, Vec3};
    let s = scene("hill-corner.json");
    let id = id_of(&s, "lamplighter");
    assert!(matches!(
        s.world.entity(id).unwrap().motion,
        Motion::Controlled { .. }
    ));
    let asset = s.world.visual(id).unwrap().asset;
    assert!(s.world.visual_asset(asset).unwrap().walk().is_some());
    let start = s.world.entity(id).unwrap().aabb;
    let mut sim = Simulation::new(s.world, SimConfig { seed: s.desc.seed });
    sim.set_input(
        id,
        Input {
            move_dir: Vec3::new(-1.0, 0.0, 0.0),
        },
    )
    .unwrap();
    let rest = sim.world().pose(id).unwrap().clone();
    for _ in 0..30 {
        sim.step();
    }
    let moved = sim.world().entity(id).unwrap().aabb;
    // 30 steps at 1.4 units/s toward -X: 0.7 units, nothing in the way.
    assert!(
        (start.min.x - moved.min.x - 0.7).abs() < 1e-3,
        "{start:?} -> {moved:?}"
    );
    assert_eq!(start.min.y, moved.min.y);
    // The rig walks and turns to face -X (yaw ±π).
    assert_ne!(sim.world().pose(id).unwrap(), &rest);
    let yaw = sim.world().visual(id).unwrap().yaw;
    assert!((yaw.abs() - std::f32::consts::PI).abs() < 1e-4, "{yaw}");
    // Stopping keeps the last pose and facing.
    sim.set_input(id, Input::default()).unwrap();
    let held = sim.world().pose(id).unwrap().clone();
    sim.step();
    assert_eq!(sim.world().entity(id).unwrap().aabb, moved);
    assert_eq!(sim.world().pose(id).unwrap(), &held);
}
