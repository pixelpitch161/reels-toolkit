//! What the whole picture keeps to, over real fights; and what the tests of its parts share.

use std::sync::atomic::{AtomicUsize, Ordering};

use bf_core::dmath;
use bf_dive::kit::Slot;
use bf_dive::stage::{READY, StageMap};

use super::cue::Kind as Thing;
use super::fighters::ring_mid;
use super::fixtures::{Staged, art, few, moves, picture, pictures, recorded};
use super::pen::View as Flat;
use super::*;
use crate::config::{H, W};
use crate::img::Img;
use crate::sprite::{Face, Mesh};

/// The stage as the tests of the strikes look at it, the biggest one whole: from right above.
pub(crate) fn flat_page() -> Flat {
    Flat::frame(500.0, 600.0, 0.35)
}

/// What `sheet` shows of what was drawn on it, on the page of [`flat_page`].
pub(crate) fn flat_sheet(sheet: &Sheet, geo: &Geo) -> Rgb8 {
    let mut img: Rgb8 = Img::new(360, 640, 3);
    for y in 0..img.h {
        for x in 0..img.w {
            let p = flat_floor(x, y);
            if geo.holds(p) {
                img.px_mut(x, y)
                    .copy_from_slice(&sheet.shown(p.0 as usize, p.1 as usize));
            }
        }
    }
    img
}

/// The powers `pw` alone at `t`, on a black stage: the stage's top on the page of [`flat_page`], and the rest.
pub(crate) fn flat_powers(s: &Staged, pw: &Powers, t: f64, cols: &[V3], rings: &[V3]) -> (Rgb8, Struck) {
    let mut sheet = Sheet::black(&s.geo);
    let struck = pw.draw(&mut sheet, t, &s.fighters, cols, rings);
    (flat_sheet(&sheet, &s.geo), struck)
}

/// The pixels of `img` that are not black.
pub(crate) fn lit(img: &Rgb8) -> usize {
    img.data.chunks(3).filter(|p| p.iter().any(|&v| v > 0)).count()
}

/// A ball's floor point and radius on the page of [`flat_page`].
pub(crate) fn flat_ball((at, r): ((f64, f64), f64)) -> ((f64, f64), f64) {
    let v = flat_page();
    (v.at(at), r * v.z)
}

/// The floor point under the middle of pixel `(x, y)` of the page of [`flat_page`].
pub(crate) fn flat_floor(x: usize, y: usize) -> (f64, f64) {
    let v = flat_page();
    let back = |p: usize, half: f64, c: f64| (p as f64 + 0.5 - half) / v.z + c;
    (back(x, v.w / 2.0, v.cx), back(y, v.h / 2.0, v.cy))
}

/// A glass ball in colour `color` with a box in it.
pub(crate) fn plain_ball(color: [u8; 3]) -> BallArt {
    let mut mesh = Mesh { faces: Vec::new() };
    for axis in 0..3 {
        for side in [-1.0, 1.0] {
            let corner = |u: f64, v: f64| {
                let mut p = [0.0; 3];
                (p[axis], p[(axis + 1) % 3], p[(axis + 2) % 3]) = (0.45 * side, 0.45 * u, 0.45 * v);
                p
            };
            let mut n = [0.0; 3];
            n[axis] = side;
            mesh.faces.push(Face {
                p: vec![
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                n,
                rgb: [230.0, 190.0, 60.0],
                two: true,
                emit: false,
                gid: 2,
                spec: 0.0,
            });
        }
    }
    BallArt {
        look: Box::new(crate::look::DefaultLook),
        mesh,
        color,
        dark: color.map(|c| c / 3),
        view: (20.0, 10.0, 0.0),
    }
}

/// `job(i)` for every `i` below `n`, on four threads.
pub(crate) fn on_threads(n: usize, job: impl Fn(usize) + Sync) {
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        return;
                    }
                    job(i);
                }
            });
        }
    });
}

/// The hue of a colour, degrees.
fn hue([r, g, b]: V3) -> f64 {
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = (hi - lo).max(1e-9);
    let h = if hi == r {
        (g - b) / d
    } else if hi == g {
        2.0 + (b - r) / d
    } else {
        4.0 + (r - g) / d
    };
    (h * 60.0).rem_euclid(360.0)
}

/// How far the hue of `a` is from that of `b`, degrees.
fn off(a: V3, b: V3) -> f64 {
    ((hue(a) - hue(b) + 180.0).rem_euclid(360.0) - 180.0).abs()
}

/// The mean colour of the box of `reach` pixels round `(x, y)`.
fn mean_at(img: &Rgb8, (x, y): (f64, f64), reach: i32) -> V3 {
    let (mut sum, mut n) = ([0.0; 3], 0.0);
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let p = img.px((x as i32 + dx) as usize, (y as i32 + dy) as usize);
            for c in 0..3 {
                sum[c] += f64::from(p[c]);
            }
            n += 1.0;
        }
    }
    sum.map(|v| v / n)
}

