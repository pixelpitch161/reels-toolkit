//! His last special, THE ROSE (form 1's NOT A EUPHONIUM), once, ten and a half beats: he drops his cape, takes a corner of
//! the ring's own canvas, and pulls it off the boards. It lands on the enemy: a lump with two horns that runs about under it
//! and rams the ropes. He pinches the middle and spins the whole cloth up, to a bud. Two beats of nothing at all. Then the
//! missing note: it blooms, with the enemy in its heart; the petals snap shut like a fist, and spit it at the far post.
//!
//! Events: `bhr_start`, then on their beats ([`BEATS`]) `bhr_rag`, `bhr_yank`, `bhr_over`, `bhr_down`, `bhr_ram`, `bhr_spin`,
//! `bhr_bud`, `bhr_bloom`, `bhr_shut`, `bhr_spit`, `bhr_post`, `bhr_ole`, `bhr_end`; `bhr_off` when something breaks it off.
//! Hits: `canvas`, `ram`, `spin`, `rose`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{
    U2, after_special, angle, carry_me, clamp, fs, gripped, inside, lerp, might, release, seen_at, set_down, smooth,
    sway, take, torn_off,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// What happens when, in beats from the start.
const BEATS: [(f64, &str); 14] = [
    (0.0, "rag"),
    (YANK, "yank"),
    (2.0, "over"),
    (DOWN, "down"),
    (RAM, "ram"),
    (SPIN, "spin"),
    (6.0, "bud"),
    (8.0, "bloom"),
    (9.0, "shut"),
    (SPIT, "spit"),
    (POST, "post"),
    (POST, "ole"),
    (10.0, "loose"),
    (10.5, "end"),
];
const YANK: f64 = 1.0;
const DOWN: f64 = 3.0;
const RAM: f64 = 4.0;
const SPIN: f64 = 5.0;
const SPIT: f64 = 9.25;
const POST: f64 = 9.5;
const DMG_CANVAS: f64 = 3.0;
const DMG_RAM: f64 = 4.0;
const DMG_SPIN: f64 = 5.0;
const DMG_ROSE: f64 = 13.0;

/// A ROSE under way.
#[derive(Clone, Copy, Debug)]
pub struct Rose {
    t0: f64,
    /// The enemy: from where, where the canvas finds it, where it rams the ropes, the rose's heart, the far post.
    x0: V2,
    x: V2,
    ram: V2,
    heart: V2,
    post: V2,
    /// He: from where, his corner, his place beside the rose.
    m0: V2,
    corner: V2,
    p: V2,
    done: usize,
}

/// Starts it, on an even beat.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) {
    let o = 1 - k;
    let (x0, m0) = (f.balls[o].p, f.balls[k].p);
    let (lo, lk) = (f.rules.a - radius(f, o), f.rules.a - radius(f, k));
    // he takes the corner on his side, and the enemy ends in the other one
    let side = if geom::dot(m0, U2) > geom::dot(x0, U2) {
        1.0
    } else {
        -1.0
    };
    let heart = [0.0; 2];
    let s = Rose {
        t0,
        x0,
        x: inside(geom::scale(x0, 0.75), lo - 0.3),
        ram: inside(seen_at(-side * 2.7, 0.75), lo),
        heart,
        post: inside(seen_at(-side * 5.0, 0.0), lo),
        m0,
        corner: inside(seen_at(side * 4.0, 0.3), lk),
        p: inside(seen_at(side * 2.35, 1.1), lk),
        done: 0,
    };
    let mut data = fs(&[t0]);
    for q in [s.corner, x0, s.ram, s.heart, s.p, s.post] {
        data.extend(fs(&q));
    }
    f.brain.baritone[k].rose = Some(s);
    take(f, k, x0, true);
    f.ev("bhr_start", k as i64, data);
}

/// It is over, or broken off.
fn end(f: &mut Fight, k: usize, off: bool) {
    if f.brain.baritone[k].foe.is_some() {
        let way = geom::scale(f.balls[1 - k].p, -1.0);
        release(f, k, way, 0.2);
    }
    set_down(f, k);
    f.brain.baritone[k].rose = None;
    let kb = super::beat_now(f, k);
    after_special(f, k, kb + 1, 1);
    f.ev(if off { "bhr_off" } else { "bhr_end" }, k as i64, Vec::<Value>::new());
}

