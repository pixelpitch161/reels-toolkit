//! What a show is told is what the record says, for every kit's match in the page tests' sample; the picture's clock
//! round a hit; the shared hit; and the paper that bends, moves and tears. How anything looks is not tested.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use bf_barfight::kit::Form;
use bf_barfight::world::StatusKind;
use bf_barfight::{HitKind, Match, Play};

use super::fx::Warp;
use super::geom::{P, dist};
use super::scene::{self, On, Shot, Strike};
use super::*;
use crate::page::camera::lands;
use crate::page::lit::World;
use crate::page::look_tests::fast_lights_out;
use crate::page::tests::{MATCHES, art, name, on_every_core, picture_of};
use crate::page::{BarPicture, Draw};

fn nothing(_: &mut Fx, _: &Strike) {}

/// A show that draws no more than what every hit has in common.
static BARE: Show = Show {
    ordinary: Act::new(nothing),
    lv2: Act::new(nothing),
    lv3: Act::new(nothing),
    low: Act::new(nothing),
    wears: None,
};

/// The picture of the match `m`, both sides' attacks drawn by [`BARE`].
fn shown(m: &Match) -> BarPicture {
    let mut art = art(30);
    art.shows = Shows([&BARE, &BARE]);
    picture_of(Arc::new(m.clone()), art)
}

/// The page seen whole.
const WHOLE: (f64, f64, f64) = (360.0, 196.0, 0.5);

/// Every turn of the sample somebody shot in, at the picture's time `at(its one, a beat)`, as its show is told it.
fn told(m: &Match, pic: &BarPicture, at: impl Fn(f64, f64) -> f64) -> Vec<(usize, f64, Strike)> {
    (0..m.turns.len())
        .filter_map(|k| {
            let p = at(m.turns[k].t_one, m.clock.bar / 4.0);
            let d = Draw { pic, p, view: WHOLE };
            scene::strike(&d, p, k, None, scene::unit(&d)).map(|s| (k, p, s))
        })
        .collect()
}

fn finite(p: P) -> bool {
    p.0.is_finite() && p.1.is_finite()
}

/// Its hits are the record's, each seen from the moment it lands; what flies starts at its shooter, is on the end of its
/// way as it lands, and lands on what the record has there. (In every third match: each takes a picture of its own.)
#[test]
fn a_strike_is_the_record() {
    on_every_core(MATCHES.len() / 3, |i| {
        let m = &MATCHES[3 * i];
        let pic = shown(m);
        for beats in [-4.0, -1.7, -0.2, 0.0, 0.5, 2.6] {
            for (k, p, s) in told(m, &pic, |one, beat| one + beats * beat) {
                let turn = &m.turns[k];
                let what = format!("{}, turn {} at {beats}", name(m), turn.n);
                assert!((s.b - beats).abs() < 1e-9 && finite(s.me) && finite(s.to), "{what}");
                let mine: Vec<_> = turn.hits.iter().filter(|h| h.from_turn == turn.n).collect();
                assert_eq!(s.blows.len(), mine.len(), "{what}");
                for (b, h) in s.blows.iter().zip(mine) {
                    // (a ball that is knocked away is gone too)
                    assert_eq!((b.ball, b.landed()), (h.ball, h.t <= p), "{what}");
                    assert!(b.popped == (h.popped || b.knocked), "{what}: {b:?}");
                    assert!((b.age - (p - h.t)).abs() < 1e-12, "{what}");
                    let out = dist(b.rim, b.at);
                    assert!(out < 1e-9 || (out - 1.0).abs() < 1e-9, "{what}: its rim is {out} off");
                }
                for shot in &s.shots {
                    assert!((0.0..=1.0).contains(&shot.u) && finite(shot.head), "{what}: {shot:?}");
                    assert_eq!(shot.flies(), shot.gone >= 0.0 && shot.age < 0.0, "{what}");
                    if shot.gone < 0.0 && !shot.from_hit {
                        assert!(dist(shot.head, s.me) < 1.6, "{what}: it waits {:?} off", shot.head);
                    }
                    if shot.age.abs() < 1e-9 {
                        let off = dist(shot.head, shot.at(1.0).0);
                        assert!(off < 1e-6, "{what}: it lands {off} balls off");
                    }
                    lands(&s, shot, &what);
                }
            }
        }
    });

    /// What the shot lands on is in the strike's hits where it says so.
    fn lands(s: &Strike, shot: &Shot, what: &str) {
        let (to, _) = shot.at(1.0);
        let then = |b: &&Blow| (b.age - shot.age).abs() < 1e-6 && dist(b.at, to) < 1.6;
        match shot.on {
            On::Ball | On::Dome => {
                let b = s.blows.iter().find(then);
                let b = b.unwrap_or_else(|| panic!("{what}: nothing is hit at {to:?}"));
                assert_eq!(b.shielded, shot.on == On::Dome, "{what}");
            }
            On::Note | On::Page => {}
        }
    }
}