/// The words of frame `f` of `pic`, drawn without the world under them.
fn log_of(pic: &DivePicture, f: usize) -> DrawLog {
    let now = pic.now(f as f64 / f64::from(pic.fps()), [0.0; 3]);
    let mut log = DrawLog::new();
    pic.screen(&mut Img::new(W, H, 3), &mut log, &now, &now, &Tricks::default(), None);
    log
}

/// A frame is a pure function of its number: the same on one thread twice, on four at once, and from another picture of the
/// fight.
#[test]
fn frames_are_the_frame_number_alone() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<DivePicture>();
    let m = &recorded()[1];
    let pic = picture(m, art(m));
    assert_eq!(pic.nf(), 1830);
    let f = (m.clock.at(m.turns[2].hit()) * 30.0) as usize + 3;
    let a = pic.frame_logged(f);
    assert_eq!((a.0.w, a.0.h, a.0.c), (360, 640, 3));
    assert!(a == pic.frame_logged(f), "the same frame twice");
    let other = picture(m, art(m));
    on_threads(4, |i| {
        // each thread comes to it from another frame
        other.frame(f + 7 * i + 1);
        assert!(a == other.frame_logged(f), "the same frame on thread {i}");
    });
    assert!(pic.frame(5000) == pic.frame(1829), "past the end: the last frame");
    assert_eq!(picture(m, DiveArt { fps: 60, ..art(m) }).nf(), 3660);
    assert!(pic.cover_frame() == pic.frame((m.clock.bar * COVER * 30.0).round() as usize));
}

/// A real fight of each kind and number of fighters draws, from its first frame to its last.
#[test]
fn every_kind_of_fight_draws() {
    let all = pictures();
    on_threads(all.len(), |i| {
        let (m, pic) = &all[i];
        let beats = (0..m.clock.bars)
            .step_by(5)
            .map(|n| 4.0 * f64::from(n) + 0.7 * i as f64);
        let outs = m.outs.iter().flat_map(|o| [o.beat + 0.05, o.beat + 1.0, o.beat + 2.0]);
        let times = beats.chain(outs).map(|b| m.clock.at(b)).chain([0.0, 60.98]);
        for f in times.map(|t| (t * 30.0) as usize) {
            let img = pic.frame(f);
            let first = img.px(0, 0);
            assert!(
                img.data.chunks(3).any(|p| p != first),
                "{:?} frame {f}: one colour",
                m.kind
            );
        }
    });
}

/// Where the kit draws each fighter on the stage is where the camera puts it at the height it is drawn at (its bob
/// counted in), within 2 pixels.
#[test]
fn fighters_are_drawn_where_the_camera_puts_them() {
    let seen = AtomicUsize::new(0);
    let all = pictures();
    on_threads(all.len(), |i| {
        let (m, pic) = &all[i];
        let t = m.clock.at(m.turns[i % 5].hit() + 0.9);
        let now = pic.now((t * 30.0).round() / 30.0, [0.0; 3]);
        let balls: Vec<Ball> = pic.fighters.balls(now.tp, now.t).into_iter().map(|b| b.1).collect();
        let shot = Shot {
            balls: &balls,
            ..empty_shot(&now)
        };
        let place = pic.kit.draw(&shot, &Bare);
        // (one the close view leaves out of the frame is not drawn)
        let want: Vec<_> = (0..m.fighters.len())
            .filter_map(|f| pic.fighters.drawn3(f, now.tp).map(|b| (f, b)))
            .filter(|&(_, (at, r))| {
                let ((x, y), rp) = geo::on_screen(&now.view, at, r);
                dmath::hypot(x - x.clamp(0.0, W as f64), y - y.clamp(0.0, H as f64)) < rp
            })
            .collect();
        assert!(!want.is_empty() && place.balls.len() >= want.len(), "fight {i}");
        for (f, (at, r)) in want {
            let ((x, y), rp) = geo::on_screen(&now.view, at, r);
            let far = |b: &crate::boxlook::DrawnBall| (b.s.0 - x).abs() + (b.s.1 - y).abs();
            let b = (place.balls.iter())
                .min_by(|a, b| far(a).total_cmp(&far(b)))
                .expect("a ball");
            assert!(
                far(b) <= 3.0 && (b.rp - rp).abs() <= 1.0,
                "fight {i}: fighter {f} at {:?} r {}, wanted ({x:.1}, {y:.1}) r {rp:.1}",
                b.s,
                b.rp
            );
            seen.fetch_add(1, Ordering::Relaxed);
        }
    });
    assert!(seen.into_inner() > 40);
}

