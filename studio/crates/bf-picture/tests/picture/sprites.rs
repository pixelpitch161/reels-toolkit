//! The sprite renderer's models, keys and cache: the meshes read exactly, `SpriteKey::for_ball` rounds as the kit
//! did, and the shared cache draws each key once and hands every thread the same sprite.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bf_picture::img::Img;
use bf_picture::sprite::{Mesh, SpriteCache, SpriteKey, render_sprite};
use bf_testdata::{Vectors, repo_root};

/// The model file of `name`, read by path (`bf-picture` does not depend on `bf-content`).
fn mesh(name: &str) -> Mesh {
    let path = repo_root()
        .join("studio")
        .join("crates")
        .join("bf-content")
        .join("data")
        .join("models")
        .join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    Mesh::from_json(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The model files read back to the very bits Python wrote: an FNV-style hash over every float's bit pattern, the
/// group ids and the flags, computed from the JSON by the pinned Python (`json.load`, `struct.pack('<d', x)`).
#[test]
fn meshes_read_every_float_exactly() {
    for (name, faces, vertices, hash, first, last) in [
        (
            "FLUTE",
            112usize,
            516usize,
            0xc93b_748b_acf8_b504u64,
            "-0x1.ff3d65527a159p-1",
            "-0x1.262e33f673e05p-2",
        ),
        (
            "TROMBONE",
            573,
            2312,
            0x04f5_194b_4d24_4219,
            "-0x1.4a6e5cc38e731p-2",
            "-0x1.a713209200f1ep-2",
        ),
    ] {
        let mesh = mesh(name);
        assert_eq!(mesh.faces.len(), faces, "{name}");
        assert_eq!(mesh.faces.iter().map(|f| f.p.len()).sum::<usize>(), vertices, "{name}");
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |v: u64| h = h.wrapping_mul(0x0000_0100_0000_01b3) ^ v;
        for f in &mesh.faces {
            for x in f.p.iter().flatten().chain(&f.n).chain(&f.rgb).chain([&f.spec]) {
                mix(x.to_bits());
            }
            mix(f.gid as i64 as u64);
            mix(u64::from(f.two) | (u64::from(f.emit) << 1));
        }
        assert_eq!(h, hash, "{name}: a float, a group id or a flag was not read exactly");
        assert_eq!(
            mesh.faces[0].p[0][0].to_bits(),
            bf_testdata::parse_hex_f64(first).to_bits(),
            "{name}"
        );
        assert_eq!(
            mesh.faces[faces - 1].n[2].to_bits(),
            bf_testdata::parse_hex_f64(last).to_bits(),
            "{name}"
        );
    }
}

/// `SpriteKey::for_ball` rounds as `kit.picture.sprite` does: `int(np.clip(round(radius_px), 12, 30))` and
/// `int(round(yaw_deg / 6.0))`, both half to even. The expected values are what the pinned Python gave.
#[test]
fn sprite_key_rounds_as_the_kit_does() {
    let radii = [
        (11.2, 12),
        (12.5, 12),
        (13.5, 14),
        (14.5, 14),
        (17.49999, 17),
        (18.5, 18),
        (19.2, 19),
        (29.5, 30),
        (30.5, 30),
        (31.0, 30),
        (100.0, 30),
        (0.0, 12),
    ];
    for (radius_px, want) in radii {
        assert_eq!(
            SpriteKey::for_ball(0, radius_px, 0.0, 0.0).radius,
            want,
            "radius {radius_px}"
        );
    }
    let yaws = [
        (203.0, 34),
        (207.0, 34),
        (201.0, 34),
        (195.0, 32),
        (187.2, 31),
        (222.99, 37),
        (-3.0, 0),
        (3.0, 0),
        (-9.0, -2),
        (9.0, 2),
        (-17.99, -3),
        (356.9, 59),
        (357.0, 60),
        (359.9, 60),
        (720.5, 120),
        (0.0, 0),
    ];
    for (yaw_deg, want) in yaws {
        let key = SpriteKey::for_ball(1, 17.3, yaw_deg, 30.0);
        assert_eq!(key.yaw_step, want, "yaw {yaw_deg}");
        // the yaw the sprite is drawn at is float(yk), not wrapped: -12 stays -12 and 360 stays 360
        assert_eq!(key.yaw_deg(), f64::from(want * 6), "yaw {yaw_deg}");
        assert_eq!((key.fighter, key.radius, key.roll_deg()), (1, 17, 30.0));
    }
    assert_eq!(
        SpriteKey::for_ball(1, 17.3, 203.0, 30.0),
        SpriteKey::new(1, 17, 34, 30.0)
    );
    // a key is one picture: another fighter, radius, yaw step or roll is another key
    let key = SpriteKey::new(1, 17, 34, 30.0);
    for other in [
        SpriteKey::new(0, 17, 34, 30.0),
        SpriteKey::new(1, 18, 34, 30.0),
        SpriteKey::new(1, 17, -26, 30.0),
        SpriteKey::new(1, 17, 34, 30.5),
        SpriteKey::new(1, 17, 34, 0.0),
    ] {
        assert_ne!(key, other);
    }
}

/// A sprite from the cache is the sprite `render_sprite` draws for the key's radius, yaw and roll.
#[test]
fn sprite_cache_draws_from_the_key() {
    let mesh = mesh("TROMBONE");
    let cache = SpriteCache::new();
    assert!(cache.is_empty());
    for key in [
        SpriteKey::for_ball(1, 17.3, 203.0, 30.0),
        SpriteKey::new(1, 12, -1, 0.0),
        SpriteKey::new(1, 12, 59, 0.0),
        SpriteKey::new(1, 30, 37, 30.0),
    ] {
        let fresh = render_sprite(&mesh, key.radius, key.yaw_deg(), key.roll_deg());
        let cached = cache.mesh_sprite(key, &mesh);
        assert_eq!((cached.w, cached.h, cached.c), (fresh.w, fresh.h, 4));
        assert_eq!(cached.data, fresh.data, "{key:?}");
        // asked again: the very same sprite, not a second drawing
        assert!(Arc::ptr_eq(&cached, &cache.mesh_sprite(key, &mesh)));
        assert!(Arc::ptr_eq(
            &cached,
            &cache.get_or_draw(key, || unreachable!("drawn already"))
        ));
    }
    assert_eq!(cache.len(), 4);
    // the reference sprite for the first key (TROMBONE, radius 17, yaw 204, roll 30) is in the vectors
    let vectors = Vectors::open("sprites/TROMBONE.npz");
    let case = vectors
        .index
        .cases
        .iter()
        .find(|c| c.args["key"] == "TROMBONE_17_204_30")
        .expect("the frames ask for TROMBONE_17_204_30");
    let cached = cache.mesh_sprite(SpriteKey::for_ball(1, 17.3, 203.0, 30.0), &mesh);
    assert_eq!(cached.data, vectors.array(case, "out").u8());
}

/// Render threads share the cache: whichever thread asks first, every thread gets the same pixels for a key, and
/// each sprite is drawn once.
#[test]
fn sprite_cache_is_shared_by_threads() {
    fn shared<T: Send + Sync>() {}
    shared::<SpriteCache>();

    let mesh = mesh("FLUTE");
    let mut keys = Vec::new();
    for radius in [12, 13, 19] {
        for yaw_step in -3..=3 {
            for roll in [0.0, 32.0] {
                keys.push(SpriteKey::new(0, radius, yaw_step, roll));
            }
        }
    }
    let cache = SpriteCache::new();
    let drawn = AtomicUsize::new(0);
    let threads = 8;
    let per_thread: Vec<Vec<(usize, Arc<Img<u8>>)>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let (cache, mesh, keys, drawn) = (&cache, &mesh, &keys, &drawn);
                scope.spawn(move || {
                    // every thread walks the keys in its own order
                    let mut order: Vec<usize> = (0..keys.len()).collect();
                    order.rotate_left(t * 5 % keys.len());
                    if t % 2 == 1 {
                        order.reverse();
                    }
                    order
                        .into_iter()
                        .map(|i| {
                            let key = keys[i];
                            let sprite = cache.get_or_draw(key, || {
                                drawn.fetch_add(1, Ordering::Relaxed);
                                render_sprite(mesh, key.radius, key.yaw_deg(), key.roll_deg())
                            });
                            (i, sprite)
                        })
                        .collect()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("a render thread panicked"))
            .collect()
    });
    assert_eq!(drawn.load(Ordering::Relaxed), keys.len(), "each sprite is drawn once");
    assert_eq!(cache.len(), keys.len());
    let mut checked = 0;
    for sprites in &per_thread {
        assert_eq!(sprites.len(), keys.len());
        for (i, sprite) in sprites {
            let key = keys[*i];
            let first = per_thread[0]
                .iter()
                .find(|(j, _)| j == i)
                .map(|(_, s)| s)
                .expect("thread 0 asked for every key");
            assert!(
                Arc::ptr_eq(sprite, first),
                "{key:?}: two threads hold different sprites"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, threads * keys.len());
    // and the shared sprite is what a single thread draws on its own
    for (i, sprite) in &per_thread[0] {
        let key = keys[*i];
        let alone = render_sprite(&mesh, key.radius, key.yaw_deg(), key.roll_deg());
        assert_eq!(sprite.data, alone.data, "{key:?}");
    }
}