/// What a ball wears goes with a ball that a later act carries off and comes back with it, and is gone while the act has
/// the ball swallowed. A show that does without the launch says so for its own turn.
#[test]
fn what_a_ball_wears_goes_where_the_ball_goes() {
    static AT: Mutex<Vec<P>> = Mutex::new(Vec::new());
    static SIZE: AtomicUsize = AtomicUsize::new(100);
    static WORN: Show = Show {
        ordinary: Act::new(|fx, s| {
            fx.no_launch();
            for b in s.foes.iter().chain(&s.mates) {
                let size = SIZE.load(Ordering::Relaxed) as f64 / 100.0;
                let off = (3.0, -2.0);
                fx.pose(
                    b.ball,
                    Pose {
                        off,
                        size,
                        ..Pose::REST
                    },
                );
            }
        }),
        lv2: Act::new(nothing),
        lv3: Act::new(nothing),
        low: Act::new(nothing),
        wears: Some(|_, w| AT.lock().unwrap().push(w.at)),
    };
    let ordinary = |m: &Match, k: usize| m.turns.get(k).is_some_and(|t| matches!(t.play, Play::Shot));
    let given = |m: &Match, k: usize| {
        (m.turns[k].status.iter())
            .find(|st| st.what == StatusKind::Pending)
            .cloned()
    };
    let (m, k, st) = (MATCHES.iter())
        .find_map(|m| {
            let k = (0..m.turns.len()).find(|&k| ordinary(m, k) && given(m, k).is_some())?;
            Some((m, k, given(m, k)?))
        })
        .expect("a shot that leaves a charge");
    let mut art = art(30);
    art.shows = Shows([&WORN, &WORN]);
    let pic = picture_of(Arc::new(m.clone()), art);
    let p = st.t + 0.2 * m.clock.bar;
    let d = Draw {
        pic: &pic,
        p,
        view: WHOLE,
    };
    let seen = |size: usize| {
        SIZE.store(size, Ordering::Relaxed);
        AT.lock().unwrap().clear();
        let struck = show::gather(&d, p, (0.0, 0.0));
        assert!(struck.unlaunched.contains(&k) && !struck.unlaunched.contains(&(k + 1)));
        AT.lock().unwrap().clone()
    };
    let (b, u) = (&m.balls[st.ball], scene::unit(&d));
    let (at, to) = (seen(100), (b.x / u + 3.0, b.y / u - 2.0));
    // (the blow that left it still shakes the ball by a hair)
    assert!(at.len() == 1 && dist(at[0], to) < 0.05, "{at:?}, its ball is at {to:?}");
    assert_eq!(seen(10), [], "it stands on the empty mat");
}

/// A charge that an attack left on a ball ends as it goes off, in a later turn, or with its ball: not with another blow of
/// the turn that left it, the note of a chord or a second shot.
#[test]
fn a_charge_lasts_until_it_goes_off() {
    let (mut left, mut struck_again) = (0, 0);
    for m in MATCHES.iter() {
        for (k, turn) in m.turns.iter().enumerate() {
            for st in turn.status.iter().filter(|st| st.what == StatusKind::Pending) {
                let on_it = |t: &&bf_barfight::Hit| t.ball == st.ball && t.t >= st.t;
                let goes = (m.turns[k..].iter().flat_map(|t| &t.hits).filter(on_it))
                    .find(|h| h.popped || h.kind == HitKind::GoesOff && h.from_turn == turn.n)
                    .map(|h| h.t);
                let end = scene::ends(m, k, st.ball, Wear::Left, st.t).map(|(t, _)| t);
                assert_eq!(end, goes, "{}, turn {}", name(m), turn.n);
                left += 1;
                struck_again += turn.hits.iter().filter(on_it).filter(|h| h.t > st.t).count();
            }
        }
    }
    assert!(
        left > 20 && struck_again > 0,
        "{left} charges, {struck_again} blows after them in their own turn"
    );
}