/// A game with nothing of its own: the kit's defaults.
struct Bare;
impl crate::boxlook::Hooks for Bare {}

/// The kit's frame of `now` with nothing in it.
fn empty_shot(now: &Now) -> Shot<'_> {
    Shot {
        t: now.t,
        view: now.view.clone(),
        rig: now.show.rig.clone(),
        surfaces: &[],
        solids: &[],
        people: &[],
        crowd: Default::default(),
        balls: &[],
        shatters: &[],
        sparks: &[],
        flares: None,
        particles: None,
        bursts: None,
        fringes: &[],
        post: PostNow::default(),
    }
}

/// The world of `pic` at the moment `now`, with nothing done to the picture as a whole.
fn painted(pic: &DivePicture, now: &Now, led: &Led) -> Rgb8 {
    pic.world(now, led, &pic.sheet(now), &Tricks::default(), None).0
}

/// The stage's top of `pic` as a frame at rest shows it, with `rings` under the fighters or with nothing on it: no ball,
/// no card, no bar.
pub(crate) fn bare_stage(pic: &DivePicture, t: f64, rings: bool) -> (Rgb8, Now) {
    let led = Led::rest(&pic.geo, t, pic.m.clock.beat(), pic.sides.map(v3));
    let now = pic.now(t, led.mean());
    let mut sheet = pic.boards.clone();
    pic.place.draw_rims(&mut sheet, now.pulse());
    if rings {
        pic.fighters.draw_rings(&mut sheet, now.tp, &pic.rings);
    }
    let scene = Scene {
        glints: Vec::new(),
        grey: None,
        parts: None,
        pics: pic.pictures(),
        place: &pic.place,
        sheet: &sheet,
        led: &led,
        now: &now,
        crowd: None,
        struck: &Struck::default(),
        rings: Vec::new(),
        balls: &[],
        open: 0.0,
        heat: Vec::new(),
        hold: Vec::new(),
    };
    let surfaces = pic.place.surfaces();
    let shot = Shot {
        surfaces: &surfaces,
        ..empty_shot(&now)
    };
    (pic.kit.draw(&shot, &scene).img, now)
}

/// Whether floor point `p` is on the stage and `by` from every edge of it.
fn well_on(geo: &Geo, p: (f64, f64), by: f64) -> bool {
    let round = [(-by, 0.0), (by, 0.0), (0.0, -by), (0.0, by)];
    round.iter().all(|d| geo.holds((p.0 + d.0, p.1 + d.1)))
}

/// The fighters' rings keep their side's hue all round, whichever coloured light falls on them.
#[test]
fn rings_read_in_their_sides_colours_all_round() {
    let m = &recorded()[2];
    let mut seen = 0;
    // gold against violet, and two sides whose rings are nearly the same
    for sides in [[[255, 214, 60], [176, 98, 255]], [[80, 220, 120], [70, 214, 150]]] {
        let mut art = art(m);
        art.rings[..2].copy_from_slice(&sides);
        let pic = picture(m, art);
        // before the first turn: everyone stands, nobody winds up
        let (img, now) = bare_stage(&pic, m.clock.bar + 0.1, true);
        for f in 0..m.fighters.len() {
            let ((x, y), r) = pic.fighters.ball(f, now.tp).expect("it stands");
            for k in 0..6 {
                let a = dmath::TAU * (f64::from(k) + 0.5) / 6.0;
                let mid = r * ring_mid();
                let (fx, fy) = (x + mid * dmath::cos(a), y + mid * dmath::sin(a));
                let p = now.view.to_screen(fx, fy, 0.0);
                if !well_on(&pic.geo, (fx, fy), 8.0) || p.0 < 2.0 || p.0 > 357.0 {
                    continue;
                }
                seen += 1;
                // the dither is a pattern of single pixels: the strongest of the small means round the point
                let vivid = |c: &V3| c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]);
                let got = [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]
                    .map(|d| mean_at(&img, (p.0 + d.0, p.1 + d.1), 1))
                    .into_iter()
                    .max_by(|a, b| vivid(a).total_cmp(&vivid(b)))
                    .expect("five of them");
                assert!(
                    off(got, pic.rings[f]) <= 20.0,
                    "fighter {f} point {k}: {got:?} is {:.0} degrees off its side",
                    off(got, pic.rings[f])
                );
            }
        }
    }
    assert!(seen > 40, "{seen} points looked at");
}

/// Whether everybody else is far enough off `(x, y)` in `others`, balls on the screen.
fn clear_of(others: &[OnScreen], s: (f64, f64)) -> bool {
    others
        .iter()
        .all(|((x, y), r)| dmath::hypot(s.0 - x, s.1 - y) > 1.15 * r + 2.0)
}