/// Where the enemy is `w` beats after the start, what it is doing, how high it is.
fn place(s: &Rose, w: f64) -> (V2, i64, f64) {
    if w < YANK {
        (s.x0, 7, 0.0)
    } else if w < DOWN {
        // the floor goes from under it: it turns over in the air, and lies there
        let u = clamp(w - YANK, 0.0, 1.0);
        (lerp(s.x0, s.x, u), 4, 1.7 * 4.0 * u * (1.0 - u))
    } else if w < RAM {
        // it runs under the cloth: a bend to the back, and at the ropes
        let u = w - DOWN;
        let bend = geom::scale(super::D2, -0.7 * dmath::sin(PI * u));
        (geom::add(lerp(s.x, s.ram, smooth(u)), bend), 8, 0.0)
    } else if w < SPIN {
        (lerp(s.ram, s.heart, smooth(w - RAM)), 8, 0.0)
    } else if w < SPIT {
        (s.heart, 9, 0.0)
    } else {
        let u = clamp((w - SPIT) / (POST - SPIT), 0.0, 1.0);
        let z = 0.9 * (1.0 - u) + 0.5 * 4.0 * u * (1.0 - u);
        (lerp(s.heart, s.post, u), if w < POST { 4 } else { 0 }, z)
    }
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut s) = f.brain.baritone[k].rose else {
        return;
    };
    if torn_off(f, k) || (s.done < BEATS.len() - 1 && gripped(f, o)) {
        end(f, k, true);
        return;
    }
    let w = (f.t - s.t0) / f.rules.beat;
    let loose = s.done >= BEATS.len() - 1;
    if !loose {
        let (at, does, z) = place(&s, w);
        let was = f.brain.baritone[k].foe.map_or(at, |q| q.p);
        let st = &mut f.brain.baritone[k];
        st.foe_does = does;
        st.foe_z = z;
        let v = geom::sub(at, was);
        if (SPIN..8.0).contains(&w) {
            st.foe_th += 20.0 * f.rules.dt * (1.0 - smooth((w - SPIN) / 1.2));
        } else if geom::norm(v) > 1e-4 {
            st.foe_th += geom::wrap(angle(v) - st.foe_th) * 0.2;
        }
        take(f, k, at, true);
    }
    let me = if w < YANK {
        lerp(s.m0, s.corner, smooth(w / 0.9))
    } else {
        lerp(s.corner, s.p, smooth((w - RAM) / 0.85))
    };
    carry_me(f, k, me);
    while s.done < BEATS.len() && w + 1e-9 >= BEATS[s.done].0 {
        let (_, what) = BEATS[s.done];
        s.done += 1;
        f.brain.baritone[k].rose = Some(s);
        let kind = format!("bhr_{what}");
        let foe = f.balls[o].p;
        let hit = |f: &mut Fight, at: V2, dmg: f64, how: &str| {
            let dmg = dmg * sway(f);
            f.damage(k, o, dmg * might(f, k), how, at, 0);
        };
        match what {
            "end" => {
                end(f, k, false);
                return;
            }
            "loose" => {
                let way = geom::scale(s.post, -1.0);
                release(f, k, way, 0.3);
            }
            "yank" => {
                f.ev(&kind, k as i64, fs(&s.corner));
                hit(f, foe, DMG_CANVAS, "canvas");
            }
            "down" => f.ev(&kind, k as i64, fs(&foe)),
            "ram" => {
                f.ev(&kind, k as i64, fs(&s.ram));
                hit(f, s.ram, DMG_RAM, "ram");
            }
            "spin" => {
                f.ev(&kind, k as i64, fs(&s.heart));
                hit(f, s.heart, DMG_SPIN, "spin");
            }
            "post" => {
                f.ev(&kind, k as i64, fs(&s.post));
                hit(f, s.post, DMG_ROSE, "rose");
            }
            _ => f.ev(&kind, k as i64, Vec::<Value>::new()),
        }
        if f.balls[o].hp <= 0.0 {
            return;
        }
    }
}