/// The front of a wave is at each ball it hits itself on that ball's own hit, on both sides, and only ever runs on (in
/// every other match with a wave). A wave that comes down on them twice, the Bass Trombone's SO SORRY., has no one front.
#[test]
fn a_waves_front_meets_every_ball_on_its_hit() {
    let met = AtomicUsize::new(0);
    let wave = |play: &Play| matches!(play, Play::Special { form: Form::Wave, .. });
    let waves: Vec<&Match> = (MATCHES.iter())
        .filter(|m| m.turns.iter().any(|turn| wave(&turn.play)))
        .step_by(2)
        .collect();
    on_every_core(waves.len(), |i| {
        let m = waves[i];
        let pic = shown(m);
        for slot in 0..4 {
            for (k, _, s) in told(m, &pic, |one, beat| one + 0.5 * slot as f64 * beat) {
                let own = || s.blows.iter().filter(|b| b.kind == HitKind::Own);
                let twice = own().any(|b| own().any(|o| o.ball == b.ball && o.slot != b.slot));
                if !wave(&m.turns[k].play) || twice {
                    continue;
                }
                for b in (s.blows.iter()).filter(|b| b.slot == slot && b.kind == HitKind::Own) {
                    let off = s.front(b.at.1, 7.0) - b.at.0;
                    assert!(
                        off.abs() < 0.1,
                        "{}, turn {k}: {off} balls off ball {}",
                        name(m),
                        b.ball
                    );
                    met.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
        let at = |beats: f64| told(m, &pic, move |one, beat| one + beats * beat);
        for ((_, _, before), (_, _, after)) in at(-1.0).iter().zip(&at(1.0)) {
            let gone = (after.front(8.0, 7.0) - before.front(8.0, 7.0)) * after.dir();
            assert!((gone - 14.0).abs() < 1e-6, "{}: it ran {gone} balls", name(m));
        }
    });
    let met = met.into_inner();
    assert!(met > 10, "{met} balls met");
}

/// The picture stands still from the one for a sixteenth, runs at twice its pace for the next one and is the video again
/// from the next eighth.
#[test]
fn the_picture_catches_up_after_a_hit() {
    let mut stops = 0;
    for m in MATCHES.iter().step_by(7) {
        let pic = picture_of(Arc::new(m.clone()), art(30));
        let stop = m.clock.bar / 16.0;
        for turn in m.turns.iter().filter(|t| lands(t)) {
            let at = |u: f64| pic.clock(turn.t_one + u * stop) - turn.t_one;
            assert!(at(0.0).abs() < 1e-12 && at(0.99).abs() < 1e-12, "{}", name(m));
            for (u, p) in [(1.0, 0.0), (1.5, 1.0), (2.0, 2.0), (2.5, 2.5)] {
                assert!((at(u) - p * stop).abs() < 1e-9, "{}: {u} stops in", name(m));
            }
            stops += 1;
        }
        let mut last = 0.0;
        for f in 0..pic.nf() {
            let t = f as f64 / 30.0;
            let p = pic.clock(t);
            assert!(p >= last && p <= t, "{}: {p} at {t}", name(m));
            last = p;
        }
    }
    assert!(stops > 40, "{stops} stops in the sample");
}

/// The shared hit is there from the frame of the hit on and not before, with its light.
#[test]
fn a_hit_shows_on_its_hit() {
    let mut found = 0;
    for m in MATCHES.iter().step_by(5) {
        let pic = shown(m);
        for (k, turn) in m.turns.iter().enumerate() {
            let d = |p: f64| Draw {
                pic: &pic,
                p,
                view: WHOLE,
            };
            let things = |p: f64| {
                let out = gather(&d(p), p, (0.0, 0.0));
                (out.air.len() + usize::from(out.behind.is_some()), out.lamps.len())
            };
            // (what stands from the turns before is on both sides of the one)
            let first = turn.hits.iter().find(|h| h.from_turn == turn.n && h.t == turn.t_one);
            let (before, now) = (things(turn.t_one - 1e-3), things(turn.t_one));
            if first.is_some() {
                // (what stood in the air from the turn before may end just here)
                assert!(
                    now.0 > 0 && now.1 > before.1,
                    "{}, turn {k}: {before:?} {now:?}",
                    name(m)
                );
                found += 1;
            }
        }
    }
    assert!(found > 60, "{found} in the sample");
}

/// How dark a lights-out has the room is its show's to say: the old drawing's dark is a stub's alone.
#[test]
fn a_lights_outs_dark_is_its_shows() {
    static DARK: Show = Show {
        low: Act::new(|fx, _| fx.dim(1.0)),
        ..Show::STUB
    };
    let (m, k) = fast_lights_out();
    let dark = |show: &'static Show| {
        let mut art = art(30);
        art.shows = Shows([show, show]);
        let pic = picture_of(m.clone(), art);
        let d = Draw {
            pic: &pic,
            p: m.turns[k].t_one,
            view: WHOLE,
        };
        World::new(&d, None).dim
    };
    assert_eq!([&Show::STUB, &BARE, &DARK].map(dark), [1.0, 0.0, 1.0]);
}

/// HP that comes back in a turn a show draws is the show's to draw: it is told of it, and the old drawing leaves it out.
#[test]
fn a_heal_is_its_shows() {
    let mut heals = 0;
    let healed =
        |m: &&Match| (m.turns.iter().flat_map(|turn| &turn.status)).any(|st| matches!(st.what, StatusKind::Healed(_)));
    for m in MATCHES.iter().filter(healed).take(3) {
        let (pic, old) = (shown(m), picture_of(Arc::new(m.clone()), art(30)));
        for (k, turn) in m.turns.iter().enumerate() {
            for st in (turn.status.iter()).filter(|st| matches!(st.what, StatusKind::Healed(_))) {
                let p = st.t + 0.01;
                let draws = |pic: &BarPicture| {
                    let d = Draw { pic, p, view: WHOLE };
                    gather(&d, p, (0.0, 0.0)).wears(st.ball, st.t)
                };
                assert_eq!([draws(&pic), draws(&old)], [true, false], "{}, turn {k}", name(m));
                let d = Draw {
                    pic: &pic,
                    p,
                    view: WHOLE,
                };
                let s = scene::strike(&d, p, k, None, scene::unit(&d)).expect("a turn with a shooter");
                let given = |g: &scene::Given| g.ball == st.ball && g.what == Wear::Healed && g.age > 0.0;
                assert!(s.given.iter().any(given), "{}, turn {k}", name(m));
                heals += 1;
            }
        }
    }
    assert!(heals > 0, "no heal in the sample");
}

fn eye() -> Eye {
    Eye {
        rp: 26.0,
        ox: 20.0,
        oy: 40.0,
    }
}

/// How the paper stands at the page point `p` (in balls) with `warps` in it, the lamp straight over it.
fn at(warps: Vec<Warp>, p: P) -> Option<struck::Swell> {
    let mut fx = Fx::new(eye(), (0.0, 0.0));
    fx.out.warps = warps;
    fx.done(22.0)
        .swells([0.0, 0.0, 1.0])
        .and_then(|s| s.at(p.0 * 22.0, p.1 * 22.0))
}

/// A moved piece of the page shows what is printed where it came from, leaves the desk bare behind it, covers what it
/// lies on and changes nothing else; in its place it is the page.
#[test]
fn a_piece_of_the_page_moves_with_its_print() {
    let square = vec![(2.0, 2.0), (4.0, 2.0), (4.0, 4.0), (2.0, 4.0)];
    let moved = || vec![Warp::Piece(square.clone(), 0.0, (1.5, 0.0))];
    let on = at(moved(), (4.5, 3.0)).expect("the piece lies here");
    assert!(
        !on.gone && (on.by.0 + 1.5 * 22.0).abs() < 1e-9 && on.by.1.abs() < 1e-9,
        "{on:?}"
    );
    assert!(at(moved(), (2.5, 3.0)).expect("it is gone from here").gone);
    assert_eq!(at(moved(), (7.0, 3.0)), None);
    // turned about its middle: its corner comes from another
    let turned = at(
        vec![Warp::Piece(square.clone(), geom::PI / 2.0, (0.0, 0.0))],
        (2.5, 2.5),
    )
    .expect("it lies here");
    assert!(
        (turned.by.0 - 0.0).abs() < 1e-6 && (turned.by.1 - 22.0).abs() < 1e-6,
        "{turned:?}"
    );
    let rest = at(vec![Warp::Piece(square, 0.0, (0.0, 0.0))], (2.01, 3.0)).expect("it lies in its place");
    assert_eq!((rest.by, rest.lit, rest.gone), ((0.0, 0.0), 1.0, false));
}

/// A ridge and a ripple bend the paper where they are and leave it flat beyond.
#[test]
fn the_paper_bends_only_under_its_waves() {
    let fold = || vec![Warp::Fold(vec![(0.0, 3.0), (6.0, 3.0)], 1.0, 1.0)];
    assert!(at(fold(), (3.0, 3.5)).is_some_and(|s| !s.gone && s.lit < 1.0));
    assert_eq!(at(fold(), (3.0, 4.2)), None);
    // (one that is bent is as high where its line turns as beside it)
    let bent = || {
        vec![Warp::Fold(
            vec![(0.0, 3.0), (3.0, 3.0), (3.0, 3.0), (6.0, 3.0)],
            1.0,
            1.0,
        )]
    };
    for x in [0.2, 2.9, 3.0, 3.1, 5.0] {
        let (one, two) = (at(bent(), (x, 3.5)), at(fold(), (x, 3.5)));
        let (one, two) = (one.expect("in the fold"), two.expect("in the fold"));
        assert!(
            dist(one.by, two.by) < 1e-9 && (one.lit - two.lit).abs() < 1e-9,
            "at {x}"
        );
    }
    let mut fx = Fx::new(eye(), (0.0, 0.0));
    fx.ripple((3.0, 3.0), 2.0, 0.8, 2.0, 0.4);
    let s = fx.done(22.0).swells([0.0, 0.0, 1.0]).expect("a ripple");
    assert!((10..20).any(|i| s.at((3.0 + 0.1 * f64::from(i)) * 22.0, 3.0 * 22.0).is_some()));
    assert_eq!(s.at(5.2 * 22.0, 3.0 * 22.0), None, "the ring has not come this far");
    assert_eq!(s.at(3.1 * 22.0, 3.0 * 22.0), None, "the last ring has gone by here");
}

/// A see-through stroke is one coat, also where its parts meet and where it crosses itself; a stain lets the print
/// through where paint covers it.
#[test]
fn a_stroke_is_one_coat_and_a_stain_soaks_in() {
    let mut fx = Fx::new(eye(), (0.0, 0.0));
    let eight = [(2.0, 2.0), (6.0, 6.0), (6.0, 2.0), (2.0, 6.0), (2.0, 2.0)];
    fx.paper().stroke(&eight, 0.6, 0.6, [200.0, 40.0, 40.0], 0.5);
    fx.stain().disc((4.0, 4.0), 3.0, [240.0, 170.0, 60.0], 1.0);
    let out = fx.done(22.0);
    let (paint, stain) = (out.paper.expect("a stroke"), out.stain.expect("a stain"));
    let mut on = 0;
    for y in 0..300 {
        for x in 0..300 {
            let a = paint.cover(x, y);
            assert!(a == 0.0 || (a - 0.5).abs() < 1e-6, "{a} at {x}, {y}");
            on += usize::from(a > 0.0);
        }
    }
    assert!(on > 2000, "{on} pixels painted");
    let (x, y) = eye().at((4.0, 2.0));
    let through = |under: Col| stain.through(x as usize, y as usize, under);
    assert_eq!(through([0.0; 3]), [0.0; 3], "ink under a stain stays ink");
    let white = through([255.0; 3]);
    assert!((white[2] - 60.0).abs() < 1.0, "white paper takes its colour: {white:?}");
}