/// Where everybody but `who` is on the screen at `now`, those the crowd has too.
fn others(pic: &DivePicture, who: usize, now: &Now) -> Vec<OnScreen> {
    let rest = (0..pic.m.fighters.len()).filter(|&o| o != who);
    let on = rest.filter_map(|o| ball_on(&pic.fighters, &now.view, o, now.tp));
    let held = pic.crowd.balls(now.tp).into_iter();
    on.chain(held.map(|(_, b)| geo::on_screen(&now.view, b.at, Geo::BALL_R * b.scale)))
        .collect()
}

/// The rule from the first stills' review: on every hit's landing (and the 0.15 s after it) the finished frame still shows
/// who was hit: its side's colour round it, its own colour and its instrument in it, never a blank disc. Only now and then
/// what hits it, the ice round it or a number stands before it.
#[test]
fn a_hit_fighter_stays_who_it_is() {
    let (seen, hidden, all) = (AtomicUsize::new(0), AtomicUsize::new(0), pictures());
    on_threads(all.len(), |i| {
        let m = all[i].0;
        let own = [
            [200, 40, 40],
            [40, 150, 60],
            [40, 80, 200],
            [210, 110, 20],
            [120, 40, 190],
            [20, 140, 140],
        ];
        let colors = (0..m.fighters.len()).map(|f| own[f % own.len()]).collect();
        let pic = picture(m, DiveArt { colors, ..art(m) });
        for &(who, hit) in pic.fighters.hit_times().iter().step_by(11) {
            let f0 = (hit * 30.0).ceil() as usize;
            for f in [f0, f0 + 2, f0 + 4] {
                let now = pic.now(f as f64 / 30.0, [0.0; 3]);
                if now.tp < hit || now.tp >= hit + 0.15 {
                    continue;
                }
                let stood = pic.fighters.pose(who, now.tp).filter(|p| p.lift == 0.0);
                let (Some(_), Some((at, r))) = (stood, pic.fighters.ball3(who, now.tp)) else {
                    continue;
                };
                let ((x, y), rp) = geo::on_screen(&now.view, at, r);
                // (what floats over it, a sign or a number, is not looked at: only a clear ball is)
                if pic.geo.off((at.0, at.1)) > 0.0
                    || x < 1.4 * rp
                    || x > 358.0 - 1.4 * rp
                    || y < banner::TOP_BAR + 40.0
                    || !clear_of(&others(&pic, who, &now), (x, y))
                {
                    continue;
                }
                let img = pic.frame(f);
                let px = |x: f64, y: f64| v3([0, 1, 2].map(|c| img.px(x.round() as usize, y.round() as usize)[c]));
                // the ball: its own hue in the most of its inside, few pixels near white
                let (mut washed, mut own, mut all) = (0, 0, 0);
                for a in -9..=9 {
                    for b in -9..=9 {
                        let (a, b) = (f64::from(a) / 12.0, f64::from(b) / 12.0);
                        if a * a + b * b > 0.5 {
                            continue;
                        }
                        let p = px(x + a * rp, y + b * rp);
                        all += 1;
                        washed += usize::from(p.iter().all(|&v| v > 205.0));
                        // (the box inside is yellow: the instrument)
                        let gold = p[0] > p[2] + 60.0 && p[1] > p[2] + 40.0;
                        own += usize::from(off(p, pic.colors[who]) < 40.0 || gold);
                    }
                }
                if washed * 3 > all || own * 2 < all {
                    hidden.fetch_add(1, Ordering::Relaxed);
                }
                seen.fetch_add(1, Ordering::Relaxed);
            }
        }
    });
    let (seen, hidden) = (seen.into_inner(), hidden.into_inner());
    assert!(
        seen > 100 && hidden * 5 <= seen,
        "{seen} hit frames looked at, {hidden} hidden"
    );
}

