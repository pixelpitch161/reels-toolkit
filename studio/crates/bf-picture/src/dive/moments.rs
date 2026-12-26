//! The small moments on a ball that no move draws ([`Moment`]): stars round the head of who misses its turn, a bang on
//! whom something on the stage hurts, a light round who is healed.

use bf_core::dmath;

use super::air::P3;
use super::cue::{Flare, Moment};
use super::fighters::Fighters;
use super::fx::{Fx, MID, Place, Tool, WHITE, lerp, up};
use super::geo::Geo;
use super::pen::mix;
use super::scene::Now;
use crate::camera::V3;

/// How much of the screen the health bar takes over a ball, pixels: what floats there starts above it.
const BAR: f64 = 13.0;

/// How long a bang takes, seconds.
const BURSTS: f64 = 0.6;

/// Draws all of `moments` that show now, each on its fighter's ball until the crowd has that one.
pub(super) fn draw(fx: &mut Fx, moments: &[Moment], now: &Now, fighters: &Fighters) {
    for m in moments {
        let k = m.k.at(now.tp);
        if k <= 0.0 {
            continue;
        }
        if let Some(((x, y, h), _)) = fighters.drawn3(m.who, now.tp) {
            // (how high it is off its feet)
            let h = (h - MID).max(0.0);
            let px = now.view.px_per_unit(x, y, h + MID);
            one(fx, m, ((x, y), h), px, k, now.t / now.beat);
        }
    }
}

/// Draws `m`, `k` there, on the ball over floor point `foot`, `h` off its feet, where a floor unit is `px` pixels, at
/// beat `b`.
fn one(fx: &mut Fx, m: &Moment, (foot, h): ((f64, f64), f64), px: f64, k: f64, b: f64) {
    // (bigger where a floor unit has few pixels, so that it still reads on a big stage seen whole; over a head there is
    // more room than on a ball)
    let most = if m.what == Flare::Stars { 1.8 } else { 1.25 };
    let size = m.size * (0.42 / px).clamp(1.0, most);
    let mid = up(foot, h + MID);
    match m.what {
        Flare::Stars => {
            // straight up over the ball: along the screen, one over the back row would be behind the LED wall
            let d = Geo::BALL_R + BAR / px + 14.0 * size;
            let at = (foot.0, foot.1 + 1.0, h + MID + std::f64::consts::SQRT_2 * d);
            stars(fx, at, m.col, size, k, b);
        }
        Flare::Burst => {
            let age = (1.0 - k) * BURSTS;
            fx.star(mid, 90.0 * size, m.col, age, m.seed);
            fx.sparks(mid, m.col, 26, age, m.seed);
            fx.flash(up(foot, h + 80.0), m.col, 2.4, 190.0 * size, age);
            fx.shock(foot, 190.0 * size, 1.0 - k, m.col);
        }
        Flare::Glow => {
            fx.glow(mid, 70.0 * size, m.col, 0.5 * k);
            fx.lit(up(foot, h + 90.0), m.col, 1.4 * k, 110.0 * size);
        }
        Flare::Ring => fx.shock(foot, 150.0 * size, 1.0 - k, m.col),
    }
}

/// Three stars in `col` going round `at`, `size` times as big as they are, `k` there, at beat `b`.
fn stars(fx: &mut Fx, at: P3, col: V3, size: f64, k: f64, b: f64) {
    let big = k.min(1.0) * size;
    for i in 0..3u64 {
        let a = dmath::TAU * (b / 4.0 + i as f64 / 3.0);
        // (nearer ones bigger: they go round)
        let near = 0.5 + 0.5 * dmath::sin(a);
        let p = (at.0 + 36.0 * big * dmath::cos(a), at.1 + 14.0 * dmath::sin(a), at.2);
        let r = lerp(9.5, 14.5, near) * big;
        let turn = 0.5 * dmath::sin(b * dmath::PI + i as f64);
        let mut one = Tool::new(Place::facing(p, 0.0));
        one.slab(&star(r, turn), col)
            .slab(&star(0.55 * r, turn), mix(col, WHITE, 0.8))
            .hot();
        fx.tool(one);
        fx.glow(p, 1.9 * r, col, 0.35 * k);
    }
}