/// The mover's ring is its side's colour also as it strikes: across the ring's own width white is only the thin edge. Only
/// now and then what it strikes with, or what is set up beside it, stands before the ring.
#[test]
fn a_strikers_ring_keeps_its_colour() {
    let (seen, hidden, all) = (AtomicUsize::new(0), AtomicUsize::new(0), pictures());
    on_threads(all.len(), |i| {
        let (_, pic) = &all[i];
        for (who, strike) in pic.fighters.strike_times().into_iter().step_by(9) {
            let f0 = (strike * 30.0).ceil() as usize;
            for f in [f0, f0 + 2, f0 + 5] {
                let t = f as f64 / 30.0;
                let now = pic.now(t, [0.0; 3]);
                let stood = pic.fighters.pose(who, now.tp).filter(|p| p.lift.abs() < 1.0);
                let (Some(_), Some((at, r))) = (stood, pic.fighters.ball3(who, now.tp)) else {
                    continue;
                };
                if now.tp < strike - 1e-6 || pic.rings[who] == [240.0; 3] {
                    continue;
                }
                let others = others(pic, who, &now);
                let img = painted(&pic, &now, &pic.led(t));
                // the ring's near half, a line of pixels across its width at each of eleven places
                let (mut own, mut white, mut all) = (0, 0, 0);
                for k in 1..12 {
                    let a = dmath::PI * f64::from(k) / 12.0;
                    let on = |out: f64| {
                        let (x, y) = (at.0 + r * out * dmath::cos(a), at.1 + r * out * dmath::sin(a));
                        now.view.to_screen(x, y, 0.0)
                    };
                    let mut line: Vec<(usize, usize)> = (0..20)
                        .map(|s| on(1.0 + 0.01 * f64::from(s)))
                        .filter(|s| s.0 >= 1.0 && s.0 < 359.0 && s.1 >= 153.0 && s.1 < 639.0)
                        .filter(|&s| clear_of(&others, s))
                        .map(|s| (s.0 as usize, s.1 as usize))
                        .collect();
                    line.dedup();
                    for (x, y) in line {
                        let p = v3([0, 1, 2].map(|c| img.px(x, y)[c]));
                        let (hi, lo) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
                        own += usize::from(off(p, pic.rings[who]) <= 25.0 && hi - lo > 110.0);
                        white += usize::from(lo > 165.0);
                        all += 1;
                    }
                }
                // (a ring another ball hides says nothing)
                if all < 25 {
                    continue;
                }
                // (the rest is the band's dark outline)
                if own * 2 < all || white * 4 > own {
                    hidden.fetch_add(1, Ordering::Relaxed);
                }
                seen.fetch_add(1, Ordering::Relaxed);
            }
        }
    });
    let (seen, hidden) = (seen.into_inner(), hidden.into_inner());
    assert!(
        seen > 70 && hidden * 4 <= seen,
        "{seen} strikes looked at, {hidden} hidden"
    );
}

/// A picture of the fight that has one of [`moves`], and that move's own act in it.
fn acts_of(slot: Slot) -> Vec<(&'static str, &'static Staged, u32)> {
    let its = moves().iter().filter(|m| m.1 == slot);
    its.map(|&(name, _, s, sn)| (name, s, sn)).collect()
}

/// No move whites out the picture: at most 6 % of its pixels are white as it lands, the lit squares of a fighter with a
/// white ring with them. Every fighter's ability and one of its specials.
#[test]
fn no_strike_whites_out_the_picture() {
    let abilities = acts_of(Slot::Ability).into_iter();
    let specials = (0..49).map(|i| acts_of([Slot::Lv2, Slot::Lv3, Slot::Low][i % 3]).swap_remove(i));
    let jobs: Vec<_> = abilities.chain(specials).collect();
    on_threads(jobs.len(), |k| {
        let (name, s, sn) = jobs[k];
        let act = s.cues.acts.iter().find(|a| a.sn == sn).expect("its act");
        let pic = picture(s.m, art(s.m));
        let img = pic.frame(((act.t_one + 0.04) * 30.0).round() as usize);
        let white = img.data.chunks(3).filter(|p| p.iter().all(|&v| v > 250)).count();
        let share = white as f64 / (img.w * img.h) as f64;
        assert!(share <= 0.06, "{name}: {:.1} % white: {:?}", share * 100.0, act.plays);
    });
}

/// A strike never paints over a standing fighter's ring: its band on the sheet is the same with the strikes and without
/// them (but for a shadow or a light that just touches it).
#[test]
fn a_strike_never_paints_over_a_ring() {
    let mut seen = 0;
    for (name, s, sn) in acts_of(Slot::Ability).into_iter().step_by(4) {
        let act = s.cues.acts.iter().find(|a| a.sn == sn).expect("its act");
        let pic = picture(s.m, art(s.m));
        for t in [0.02, 0.2].map(|d| act.t_one + d) {
            let now = pic.now(t, [0.0; 3]);
            let (with, _) = pic.sheet(&now);
            let mut bare = pic.marked(&now);
            pic.fighters.draw_rings(&mut bare, now.tp, &pic.rings);
            for (x, y) in pic.ringed(now.tp) {
                let mid = Geo::BALL_R * ring_mid();
                for a in 0..32 {
                    let a = f64::from(a) * dmath::TAU / 32.0;
                    let p = (x + mid * dmath::cos(a), y + mid * dmath::sin(a));
                    if pic.geo.holds(p) {
                        let q = (p.0 as usize, p.1 as usize);
                        let (with, bare) = (with.shown(q.0, q.1), bare.shown(q.0, q.1));
                        let far = with.iter().zip(&bare).map(|(a, b)| a.abs_diff(*b)).max();
                        assert!(far <= Some(4), "{name} at {t:.2}: {with:?} for {bare:?}");
                        seen += 1;
                    }
                }
            }
        }
    }
    assert!(seen > 1000, "{seen} points looked at");
}

/// Every word and box keeps inside the safe zone, and the play's own words (a special's name on its banner) off the floor
/// but for the odd one.
#[test]
fn words_keep_inside_the_safe_zone_and_off_the_floor() {
    let (mut words, mut names, mut on) = (0, 0, 0);
    for (m, pic) in pictures() {
        for f in (0..pic.nf()).step_by(12) {
            let v = pic.geo.view(cam_at(&pic.cam, f as f64 / 30.0), (0.0, 0.0));
            let floor = v.to_screen(0.0, 0.0, 0.0).1;
            for b in &log_of(pic, f).boxes {
                let over = crate::config::safe_overshoot(b.x0, b.y0, b.x1, b.y1);
                assert_eq!(over, 0, "{:?} frame {f}: {b:?} outside the safe zone", m.kind);
                words += 1;
                if b.kind == crate::ui::Kind::Caption {
                    names += 1;
                    on += usize::from(f64::from(b.y1) > floor + 1.0);
                }
            }
        }
    }
    assert!(words > 7_000 && names > 50, "{words} words, {names} names checked");
    // (where the camera has no room for the wall's strip a name stands over the stage's back row)
    assert!(on * 50 <= names, "{on} of {names} names over the floor");
}

/// [`landings`] says when each knocked out fighter is in the crowd's hands: a frame before it still flies, a frame after it
/// lies there.
#[test]
fn the_landings_are_the_pictures() {
    let mut all = 0;
    for s in few() {
        let crowd = Crowd::new(&s.cues, &s.geo);
        // (from the last bar on the line-up card has them all)
        let last = (f64::from(s.m.clock.bars) - 1.0) * s.m.clock.bar;
        for (who, t, shown) in landings(s.m).into_iter().filter(|l| l.2 < last) {
            assert!(
                shown > t && shown < t + 3.3 * s.m.clock.beat(),
                "{who}: {t:.3}, seen at {shown:.3}"
            );
            assert!(s.fighters.pose(who, shown - 0.02).is_some_and(|p| p.lift != 0.0));
            assert!(s.fighters.pose(who, shown + 0.001).is_none());
            assert!(crowd.balls(shown + 0.001).iter().any(|b| b.0 == who));
            all += 1;
        }
    }
    assert!(all > 80, "{all}");
}

/// The whole of `stage` with everyone of `m` on it, at `t`: the world without the screen's bar and cards, and without the
/// crowd, whose raised arms and phones stand before the stage's foot.
fn whole_stage(m: &Match, stage: StageMap, t: f64) -> (DivePicture, Now, Rgb8) {
    let mut m = m.clone();
    m.stage = stage;
    let mut pic = picture(&m, art(&m));
    pic.people.all.clear();
    let mut now = pic.now(t, [40.0, 20.0, 90.0]);
    now.view = pic.geo.view(pic.geo.whole(), (0.0, 0.0));
    let img = painted(&pic, &now, &pic.led(t));
    (pic, now, img)
}

/// The gold and orange lamps and the sun read as gold and orange in the finished picture, never olive.
#[test]
fn warm_lights_stay_warm() {
    // a fight of sides (gold on the left), and a Free For All (orange on the right)
    for (kind, lamps) in [(1, 0..3), (4, 3..6)] {
        let (pic, now, img) = whole_stage(&recorded()[kind], StageMap::square(7), 3.0);
        for l in &now.show.lamps[lamps] {
            // between the lens' hot middle and its edge
            let s = now.view.to_screen(l.at.0, l.at.1, l.at.2);
            let r = 0.68 * 13.0 * now.view.px_per_unit(l.at.0, l.at.1, l.at.2);
            for d in [(-r, 0.0), (r, 0.0), (0.0, 0.72 * r)] {
                let c = mean_at(&img, (s.0 + d.0, s.1 + d.1), 0);
                assert!(
                    (25.0..=50.0).contains(&hue(c)) && c[0] > 150.0,
                    "a lamp of fight {kind} at {s:?} + {d:?}: {c:?}, hue {:.0}",
                    hue(c)
                );
            }
        }
        let sun = pic.place.sun_at();
        let s = now.view.to_screen(sun.0, sun.1, sun.2);
        let c = mean_at(&img, (s.0, s.1 - 10.0), 1);
        assert!(
            (25.0..=52.0).contains(&hue(c)) && c[0] > 200.0,
            "the sun: {c:?}, hue {:.0}",
            hue(c)
        );
    }
}