/// A five-pointed star of radius `r`, turned by `turn`.
fn star(r: f64, turn: f64) -> Vec<(f64, f64)> {
    let point = |i: u32| {
        let a = dmath::PI / 2.0 + turn + dmath::TAU * f64::from(i) / 10.0;
        let r = if i.is_multiple_of(2) { r } else { 0.46 * r };
        (r * dmath::cos(a), r * dmath::sin(a))
    };
    (0..10).map(point).collect()
}

#[cfg(test)]
mod tests {
    use bf_dive::stage::{LARGEST, StageMap};

    use super::super::air::{Form, What};
    use super::super::cue::Keys;
    use super::super::fx::Struck;
    use super::super::geo::on_screen;
    use super::super::sheet::Sheet;
    use super::*;
    use crate::boxlook::View;

    /// The smallest stages there are and the largest, each seen whole.
    fn stages() -> [(Geo, View); 4] {
        [(5, 5), (7, 7), LARGEST[0], LARGEST[1]].map(|(w, h)| {
            let rows = vec!["#".repeat(usize::from(w)); usize::from(h)];
            let geo = Geo::of(&StageMap::parse(&rows).expect("a stage"));
            let (x, y, _) = geo.whole();
            (geo, geo.view((x, y, 1.0), (0.0, 0.0)))
        })
    }

    /// What `what` on the ball on square (1, 1) of a stage draws off its boards `bare` at beat `b`, and whether it
    /// lights those.
    fn drawn((geo, view): &(Geo, View), bare: &Sheet, what: Flare, b: f64) -> (Struck, bool) {
        let foot = geo.tc(1.0, 1.0);
        let m = Moment {
            what,
            who: 0,
            col: [90.0, 220.0, 255.0],
            k: Keys::default(),
            size: 1.0,
            seed: 3,
        };
        let mut sheet = bare.clone();
        let mut fx = Fx::new(&mut sheet, geo, Vec::new());
        one(&mut fx, &m, (foot, 0.0), view.px_per_unit(foot.0, foot.1, MID), 0.9, b);
        let struck = fx.done();
        let lit = sheet != *bare;
        (struck, lit)
    }

    /// The part of the screen the solid things of `struck` cover: its left, top, right and lowest edge.
    fn covers(struck: &Struck, view: &View) -> [f64; 4] {
        let mut all = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for a in &struck.air {
            let What::Body(parts) = &a.what else { continue };
            for part in parts {
                let Form::Poly(pts) = &part.form else { continue };
                for p in pts {
                    let (x, y) = view.to_screen(p.0, p.1, p.2);
                    all = [all[0].min(x), all[1].min(y), all[2].max(x), all[3].max(y)];
                }
            }
        }
        all
    }

    #[test]
    fn every_moment_shows_on_every_size_of_stage() {
        for stage in &stages() {
            let (geo, view) = stage;
            let bare = Sheet::boards(geo);
            for what in [Flare::Stars, Flare::Burst, Flare::Glow, Flare::Ring] {
                let (struck, lit) = drawn(stage, &bare, what, 5.3);
                let shines = !struck.air.is_empty() || !struck.glows.is_empty() || !struck.sprays.is_empty();
                assert!(lit || shines, "{what:?}");
                // a drawing is big enough to be seen in the smallest picture
                let [x0, y0, x1, y1] = covers(&struck, view);
                let size = (x1 - x0).max(y1 - y0);
                assert!(
                    x1 < x0 || size >= 10.0,
                    "{what:?} is {size:.1} px on {} x {}",
                    geo.cols,
                    geo.rows
                );
                assert_eq!(x1 < x0, what != Flare::Stars, "{what:?}");
            }
        }
    }

    #[test]
    fn stars_keep_off_the_health_bar_under_them() {
        for stage in &stages() {
            let (geo, view) = stage;
            let ((_, y), r) = on_screen(view, up(geo.tc(1.0, 1.0), MID), Geo::BALL_R);
            for i in 0..12 {
                let (struck, _) = drawn(stage, &Sheet::black(geo), Flare::Stars, 0.7 * f64::from(i) + 0.1);
                let foot = covers(&struck, view)[3];
                // (the bar is 5 pixels high, 4 over the ball)
                assert!(
                    foot <= y - r - 9.0,
                    "{foot:.1} for {:.1} on {} x {}",
                    y - r - 9.0,
                    geo.cols,
                    geo.rows
                );
            }
        }
    }
}