/// The squares read as squares: on the empty stage of either size, neighbours differ by at least 4.5 of 255.
#[test]
fn neighbouring_squares_differ() {
    for n in [7, 8] {
        let mut m = recorded()[2].clone();
        m.stage = StageMap::square(n as u8);
        let pic = picture(&m, art(&m));
        let (img, now) = bare_stage(&pic, 0.0, false);
        let square = |c: i32, r: i32| {
            let (mut sum, mut count) = (0.0, 0.0);
            for j in 0..12 {
                for i in 0..12 {
                    let at = pic.geo.tc(
                        f64::from(c) + (f64::from(i) - 5.5) / 14.0,
                        f64::from(r) + (f64::from(j) - 5.5) / 14.0,
                    );
                    let s = now.view.to_screen(at.0, at.1, 0.0);
                    let p = img.px((s.0 as usize).min(W - 1), (s.1 as usize).min(H - 1));
                    sum += p.iter().map(|&v| f64::from(v)).sum::<f64>() / 3.0;
                    count += 1.0;
                }
            }
            sum / count
        };
        // against the mean of the two neighbours it stands between, so the light's own fall across the stage is out
        // (the edge squares have a warmer colour of their own)
        for r in 0..n - 1 {
            for c in 2..n - 2 {
                let mid = square(c, r);
                let sides = (square(c - 1, r) + square(c + 1, r)) / 2.0;
                let up = if (c + r) % 2 == 0 { mid - sides } else { sides - mid };
                assert!(up >= 4.5, "square ({c}, {r}): {mid:.1} between {sides:.1}");
            }
        }
    }
}

/// All the lamps' beams together lay at most 18 of 255 on what the bar's foot and the stage show, so no fighter is
/// washed out, until they cross on the winners; over the bar they are stronger. (Where a spotlight of the fight stands on
/// somebody they are to be seen.)
#[test]
fn beams_never_wash_out_a_fighter() {
    let mut over = 0.0f32;
    for (m, pic) in pictures() {
        let ko = pic.cues.ko().map_or(f64::INFINITY, |o| o.t);
        for k in (0..61).map(f64::from).filter(|&k| k < ko) {
            let now = pic.now(k, [40.0, 20.0, 90.0]);
            let spot = pic.cues.extras.spots.iter().any(|s| s.k.at(now.tp) > 0.0);
            let most = pic.place.beams_most(&now.view, &now.show, banner::TOP_BAR as usize..H);
            assert!(spot || most <= 18.001, "{:?} at {k}: a beam of {most}", m.kind);
            over = over.max(pic.place.beams_most(&now.view, &now.show, 0..90));
        }
    }
    assert!(over > 40.0, "the beams show against the sky: {over}");
}

/// What is set up on the stage is drawn: a frame with it differs from the same frame without it, for every kind of thing
/// there is in the fights.
#[test]
fn things_are_seen_on_the_finished_picture() {
    type Is = fn(&Thing) -> bool;
    let kinds: [(&str, Is); 8] = [
        ("fire", |k| matches!(k, Thing::Fire)),
        ("ice", |k| matches!(k, Thing::Ice)),
        ("a clamp", |k| matches!(k, Thing::Clamp)),
        ("a shield", |k| matches!(k, Thing::Shield)),
        ("a cable", |k| matches!(k, Thing::Cable { .. })),
        ("a kettle", |k| matches!(k, Thing::Kettle { .. })),
        ("a hive", |k| matches!(k, Thing::Hive)),
        ("a hat", |k| matches!(k, Thing::Hat)),
    ];
    for (name, is) in kinds {
        let with = few().find_map(|s| {
            let t = s
                .cues
                .extras
                .things
                .iter()
                .find(|t| is(&t.what) && t.k.over() - t.k.0[0].0 > 1.0)?;
            Some((s, t.k.0[0].0 + 0.6, t.clone()))
        });
        let (s, t, thing) = with.unwrap_or_else(|| panic!("{name} in the fights"));
        let mut pic = picture(s.m, art(s.m));
        let now = pic.now(t, [0.0; 3]);
        let a = painted(&pic, &now, &pic.led(t));
        Arc::make_mut(&mut pic.cues).extras.things.retain(|o| *o != thing);
        let b = painted(&pic, &now, &pic.led(t));
        let other = a.data.chunks(3).zip(b.data.chunks(3)).filter(|(a, b)| a != b).count();
        assert!(other > 40, "{name}: {other} pixels at {t:.2}");
    }
}

/// The festival shows in the whole-stage view of every square stage: a tree, the tents, the hanging speakers and the festoons
/// inside the frame and clear of the top bar, the footlights warm, a horn apart from its box.
#[test]
fn the_festival_stands_in_the_frame() {
    on_threads(4, |i| {
        let side = 5 + i as u8;
        let (pic, now, img) = whole_stage(&recorded()[1], StageMap::square(side), 3.0);
        let marks: Vec<_> = (pic.place.landmarks().into_iter())
            .map(|(what, p)| (what, now.view.to_screen(p.0, p.1, p.2)))
            .filter(|(_, s)| (1.0..359.0).contains(&s.0) && (1.0..639.0).contains(&s.1))
            .collect();
        // (the smallest stage fills the frame from side to side, and the LED wall of the largest hides the trees)
        let (beside, over) = (usize::from(side > 5), usize::from(side < 8));
        let least = [
            ("tree", over),
            ("tent", 2),
            ("speaker", 2 * beside),
            ("bulb", 12 * beside),
            ("footlight", 6),
        ];
        for (what, least) in least {
            // (the bar's rows)
            let clear = |s: &(f64, f64)| !(95.0..153.0).contains(&s.1);
            let n = marks.iter().filter(|m| m.0 == what && clear(&m.1)).count();
            assert!(n >= least, "{side}: {n} of a {what} in the frame, wanted {least}");
        }
        for (_, s) in marks.iter().filter(|m| m.0 == "footlight") {
            let c = mean_at(&img, *s, 0);
            assert!(
                c[0] >= c[1] && c[1] > c[2] && c[0] > 100.0,
                "{side}: a footlight at {s:?} is {c:?}"
            );
        }
        // each horn against its own box's dark cone, on the boxes inside the frame's sides
        let sum = |s: (f64, f64)| mean_at(&img, s, 0).iter().sum::<f64>();
        let pairs = marks.windows(2).filter(|w| w[0].0 == "horn" && w[1].0 == "box");
        let horns = pairs.filter(|w| sum(w[0].1) > sum(w[1].1) + 25.0).count();
        assert!(horns >= 4 * beside, "{side}: {horns} horns show on their boxes");
    });
}

/// Whatever shines round it, the stage stays the brightest thing: the sky's strip and the ground beside the stage are darker
/// than the boards.
#[test]
fn the_stage_is_the_brightest_thing() {
    let squares = [5, 8].map(StageMap::square).into_iter();
    let stages: Vec<StageMap> = squares.chain(READY.iter().map(|r| r.map())).collect();
    let beside = AtomicUsize::new(0);
    on_threads(2 * stages.len(), |i| {
        let (map, kind) = (&stages[i / 2], [1, 4][i % 2]);
        let (pic, now, img) = whole_stage(&recorded()[kind], map.clone(), 3.0);
        let name = map.rows().join("/");
        let luma = |s: (f64, f64)| {
            let p = mean_at(&img, s, 0);
            0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]
        };
        let mean = |all: Vec<f64>| all.iter().sum::<f64>() / all.len() as f64;
        let balls: Vec<_> = (0..pic.m.fighters.len())
            .filter_map(|f| ball_on(&pic.fighters, &now.view, f, now.tp))
            .collect();
        // the frame's own points, and where on the stage's level and on the field's they are
        let edge = pic.geo.wall_box(&now.view);
        let points = (0..36 * 48).map(|k| (f64::from(k % 36) * 10.0 + 4.5, f64::from(k / 36) * 10.0 + 160.5));
        let points = points.filter(|s| s.1 > edge.3 + 4.0 && clear_of(&balls, *s));
        let (mut boards, mut ground) = (Vec::new(), Vec::new());
        for s in points {
            let Some(p) = now.view.to_plane(s.0, s.1, 0.0) else {
                continue;
            };
            let beside = (0.0..pic.geo.depth()).contains(&p.1) && !(pic.geo.x0..pic.geo.x1()).contains(&p.0);
            if well_on(&pic.geo, p, 20.0) {
                boards.push(luma(s));
            } else if beside && pic.geo.off(p) > 40.0 {
                ground.push(luma(s));
            }
        }
        let stage = mean(boards);
        // (from close to a wide stage the LED wall hides the sky)
        if edge.1 > 20.0 {
            let sky = (0..900).map(|k| (f64::from(k % 30), f64::from(k / 30)));
            let sky = mean(
                sky.map(|(i, j)| luma((40.0 + 9.6 * i, 1.0 + (edge.1 - 5.0) * j / 30.0)))
                    .collect(),
            );
            assert!(
                sky < 0.85 * stage,
                "{name}: the sky {sky:.0} against the stage {stage:.0}"
            );
        }
        if ground.len() > 60 {
            let ground = mean(ground);
            assert!(
                ground < 0.5 * stage,
                "{name}: the ground {ground:.0} against the stage {stage:.0}"
            );
            beside.fetch_add(1, Ordering::Relaxed);
        }
    });
    assert!(beside.into_inner() > 4, "the ground beside the stage was looked at");
}
