//! The 17 special shapes' tests: each form on a small fixed world, the rulings the forms' tests do not reach, and every
//! fighter's specials on real pages.

use super::*;
use crate::Side::{self, A, B};
use crate::flight;
use crate::kit::{Attack, Flight, Form, KITS, Landing, Level, Trick, kit};
use crate::page::{CoverGrid, CoverPiece, Owner, PieceKind};
use crate::shot::{PlannedBite, PlannedHit, fire};
use crate::world::{BallState, Pending, StatusKind, apply};
use Flight::{Curve, Homing, Straight};
use bf_core::dmath;

/// Side A's shooter in most worlds here, as in the normal shot's tests: on the cell row y 321, so a level shot to
/// the right puts its points on cells' middles (x 143, its rim, then 145, 147 and on) and touches a ball on that
/// row whose middle has an even x 21 short of its middle: at 379 for a ball at 400.
const SHOOTER: [f64; 2] = [121.0, 321.0];

/// Who lands the plans: side A in turn 7, on purpose.
const OWNER: Owner = Owner {
    side: A,
    turn: 7,
    on_purpose: true,
};

/// A ball of `side` with 333 HP at `at`.
fn ball(side: Side, idx: u8, [x, y]: [f64; 2]) -> BallState {
    BallState {
        side,
        idx,
        x,
        y,
        hp: 333.0,
        hp0: 333.0,
        shield: false,
        frozen: false,
        weakened: false,
        pending: Vec::new(),
    }
}

/// A world of `balls` on a page with `cover`.
fn world(balls: Vec<BallState>, cover: &[CoverPiece]) -> World {
    World {
        balls,
        cover: CoverGrid::from_pieces(cover),
    }
}

/// A note head of size `s` on (`x`, `y`), as the page prints them.
fn head(x: f64, y: f64, s: f64) -> CoverPiece {
    CoverPiece {
        kind: PieceKind::NoteHead,
        x,
        y,
        s,
        rot: 0.0,
    }
}

/// A kit whose normal attack flies `flight` and lands a plain hit (its specials are Trumpet's: the tests hand
/// `fire_special` the special they fire).
fn kit_of(flight: Flight) -> Kit {
    let attack = Attack {
        name: "TEST",
        flight,
        landing: Landing::Plain,
        hits: 1,
    };
    Kit {
        fighter: "TEST",
        attack,
        ..*kit("TRUMPET").expect("Trumpet's kit")
    }
}

/// A special of `form` and `count`: an LV2 at power 1 that neither passes cover nor weakens.
fn special(form: Form, count: u8) -> Special {
    Special {
        level: Level::Lv2,
        name: "TEST",
        form,
        count,
        power: 1.0,
        ignore_cover: false,
        weaken: false,
        trick: None,
    }
}

/// The special `fighter` has at `level`.
fn real(fighter: &str, level: Level) -> &'static Special {
    let k = kit(fighter).unwrap_or_else(|| panic!("no kit {fighter}"));
    k.specials.iter().find(|s| s.level == level).expect("every level")
}

/// `sp` fired by ball 0 in the first shape of `kit`'s flight at `aim`, with nothing to copy or give back.
fn plan(w: &World, kit: &Kit, sp: &Special, dmg: f64, aim: [f64; 2]) -> Planned {
    fire_special(w, 0, kit, sp, dmg, 0, aim, &SpecialCtx::default()).expect("it has something to work on")
}

/// The plan's hits as (slot, ball, damage).
fn hits(p: &Planned) -> Vec<(u8, usize, f64)> {
    p.hits.iter().map(|h| (h.slot, h.ball, h.damage)).collect()
}

/// Asserts the plan's hits are `want` as (slot, ball, damage), the damages but for rounding.
fn assert_hits(p: &Planned, want: &[(u8, usize, f64)]) {
    let got = hits(p);
    let alike = got.len() == want.len()
        && (got.iter().zip(want)).all(|(g, w)| g.0 == w.0 && g.1 == w.1 && (g.2 - w.2).abs() < 1e-9);
    assert!(alike, "{got:?}\n!= {want:?}");
}

/// The plan's bites as (slot, radius).
fn bites(p: &Planned) -> Vec<(u8, f64)> {
    p.bites.iter().map(|b| (b.slot, b.r)).collect()
}

/// Asserts the plan's marks are `want` as (slot, middle, radius), the middles but for rounding.
fn assert_marks(p: &Planned, want: &[(u8, [f64; 2], f64)]) {
    let got: Vec<_> = p.marks.iter().map(|m| (m.slot, [m.x, m.y], m.r)).collect();
    let alike =
        got.len() == want.len() && (got.iter().zip(want)).all(|(g, w)| g.0 == w.0 && same(g.1, w.1) && g.2 == w.2);
    assert!(alike, "{got:?}\n!= {want:?}");
}

/// Where a hit lands.
fn hit_at(h: &PlannedHit) -> [f64; 2] {
    [h.x, h.y]
}

/// Where a bite is.
fn bite_at(b: &PlannedBite) -> [f64; 2] {
    [b.x, b.y]
}

/// The last point of a path.
fn end(path: &flight::Path) -> [f64; 2] {
    *path.pts.last().expect("a path has points")
}

/// The distance between two points.
fn gap(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1])).sqrt()
}

/// Whether two points are one but for rounding.
fn same(a: [f64; 2], b: [f64; 2]) -> bool {
    gap(a, b) < 1e-9
}

/// Two shots fly the fighter's own flight down one way and land on beats one and two, the eighths 0 and 2, 0.9 D
/// each times `dmg`, each shot its own trace; their mark is left once. Cover in the way takes both: a bite of 12
/// on each of the two eighths.
#[test]
fn two_shots_on_beats_one_and_two() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(B, 0, [400.0, 321.0]),
        ball(B, 1, [600.0, 321.0]),
    ];
    let w = world(balls, &[]);
    let two = special(Form::TwoShots, 2);
    let p = plan(&w, &kit_of(Straight), &two, 2.0, [400.0, 321.0]);
    assert_hits(&p, &[(0, 1, 0.9 * 130.0 * 2.0), (2, 1, 0.9 * 130.0 * 2.0)]);
    assert!(p.hits.iter().all(|h| same(hit_at(h), [379.0, 321.0])), "{:?}", p.hits);
    let traces: Vec<_> = p.traces.iter().map(|t| (t.flight, t.contacts.clone())).collect();
    assert_eq!(traces, [(Straight, vec![(1.0, 0)]), (Straight, vec![(1.0, 2)])]);
    assert!(same(end(&p.traces[1].path), [379.0, 321.0]));
    assert_marks(&p, &[(0, [379.0, 321.0], 16.0)]);
    assert!(p.bites.is_empty() && p.status.is_empty() && p.pending.is_empty() && p.writes.is_empty());

    // the fighter's own flight
    let p = plan(&w, &kit_of(Curve), &two, 1.0, [400.0, 321.0]);
    assert_hits(&p, &[(0, 1, 117.0), (2, 1, 117.0)]);
    assert!(p.traces.iter().all(|t| t.flight == Curve));

    let w = world(
        vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])],
        &[head(261.0, 321.0, 0.8)],
    );
    let p = plan(&w, &kit_of(Straight), &two, 1.0, [400.0, 321.0]);
    assert!(p.hits.is_empty());
    assert_eq!(bites(&p), [(0, 12.0), (2, 12.0)]);
    assert!(
        p.bites.iter().all(|b| same(bite_at(b), [241.0, 321.0])),
        "{:?}",
        p.bites
    );
}

/// Three shots land one a beat, on the eighths 0, 2 and 4, 0.7 D each.
#[test]
fn three_shots_one_a_beat() {
    let w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    let p = plan(
        &w,
        &kit_of(Straight),
        &special(Form::ThreeShots, 3),
        1.0,
        [400.0, 321.0],
    );
    let each = 0.7 * 130.0;
    assert_hits(&p, &[(0, 1, each), (2, 1, each), (4, 1, each)]);
    let slots: Vec<_> = p.traces.iter().map(|t| t.contacts.clone()).collect();
    assert_eq!(slots, [[(1.0, 0)], [(1.0, 2)], [(1.0, 4)]]);
}

/// Many shots are `count` shots of 0.35 D: four land one a beat (eighths 0, 2, 4 and 6), eight one an eighth (0 to
/// 7).
#[test]
fn many_shots_on_beats_or_eighths() {
    let w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    let each = 0.35 * 130.0;
    let four = plan(&w, &kit_of(Straight), &special(Form::ManyShots, 4), 1.0, [400.0, 321.0]);
    assert_hits(&four, &[(0, 1, each), (2, 1, each), (4, 1, each), (6, 1, each)]);
    let eight = plan(&w, &kit_of(Straight), &special(Form::ManyShots, 8), 1.0, [400.0, 321.0]);
    let want: Vec<_> = (0..8).map(|slot| (slot, 1, each)).collect();
    assert_hits(&eight, &want);
    assert_eq!(eight.traces.len(), 8);
}

/// A big ring goes off around the middle of the ball it hits: every ball but the shooter whose edge is within 100
/// takes 1.7 D at the middle, falling to half at 100, a friend too; the ball it hit is hit where the shot touched
/// it, the others on their edges facing the middle. It bites 30 at the middle and leaves its ring there.
#[test]
fn big_ring_rings_out_wide() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [420.0, 401.0]), // a friend, its edge 113.1 - 22 from the middle
        ball(B, 0, [500.0, 321.0]), // the ball it hits: the middle
        ball(B, 1, [500.0, 441.0]), // its edge 98 away
        ball(B, 2, [640.0, 321.0]), // 118 away: outside
    ];
    let w = world(balls, &[]);
    let p = plan(&w, &kit_of(Straight), &special(Form::BigRing, 1), 1.0, [500.0, 321.0]);
    let full = 1.7 * 130.0;
    let friend = (2.0 * 80.0 * 80.0_f64).sqrt() - 22.0;
    let want = [
        (0, 2, full),
        (0, 1, full * (1.0 - 0.5 * friend / 100.0)),
        (0, 3, full * (1.0 - 0.5 * 98.0 / 100.0)),
    ];
    assert_hits(&p, &want);
    let at: Vec<_> = p.hits.iter().map(hit_at).collect();
    let toward = 22.0 / 2.0_f64.sqrt();
    assert!(same(at[0], [479.0, 321.0]), "{at:?}");
    assert!(same(at[1], [420.0 + toward, 401.0 - toward]), "{at:?}");
    assert!(same(at[2], [500.0, 419.0]), "{at:?}");
    let bite = PlannedBite {
        slot: 0,
        x: 500.0,
        y: 321.0,
        r: 30.0,
    };
    assert_eq!(p.bites, [bite]);
    assert_marks(&p, &[(0, [500.0, 321.0], 100.0)]);
    assert_eq!(p.traces.len(), 1);
}

/// A beam flies straight from the rim through the aim to the page's edge, through balls and cover: every ball on
/// its line, a friend too, takes 1.3 D on the one where the beam reaches it. It bites 12 every 6 along its whole
/// line, so landed it cuts a way through the cover it crosses and leaves the cover beside it; and it leaves a mark
/// every 40 along it.
#[test]
fn beam_hits_everything_on_its_line() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [250.0, 330.0]), // a friend 9 off the line
        ball(B, 0, [400.0, 321.0]), // the aim
        ball(B, 1, [600.0, 335.0]), // 14 off the line, past the aim
        ball(B, 2, [500.0, 200.0]), // off the line
    ];
    let mut w = world(balls, &[head(320.0, 321.0, 0.8)]);
    let beam = Special {
        ignore_cover: true,
        ..special(Form::Beam, 1)
    };
    let p = plan(&w, &kit_of(Curve), &beam, 1.0, [400.0, 321.0]);
    let each = 1.3 * 130.0;
    assert_hits(&p, &[(0, 1, each), (0, 2, each), (0, 3, each)]);
    // the first points of the row within a radius of each middle
    let at: Vec<_> = p.hits.iter().map(hit_at).collect();
    assert!(
        same(at[0], [231.0, 321.0]) && same(at[1], [379.0, 321.0]) && same(at[2], [585.0, 321.0]),
        "{at:?}"
    );
    // 143, 149 and on to 719
    assert_eq!(bites(&p), [(0, 12.0); 97]);
    for (k, b) in (0..).zip(&p.bites) {
        assert!(same(bite_at(b), [143.0 + 6.0 * f64::from(k), 321.0]), "{k}: {b:?}");
    }
    let marks: Vec<_> = (0..15)
        .map(|k| (0, [143.0 + 40.0 * f64::from(k), 321.0], 10.0))
        .collect();
    assert_marks(&p, &marks);
    let [trace] = &p.traces[..] else {
        panic!("{:?}", p.traces)
    };
    assert_eq!(trace.flight, Straight);
    assert!(same(trace.path.pts[0], [143.0, 321.0]) && same(end(&trace.path), [720.0, 321.0]));
    let want = [
        (231.0 - 143.0) / 577.0,
        (379.0 - 143.0) / 577.0,
        (585.0 - 143.0) / 577.0,
    ];
    assert_eq!(trace.contacts.len(), 3);
    for (&(share, slot), want) in trace.contacts.iter().zip(want) {
        assert!((share - want).abs() < 1e-9 && slot == 0, "{:?}", trace.contacts);
    }

    // the note's middle row is on the line; 14 above it is not within 12 of it
    assert!(w.cover.solid(321.0, 321.0) && w.cover.solid(321.0, 307.0));
    apply(&mut w, &p, OWNER);
    assert!((0..100).all(|k| !w.cover.solid(143.0 + 2.0 * f64::from(k), 321.0)));
    assert!(w.cover.solid(321.0, 307.0));
}

/// A wave hits every live enemy ball once, the nearest the page's middle line (x 360) first, one an eighth, for
/// 1.0 D on the edge facing the middle line; but half where cover lies between the middle line and the ball. It
/// passes friends. A wave that ignores cover is never softened.
#[test]
fn wave_sweeps_the_enemy_side() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [200.0, 370.0]),
        ball(B, 0, [620.0, 150.0]), // 260 from the middle line
        ball(B, 1, [500.0, 300.0]), // 140: first
        ball(B, 2, [560.0, 370.0]), // 200, with a note between it and the middle line
    ];
    // the note before B2, and one behind B1, which does not soften it
    let w = world(balls, &[head(450.0, 370.0, 0.8), head(640.0, 300.0, 0.6)]);
    let wave = special(Form::Wave, 1);
    let p = plan(&w, &kit_of(Straight), &wave, 1.0, [500.0, 300.0]);
    assert_hits(&p, &[(0, 3, 130.0), (1, 4, 65.0), (2, 2, 130.0)]);
    let at: Vec<_> = p.hits.iter().map(hit_at).collect();
    assert!(
        same(at[0], [478.0, 300.0]) && same(at[1], [538.0, 370.0]) && same(at[2], [598.0, 150.0]),
        "{at:?}"
    );
    assert!(p.bites.is_empty() && p.traces.is_empty());
    let marks = [
        (0, [478.0, 300.0], 16.0),
        (1, [538.0, 370.0], 16.0),
        (2, [598.0, 150.0], 16.0),
    ];
    assert_marks(&p, &marks);

    let through = Special {
        ignore_cover: true,
        ..wave
    };
    let p = plan(&w, &kit_of(Straight), &through, 1.0, [500.0, 300.0]);
    assert_hits(&p, &[(0, 3, 130.0), (1, 4, 130.0), (2, 2, 130.0)]);
}

/// Every ball comes down from above on every live enemy ball, the nearest the shooter first, one an eighth, 0.9 D
/// on its top, whatever cover is in the way, which it does not bite; it passes friends.
#[test]
fn every_ball_from_above() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [200.0, 150.0]),
        ball(B, 0, [600.0, 150.0]), // 508.6 from the shooter
        ball(B, 1, [400.0, 380.0]), // 285.2: first
        ball(B, 2, [500.0, 321.0]), // 379
    ];
    let walls = [
        head(300.0, 321.0, 0.8),
        head(300.0, 365.0, 0.8),
        head(450.0, 150.0, 0.8),
    ];
    let w = world(balls, &walls);
    let every = Special {
        ignore_cover: true,
        ..special(Form::EveryBall, 1)
    };
    let p = plan(&w, &kit_of(Straight), &every, 1.0, [500.0, 321.0]);
    let each = 0.9 * 130.0;
    assert_hits(&p, &[(0, 3, each), (1, 4, each), (2, 2, each)]);
    let tops = [[400.0, 358.0], [500.0, 299.0], [600.0, 128.0]];
    assert!(
        p.hits.iter().zip(tops).all(|(h, top)| same(hit_at(h), top)),
        "{:?}",
        p.hits
    );
    assert!(p.bites.is_empty() && p.traces.is_empty());
    assert_marks(&p, &[(0, tops[0], 16.0), (1, tops[1], 16.0), (2, tops[2], 16.0)]);
}

/// A crash comes down from above on the ball at the aim, whatever cover is in the way, which it does not bite:
/// 2.0 D on its top, and 0.5 D to every other ball but the shooter whose edge is within 50 of its middle, a friend
/// too, on their edges facing the middle; it leaves its splash there as its mark. Aimed where no ball is, it comes
/// down on the aim: the splash alone.
#[test]
fn crash_comes_down_from_above() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [430.0, 321.0]), // a friend, its edge 48 from the middle
        ball(B, 0, [500.0, 321.0]), // the ball at the aim
        ball(B, 1, [500.0, 390.0]), // 47 away
        ball(B, 2, [580.0, 321.0]), // 58 away: outside
    ];
    let w = world(balls, &[head(500.0, 260.0, 0.6), head(300.0, 321.0, 0.8)]);
    let crash = Special {
        ignore_cover: true,
        ..special(Form::Crash, 1)
    };
    let p = plan(&w, &kit_of(Straight), &crash, 1.0, [500.0, 321.0]);
    assert_hits(&p, &[(0, 2, 260.0), (0, 1, 65.0), (0, 3, 65.0)]);
    let at: Vec<_> = p.hits.iter().map(hit_at).collect();
    assert!(
        same(at[0], [500.0, 299.0]) && same(at[1], [452.0, 321.0]) && same(at[2], [500.0, 368.0]),
        "{at:?}"
    );
    assert!(p.bites.is_empty() && p.traces.is_empty());
    assert_marks(&p, &[(0, [500.0, 321.0], 50.0)]);

    // 71 above B0's middle: no ball there, and B0's edge is 49 from it
    let p = plan(&w, &kit_of(Straight), &crash, 1.0, [500.0, 250.0]);
    assert_hits(&p, &[(0, 2, 65.0)]);
    assert!(same(hit_at(&p.hits[0]), [500.0, 299.0]));
    assert_marks(&p, &[(0, [500.0, 250.0], 50.0)]);
}

/// A giant is one shot of 2.1 D down the fighter's own way; where cover stops it, it bites a hole of 24. A giant
/// that ignores cover flies over it to the ball and bites nothing.
#[test]
fn giant_bites_a_big_hole() {
    let note = head(261.0, 321.0, 0.8); // on the row from x 241 to 281
    let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[note]);
    let giant = special(Form::Giant, 1);
    let p = plan(&w, &kit_of(Straight), &giant, 1.0, [400.0, 321.0]);
    assert!(p.hits.is_empty());
    assert_eq!(bites(&p), [(0, 24.0)]);
    assert!(same(bite_at(&p.bites[0]), [241.0, 321.0]));
    assert_marks(&p, &[(0, [241.0, 321.0], 16.0)]);
    apply(&mut w, &p, OWNER);
    // 22 from the bite's middle is open, 26 is not
    assert!(!w.cover.solid(263.0, 321.0) && w.cover.solid(267.0, 321.0));

    let open = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    let p = plan(&open, &kit_of(Straight), &giant, 1.0, [400.0, 321.0]);
    assert_hits(&p, &[(0, 1, 2.1 * 130.0)]);
    assert!(same(hit_at(&p.hits[0]), [379.0, 321.0]));

    let w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[note]);
    let over = Special {
        ignore_cover: true,
        ..giant
    };
    let p = plan(&w, &kit_of(Straight), &over, 1.0, [400.0, 321.0]);
    assert_hits(&p, &[(0, 1, 2.1 * 130.0)]);
    assert!(p.bites.is_empty());
}

/// A fan is five straight shots from the rim, 32 and 16 degrees to either side of the aim and on it (to the left,
/// up for a shot to the right, where positive), each to the page's edge, all on the one: each hits the first ball
/// in its way for 0.55 D, a friend too, or bites 12 into the first cover; a shot that meets nothing flies to the
/// edge.
#[test]
fn fan_spreads_five_shots() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [248.0, 400.0]), // on the way 32 degrees down
        ball(B, 0, [400.0, 321.0]), // on the aim
        ball(B, 1, [409.0, 238.0]), // on the way 16 degrees up
    ];
    // on the way 16 degrees down; nothing on the way 32 degrees up
    let w = world(balls, &[head(313.0, 376.0, 0.6)]);
    let p = plan(&w, &kit_of(Curve), &special(Form::Fan, 5), 1.0, [400.0, 321.0]);
    let each = 0.55 * 130.0;
    assert_hits(&p, &[(0, 1, each), (0, 2, each), (0, 3, each)]);
    assert!(same(hit_at(&p.hits[1]), [379.0, 321.0]));
    for h in &p.hits {
        assert!(gap(hit_at(h), [w.balls[h.ball].x, w.balls[h.ball].y]) <= 22.0, "{h:?}");
    }
    assert_eq!(bites(&p), [(0, 12.0)]);
    assert!(w.cover.solid(p.bites[0].x, p.bites[0].y));

    let degrees = [-32.0, -16.0, 0.0, 16.0, 32.0];
    assert_eq!(p.traces.len(), degrees.len());
    for (t, degrees) in p.traces.iter().zip(degrees) {
        let turn = degrees * dmath::PI / 180.0;
        let rim = [121.0 + 22.0 * dmath::cos(turn), 321.0 - 22.0 * dmath::sin(turn)];
        assert!(
            t.flight == Straight && same(t.path.pts[0], rim),
            "{degrees}: {:?}",
            t.path.pts[0]
        );
    }
    let contacts: Vec<_> = p.traces.iter().map(|t| t.contacts.clone()).collect();
    assert_eq!(
        contacts,
        [vec![(1.0, 0)], vec![(1.0, 0)], vec![(1.0, 0)], vec![(1.0, 0)], vec![]]
    );
    assert!(end(&p.traces[4].path)[1].abs() < 1e-9, "on the top edge");
    let mut marked: Vec<_> = p.hits.iter().map(hit_at).collect();
    marked.insert(1, bite_at(&p.bites[0]));
    let want: Vec<_> = marked.into_iter().map(|at| (0, at, 16.0)).collect();
    assert_marks(&p, &want);
}

/// A swarm sends a shot down the fighter's own way at each of up to `count` live enemy balls, the nearest the
/// shooter first, one an eighth, 0.85 D each, wherever it aims; with fewer enemy balls, fewer shots. Cover in a
/// shot's way takes it: a bite of 12.
#[test]
fn swarm_chases_the_nearest_balls() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(B, 0, [600.0, 150.0]), // 508.6 from the shooter
        ball(B, 1, [400.0, 321.0]), // 279: first
        ball(B, 2, [450.0, 150.0]), // 370.8
    ];
    let each = 0.85 * 130.0;
    let w = world(balls.clone(), &[]);
    let two = plan(&w, &kit_of(Straight), &special(Form::Swarm, 2), 1.0, [600.0, 150.0]);
    assert_hits(&two, &[(0, 2, each), (1, 3, each)]);
    assert!(same(hit_at(&two.hits[0]), [379.0, 321.0]));
    let contacts: Vec<_> = two.traces.iter().map(|t| t.contacts.clone()).collect();
    assert_eq!(contacts, [[(1.0, 0)], [(1.0, 1)]]);
    let four = plan(&w, &kit_of(Straight), &special(Form::Swarm, 4), 1.0, [600.0, 150.0]);
    assert_hits(&four, &[(0, 2, each), (1, 3, each), (2, 1, each)]);
    let curved = plan(&w, &kit_of(Curve), &special(Form::Swarm, 2), 1.0, [600.0, 150.0]);
    assert_hits(&curved, &[(0, 2, each), (1, 3, each)]);
    assert!(curved.traces.iter().all(|t| t.flight == Curve));

    // a note on the way to B2
    let w = world(balls, &[head(285.0, 236.0, 0.8)]);
    let p = plan(&w, &kit_of(Straight), &special(Form::Swarm, 2), 1.0, [600.0, 150.0]);
    assert_hits(&p, &[(0, 2, each)]);
    assert_eq!(bites(&p), [(1, 12.0)]);
}

/// A chain's shot hits the first ball in its way for 1.0 D; from there it jumps, straight and through cover, to
/// the nearest live enemy ball within 220 of the ball it leaves that it has not hit, each 0.85 of the hit before,
/// one an eighth, until none is in reach. It never jumps to a friend, however near.
#[test]
fn chain_jumps_from_enemy_to_enemy() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [420.0, 420.0]), // a friend 101 from B0
        ball(B, 0, [400.0, 321.0]),
        ball(B, 1, [550.0, 400.0]), // 169.5 from B0
        ball(B, 2, [600.0, 200.0]), // 206.2 from B1, 233.8 from B0
        ball(B, 3, [400.0, 100.0]), // 221 from B0, 223.6 from B2: out of reach
    ];
    // a note on the jump from B0 to B1
    let w = world(balls, &[head(480.0, 370.0, 0.6)]);
    let p = plan(&w, &kit_of(Straight), &special(Form::Chain, 1), 1.0, [400.0, 321.0]);
    assert_hits(&p, &[(0, 2, 130.0), (1, 3, 130.0 * 0.85), (2, 4, 130.0 * 0.85 * 0.85)]);
    assert!(p.bites.is_empty());
    let [shot, first, second] = &p.traces[..] else {
        panic!("{:?}", p.traces)
    };
    assert_eq!(shot.contacts, [(1.0, 0)]);
    let jumps = [
        (first, [400.0, 321.0], [550.0, 400.0], 1),
        (second, [550.0, 400.0], [600.0, 200.0], 2),
    ];
    for (jump, from, to, slot) in jumps {
        assert_eq!((jump.flight, &jump.contacts[..]), (Straight, &[(1.0, slot)][..]));
        assert!((gap(jump.path.pts[0], from) - 22.0).abs() < 1e-9, "leaves from its rim");
        assert!(gap(end(&jump.path), to) <= 22.0, "lands on the ball");
        assert!(same(hit_at(&p.hits[usize::from(slot)]), end(&jump.path)));
    }
    assert_eq!(p.marks.len(), 3);
}

/// A trap hits the ball it meets for 0.5 D now and leaves 1.3 D on it (both times `dmg`), by the shooter, to go
/// off at the start of the shooting side's next turn; landed, the pending goes on from the owner's turn. Stopped
/// by cover, it bites and leaves nothing.
#[test]
fn trap_goes_off_next_turn() {
    let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    let trap = special(Form::Trap, 1);
    let p = plan(&w, &kit_of(Straight), &trap, 2.0, [400.0, 321.0]);
    assert_hits(&p, &[(0, 1, 130.0)]);
    let [(on, left)] = p.pending[..] else {
        panic!("{:?}", p.pending)
    };
    assert_eq!((on, left.by, left.from_turn), (1, 0, 0));
    assert!((left.damage - 1.3 * 130.0 * 2.0).abs() < 1e-9, "{left:?}");
    let done = apply(&mut w, &p, OWNER);
    assert_eq!(done.status, [(1, StatusKind::Pending)]);
    assert_eq!(w.balls[1].pending, [Pending { from_turn: 7, ..left }]);
    assert_eq!(w.balls[1].hp, 203.0);

    let w = world(
        vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])],
        &[head(261.0, 321.0, 0.8)],
    );
    let p = plan(&w, &kit_of(Straight), &trap, 1.0, [400.0, 321.0]);
    assert!(p.hits.is_empty() && p.pending.is_empty());
    assert_eq!(bites(&p), [(0, 12.0)]);
}

/// A freeze hits the ball it meets for 0.9 D and sets it to skip its next turn; landed, the ball is frozen.
/// Stopped by cover, it freezes nothing.
#[test]
fn freeze_skips_next_turn() {
    let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    let freeze = special(Form::Freeze, 1);
    let p = plan(&w, &kit_of(Straight), &freeze, 1.0, [400.0, 321.0]);
    assert_hits(&p, &[(0, 1, 0.9 * 130.0)]);
    assert_eq!(p.status, [(1, StatusKind::Frozen)]);
    let done = apply(&mut w, &p, OWNER);
    assert_eq!(done.status, [(1, StatusKind::Frozen)]);
    assert!(w.balls[1].frozen && !w.balls[0].frozen);

    let w = world(
        vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])],
        &[head(261.0, 321.0, 0.8)],
    );
    let p = plan(&w, &kit_of(Straight), &freeze, 1.0, [400.0, 321.0]);
    assert!(p.hits.is_empty() && p.status.is_empty());
    assert_eq!(bites(&p), [(0, 12.0)]);
}

/// A shield puts a dome over every live ball of the side, the shooter's too, then fires the fighter's normal
/// attack at `dmg` times the special's power: the shot `fire` plans, which leaves no mark of its own, with the
/// special's mark where it struck. Landed, the domes are up.
#[test]
fn shield_domes_the_side_then_shoots() {
    let mut popped = ball(A, 2, [200.0, 150.0]);
    popped.hp = 0.0;
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [150.0, 500.0]),
        popped,
        ball(B, 0, [400.0, 321.0]),
    ];
    let mut w = world(balls, &[]);
    let straight = kit_of(Straight);
    let shield = special(Form::Shield, 1);
    let p = plan(&w, &straight, &shield, 1.0, [400.0, 321.0]);
    assert_eq!(p.status, [(0, StatusKind::Shield), (1, StatusKind::Shield)]);
    let normal = fire(&w, 0, &straight.attack, 1.0, 0, [400.0, 321.0]);
    assert!(normal.marks.is_empty());
    assert_eq!(
        (&p.hits, &p.bites, &p.traces),
        (&normal.hits, &normal.bites, &normal.traces)
    );
    assert_hits(&p, &[(0, 3, 130.0)]);
    assert_marks(&p, &[(0, [379.0, 321.0], 16.0)]);
    let done = apply(&mut w, &p, OWNER);
    assert_eq!(done.status, [(0, StatusKind::Shield), (1, StatusKind::Shield)]);
    let domes: Vec<_> = w.balls.iter().map(|b| b.shield).collect();
    assert_eq!(domes, [true, true, false, false]);

    // a low special's power, once
    let low = Special {
        level: Level::Low,
        power: 1.25,
        ..shield
    };
    assert_hits(
        &plan(&w, &straight, &low, 2.0, [400.0, 321.0]),
        &[(0, 3, 130.0 * 1.25 * 2.0)],
    );
}

/// Cover writes a note head (size 0.7, unturned) 60 in front of every live ball of the side, toward the enemy but
/// never past the middle line, then fires the normal attack on the page as it was before the notes: here it flies
/// over the shooter's note to the ball it aims at, there through where the shooter's own note stands to the ball
/// behind it. Landed, the notes are cover, whole.
#[test]
fn cover_writes_a_wall_then_shoots() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [330.0, 150.0]), // 60 in front is past the middle line
        ball(B, 0, [600.0, 321.0]),
        ball(B, 1, [600.0, 100.0]),
    ];
    let mut w = world(balls, &[]);
    let fog = special(Form::Cover, 1);
    let wall = [head(181.0, 321.0, 0.7), head(360.0, 150.0, 0.7)];
    let over = plan(&w, &kit_of(Straight), &fog, 1.0, [600.0, 100.0]);
    assert_eq!(over.writes, wall);
    assert_hits(&over, &[(0, 3, 130.0)]);
    assert!(over.bites.is_empty());

    let through = plan(&w, &kit_of(Straight), &fog, 1.0, [600.0, 321.0]);
    assert_eq!(through.writes, wall);
    assert_hits(&through, &[(0, 2, 130.0)]);
    assert!(through.bites.is_empty());
    assert!(same(hit_at(&through.hits[0]), [579.0, 321.0]), "{:?}", through.hits);
    assert_marks(&through, &[(0, [579.0, 321.0], 16.0)]);
    apply(&mut w, &through, OWNER);
    assert!(w.cover.solid(181.0, 321.0) && w.cover.solid(360.0, 150.0));
    assert!(wall.iter().all(|note| whole(&w, note)));

    // side B's notes go to the left
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(B, 0, [600.0, 321.0]),
        ball(B, 1, [400.0, 500.0]),
    ];
    let w = world(balls, &[]);
    let p = fire_special(&w, 1, &kit_of(Straight), &fog, 1.0, 0, SHOOTER, &SpecialCtx::default());
    let writes = p.map(|p| p.writes);
    assert_eq!(writes, Some(vec![head(540.0, 321.0, 0.7), head(360.0, 500.0, 0.7)]));
}

/// Whether every cell of `piece` (each cell whose middle it holds) is cover in `w`: the piece is whole.
fn whole(w: &World, piece: &CoverPiece) -> bool {
    // the middles of the cells within 40 of its anchor, which hold all of a note head up to size 1.4
    let near = |c: f64| (-20..=20).map(move |k| (c / 2.0).floor() * 2.0 + 1.0 + 2.0 * f64::from(k));
    near(piece.x).all(|x| near(piece.y).all(|y| !piece.contains(x, y) || w.cover.solid(x, y)))
}

/// A cover special's new wall never blocks its own shot and is never bitten by it: an enemy straight in front of the
/// shooter, behind where the shooter's note will stand, still takes the normal attack, and landed, the note is
/// whole. An area attack whose blast bites where the note will stand leaves it whole too.
#[test]
fn cover_wall_never_blocks_its_own_shot() {
    let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    let fog = special(Form::Cover, 1);
    let note = head(181.0, 321.0, 0.7);
    let p = plan(&w, &kit_of(Straight), &fog, 1.0, [400.0, 321.0]);
    assert_eq!(p.writes, [note]);
    assert_hits(&p, &[(0, 1, 130.0)]);
    assert!(p.bites.is_empty());
    apply(&mut w, &p, OWNER);
    assert!(whole(&w, &note) && w.cover.solid(181.0, 321.0));
    assert_eq!(w.balls[1].hp, 203.0);

    // its blast's bite, 38.4 around the enemy's middle, reaches 191.6 across: into the note's right side
    let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [230.0, 321.0])], &[]);
    let attack = Attack {
        landing: Landing::Area { r: 64.0 },
        ..kit_of(Straight).attack
    };
    let blast = Kit {
        attack,
        ..kit_of(Straight)
    };
    let p = plan(&w, &blast, &fog, 1.0, [230.0, 321.0]);
    assert_eq!(p.writes, [note]);
    assert_hits(&p, &[(0, 1, 110.0)]);
    assert_eq!(bites(&p), [(0, 0.6 * 64.0)]);
    assert!(note.contains(193.0, 317.0) && gap([193.0, 317.0], [230.0, 321.0]) < 0.6 * 64.0);
    apply(&mut w, &p, OWNER);
    assert!(whole(&w, &note));
}

/// A copy fires the enemy's last special as if it were the shooter's: that special's form, numbers and power,
/// down the shooter's own flight. With no enemy special yet, or when the enemy's last was a copy itself, it has
/// nothing to work on.
#[test]
fn trick_copy_needs_an_enemy_special() {
    let w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    let curve = kit_of(Curve);
    let copy = real("EUPHONIUM", Level::Lv3);
    assert_eq!(copy.trick, Some(Trick::Copy));
    let copying = |last: Option<&'static Special>| {
        let ctx = SpecialCtx {
            enemy_last: last,
            lost_last_enemy_turn: Vec::new(),
        };
        fire_special(&w, 0, &curve, copy, 1.0, 0, [400.0, 321.0], &ctx)
    };
    assert_eq!(copying(None), None);
    assert_eq!(copying(Some(copy)), None);

    // Trumpet's DOUBLE TONGUE, two shots: here down the curve
    let p = copying(Some(real("TRUMPET", Level::Lv3))).expect("a special to copy");
    assert_hits(&p, &[(0, 1, 0.9 * 130.0), (2, 1, 0.9 * 130.0)]);
    assert!(p.traces.iter().all(|t| t.flight == Curve));
    // Trumpet's HIGH C, its low special: a beam at the low special's power
    let p = copying(Some(real("TRUMPET", Level::Low))).expect("a special to copy");
    assert_hits(&p, &[(0, 1, 1.3 * 130.0 * 1.25)]);
}

/// A rewind gives each live ball of the shooter's side back all it lost in the enemy's last turn, up to its
/// starting HP, and leaves a mark on it; a popped ball stays popped and the enemy gets nothing back. With nothing to
/// give back, it has nothing to work on.
#[test]
fn trick_rewind_heals_never_revives() {
    let mut balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [150.0, 500.0]),
        ball(A, 2, [200.0, 150.0]),
        ball(B, 0, [400.0, 321.0]),
    ];
    for (b, hp) in balls.iter_mut().zip([300.0, 200.0, 0.0, 250.0]) {
        b.hp = hp;
    }
    let mut w = world(balls, &[]);
    let rewind = real("TURNTABLES", Level::Lv3);
    assert_eq!(rewind.trick, Some(Trick::Rewind));
    let back = |lost: Vec<(usize, f64)>| {
        let ctx = SpecialCtx {
            enemy_last: None,
            lost_last_enemy_turn: lost,
        };
        fire_special(&w, 0, &kit_of(Straight), rewind, 1.0, 0, [400.0, 321.0], &ctx)
    };
    let p = back(vec![(0, 50.0), (1, 80.0), (2, 100.0), (1, 20.0), (3, 40.0)]).expect("HP to give back");
    assert_eq!(
        p.status,
        [(0, StatusKind::Healed(33.0)), (1, StatusKind::Healed(100.0))]
    );
    assert!(p.hits.is_empty() && p.bites.is_empty() && p.traces.is_empty());
    assert_marks(&p, &[(0, SHOOTER, 16.0), (0, [150.0, 500.0], 16.0)]);
    for lost in [vec![], vec![(2, 100.0)], vec![(3, 40.0)]] {
        assert_eq!(back(lost.clone()), None, "{lost:?}");
    }

    let done = apply(&mut w, &p, OWNER);
    assert_eq!(
        done.status,
        [(0, StatusKind::Healed(33.0)), (1, StatusKind::Healed(100.0))]
    );
    let hp: Vec<_> = w.balls.iter().map(|b| b.hp).collect();
    assert_eq!(hp, [333.0, 300.0, 0.0, 250.0]);
}

/// A rewind plans no more for a ball than it is short of its starting HP, so its plan says what the ball gets back:
/// ball 0 lost 50 in the enemy's last turn but is short only 33; ball 1 lost 80 and is whole again, so it gets
/// nothing and no mark. With no ball that lost HP short of its starting HP, a rewind has nothing to work on.
#[test]
fn trick_rewind_gives_back_at_most_what_is_missing() {
    let mut balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [150.0, 500.0]),
        ball(B, 0, [400.0, 321.0]),
    ];
    balls[0].hp = 300.0;
    let w = world(balls, &[]);
    let rewind = real("TURNTABLES", Level::Lv3);
    let back = |lost: Vec<(usize, f64)>| {
        let ctx = SpecialCtx {
            enemy_last: None,
            lost_last_enemy_turn: lost,
        };
        fire_special(&w, 0, &kit_of(Straight), rewind, 1.0, 0, [400.0, 321.0], &ctx)
    };
    let p = back(vec![(0, 50.0), (1, 80.0)]).expect("ball 0 is short of its starting HP");
    assert_eq!(p.status, [(0, StatusKind::Healed(33.0))]);
    assert_marks(&p, &[(0, SHOOTER, 16.0)]);
    assert_eq!(back(vec![(1, 80.0)]), None);
}

/// Soprillo Sax's YOUR OWN SIZE (a shrink) hits the ball it meets for 1.0 D and weakens it; landed, the ball's
/// next shot is weaker.
#[test]
fn trick_shrink_weakens() {
    let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    let shrink = real("SOPRILLO SAX", Level::Lv2);
    assert_eq!(shrink.trick, Some(Trick::Shrink));
    let p = plan(&w, &kit_of(Straight), shrink, 1.0, [400.0, 321.0]);
    assert_hits(&p, &[(0, 1, 130.0)]);
    assert_eq!(p.status, [(1, StatusKind::Weakened)]);
    let done = apply(&mut w, &p, OWNER);
    assert_eq!(done.status, [(1, StatusKind::Weakened)]);
    assert!(w.balls[1].weakened && !w.balls[0].weakened);
}

/// Soprillo Sax's 33 CENTIMETRES (a slip-through) flies straight through cover and every ball in its way to the
/// aimed ball alone: 1.4 D at the low special's power, biting nothing. Aimed where no ball is, it hits nothing.
#[test]
fn trick_slip_through_passes_cover_and_balls() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(B, 0, [300.0, 321.0]),
        ball(B, 1, [500.0, 321.0]),
    ];
    let w = world(balls, &[head(220.0, 321.0, 0.6)]);
    let slip = real("SOPRILLO SAX", Level::Low);
    assert_eq!(slip.trick, Some(Trick::SlipThrough));
    let p = plan(&w, &kit_of(Curve), slip, 1.0, [500.0, 321.0]);
    assert_hits(&p, &[(0, 2, 1.4 * 130.0 * 1.25)]);
    assert!(same(hit_at(&p.hits[0]), [479.0, 321.0]));
    assert!(p.bites.is_empty());
    let [trace] = &p.traces[..] else {
        panic!("{:?}", p.traces)
    };
    assert_eq!((trace.flight, &trace.contacts[..]), (Straight, &[(1.0, 0)][..]));
    assert!(same(end(&trace.path), [479.0, 321.0]));

    let p = plan(&w, &kit_of(Curve), slip, 1.0, [400.0, 321.0]);
    assert!(p.hits.is_empty() && p.bites.is_empty() && p.marks.is_empty());
}

/// Bass Clarinet's LIGHTS OUT flies the homing flight in the caller's shape, whatever the fighter's own, through
/// cover to the ball: 1.6 D at the low special's power, biting nothing.
#[test]
fn trick_lights_out_homes_through_cover() {
    let w = world(
        vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])],
        &[head(261.0, 321.0, 0.8)],
    );
    let dark = real("BASS CLARINET", Level::Low);
    assert_eq!(dark.trick, Some(Trick::LightsOut));
    let straight = kit_of(Straight);
    for variant in 0..flight::variants(Homing) {
        let ctx = SpecialCtx::default();
        let p = fire_special(&w, 0, &straight, dark, 1.0, variant, [400.0, 321.0], &ctx).expect("a shot");
        assert_hits(&p, &[(0, 1, 1.6 * 130.0 * 1.25)]);
        assert!(p.bites.is_empty());
        let [trace] = &p.traces[..] else {
            panic!("{:?}", p.traces)
        };
        let way = flight::path(Homing, variant, SHOOTER, [400.0, 321.0]);
        assert!(
            trace.flight == Homing && way.pts.starts_with(&trace.path.pts),
            "{variant}"
        );
    }
}

/// The low special hits 1.25 times as hard as its form's numbers, once: Trumpet's HIGH C, a beam, deals 1.3 D x
/// 1.25 x `dmg`; the same beam at LV2's power 1.3 D x `dmg`.
#[test]
fn low_special_hits_a_quarter_harder_once() {
    let w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    let trumpet = kit("TRUMPET").expect("Trumpet's kit");
    let high_c = real("TRUMPET", Level::Low);
    assert_eq!((high_c.form, high_c.power), (Form::Beam, 1.25));
    assert_hits(
        &plan(&w, trumpet, high_c, 2.0, [400.0, 321.0]),
        &[(0, 1, 1.3 * 130.0 * 1.25 * 2.0)],
    );
    let lv2 = Special {
        level: Level::Lv2,
        power: 1.0,
        ..*high_c
    };
    assert_hits(
        &plan(&w, trumpet, &lv2, 2.0, [400.0, 321.0]),
        &[(0, 1, 1.3 * 130.0 * 2.0)],
    );
}

/// A crash, big ring or freeze of `count` n above 1 lands on its ball in n hits of its damage / n * 1.15 on the
/// eighths from the one; its splash, ring and freeze come once, with the first. Bass Drum's 1812 OVERTURE: five
/// cannon shots, together 2.0 D x 1.15 at the low special's power, and one splash.
#[test]
fn counts_split_crash_ring_and_freeze() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(B, 0, [500.0, 321.0]),
        ball(B, 1, [500.0, 390.0]), // its edge 47 from B0's middle
    ];
    let w = world(balls, &[]);
    let fire_low = |fighter: &str| {
        let sp = real(fighter, Level::Low);
        let k = kit(fighter).expect("a kit");
        (sp, plan(&w, k, sp, 1.0, [500.0, 321.0]))
    };

    let (overture, p) = fire_low("BASS DRUM");
    assert_eq!((overture.form, overture.count), (Form::Crash, 5));
    let shot = 2.0 * 130.0 * 1.25 / 5.0 * 1.15;
    let splash = 0.5 * 130.0 * 1.25;
    assert_hits(
        &p,
        &[
            (0, 1, shot),
            (0, 2, splash),
            (1, 1, shot),
            (2, 1, shot),
            (3, 1, shot),
            (4, 1, shot),
        ],
    );
    let on_b0: f64 = p.hits.iter().filter(|h| h.ball == 1).map(|h| h.damage).sum();
    assert!((on_b0 - 2.0 * 130.0 * 1.25 * 1.15).abs() < 1e-9, "{on_b0}");
    assert_eq!(p.marks.len(), 1);

    let (buzz, p) = fire_low("SNARE DRUM");
    assert_eq!((buzz.form, buzz.count), (Form::BigRing, 4));
    let tick = 1.7 * 130.0 * 1.25 / 4.0 * 1.15;
    let ring = 1.7 * 130.0 * 1.25 * (1.0 - 0.5 * 47.0 / 100.0);
    assert_hits(
        &p,
        &[(0, 1, tick), (0, 2, ring), (1, 1, tick), (2, 1, tick), (3, 1, tick)],
    );
    assert_eq!((bites(&p), p.marks.len()), (vec![(0, 30.0)], 1));

    let (stop_time, p) = fire_low("CORNET");
    assert_eq!((stop_time.form, stop_time.count), (Form::Freeze, 4));
    let stab = 0.9 * 130.0 * 1.25 / 4.0 * 1.15;
    assert_hits(&p, &[(0, 1, stab), (1, 1, stab), (2, 1, stab), (3, 1, stab)]);
    assert_eq!(p.status, [(1, StatusKind::Frozen)]);
}

/// A special that weakens leaves every ball it hits weakened, each once, a friend too: Oboe's ILL WIND (a wave)
/// every enemy ball, Trombone's SAD TROMBONE (a big ring) every ball in its ring.
#[test]
fn weakening_specials_weaken_every_ball_they_hit() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [500.0, 390.0]), // a friend beside B0, its edge 47 from B0's middle
        ball(B, 0, [500.0, 321.0]),
        ball(B, 1, [620.0, 150.0]),
    ];
    let w = world(balls, &[]);
    let ill_wind = real("OBOE", Level::Low);
    let p = plan(&w, kit("OBOE").expect("a kit"), ill_wind, 1.0, [500.0, 321.0]);
    assert_eq!(p.status, [(2, StatusKind::Weakened), (3, StatusKind::Weakened)]);
    // the ring around B0 catches the friend
    let sad = real("TROMBONE", Level::Lv2);
    let p = plan(&w, kit("TROMBONE").expect("a kit"), sad, 1.0, [500.0, 321.0]);
    assert_eq!(hits(&p).iter().map(|h| h.1).collect::<Vec<_>>(), [2, 1]);
    assert_eq!(p.status, [(2, StatusKind::Weakened), (1, StatusKind::Weakened)]);
    // two shots on one ball weaken it once
    let twice = Special {
        weaken: true,
        ..special(Form::TwoShots, 2)
    };
    let p = plan(&w, &kit_of(Straight), &twice, 1.0, [500.0, 321.0]);
    assert_eq!((hits(&p).len(), &p.status[..]), (2, &[(2, StatusKind::Weakened)][..]));
}

/// A dome takes a trap's hit whole and breaks, and the trap leaves nothing on the ball, nor does a sticky shot;
/// with the dome gone, the same trap leaves its damage.
#[test]
fn shield_stops_a_trap_pending() {
    let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    w.balls[1].shield = true;
    let cornet = kit("CORNET").expect("a kit");
    let derby_hat = real("CORNET", Level::Lv3);
    assert_eq!(derby_hat.form, Form::Trap);
    let p = plan(&w, cornet, derby_hat, 1.0, [400.0, 321.0]);
    assert_eq!(p.pending.len(), 1);
    let done = apply(&mut w, &p, OWNER);
    assert_eq!(
        (&done.dealt[..], &done.status[..]),
        (&[(1, 0.0)][..], &[(1, StatusKind::ShieldBroken)][..])
    );
    assert!(w.balls[1].pending.is_empty() && !w.balls[1].shield && w.balls[1].hp == 333.0);

    // the cornet's normal attack is sticky
    w.balls[1].shield = true;
    let sticky = fire(&w, 0, &cornet.attack, 1.0, 0, [400.0, 321.0]);
    assert_eq!(sticky.pending.len(), 1);
    apply(&mut w, &sticky, OWNER);
    assert!(w.balls[1].pending.is_empty());

    let done = apply(&mut w, &p, OWNER);
    assert_eq!(done.status, [(1, StatusKind::Pending)]);
    assert_eq!(w.balls[1].pending.len(), 1);
}

/// A dome that takes a special's hit keeps what else the special does to its ball off it: a freeze breaks the dome,
/// deals nothing and leaves the ball free to shoot; Soprillo Sax's YOUR OWN SIZE, which weakens, leaves it as strong
/// as it was.
#[test]
fn shield_stops_a_freeze_and_a_weaken() {
    let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [400.0, 321.0])], &[]);
    w.balls[1].shield = true;
    let p = plan(&w, &kit_of(Straight), &special(Form::Freeze, 1), 1.0, [400.0, 321.0]);
    assert_eq!(p.status, [(1, StatusKind::Frozen)]);
    let done = apply(&mut w, &p, OWNER);
    assert_eq!(
        (&done.dealt[..], &done.status[..]),
        (&[(1, 0.0)][..], &[(1, StatusKind::ShieldBroken)][..])
    );
    assert!(!w.balls[1].frozen && !w.balls[1].shield && w.balls[1].hp == 333.0);

    w.balls[1].shield = true;
    let shrink = real("SOPRILLO SAX", Level::Lv2);
    let p = plan(&w, &kit_of(Straight), shrink, 1.0, [400.0, 321.0]);
    assert_eq!(p.status, [(1, StatusKind::Weakened)]);
    let done = apply(&mut w, &p, OWNER);
    assert_eq!(done.status, [(1, StatusKind::ShieldBroken)]);
    assert!(!w.balls[1].weakened && !w.balls[1].shield && w.balls[1].hp == 333.0);
}

/// Every fighter's specials on pages as matches draw them (3 a side, half cover, one ball popped), from every ball
/// at every enemy in every shape of its flight, with an enemy special to copy and HP lost to give back (every ball
/// short of its starting HP): each has something to work on and plans the same again for the same shot; its hits,
/// bites and marks are on the eighths 0 to 7 in order; it never hits the shooter or a popped ball, and every hit is
/// for damage above 0; it flies the fighter's own flight unless its form flies otherwise; its statuses and pendings
/// are on balls still in; and it leaves a mark.
#[test]
fn every_special_plans_on_a_real_page() {
    use crate::page::{cover_pieces, spots};
    use bf_core::rng::Generator;

    for seed in 0..3 {
        let mut rng = Generator::new(seed);
        let placed = spots(3, &mut rng);
        let cover = cover_pieces(0.5, 0.5, &placed, &mut rng);
        let balls = placed.iter().map(|s| ball(s.side, s.idx, [s.x, s.y])).collect();
        let mut w = world(balls, &cover);
        for b in &mut w.balls {
            b.hp = 300.0;
        }
        w.balls[4].hp = 0.0;
        let ctx = SpecialCtx {
            enemy_last: Some(real("TRUMPET", Level::Lv3)),
            lost_last_enemy_turn: (0..w.balls.len()).map(|i| (i, 10.0)).collect(),
        };
        for kit in KITS.iter() {
            for sp in &kit.specials {
                for (shooter, me) in w.balls.iter().enumerate().filter(|(_, b)| b.alive()) {
                    for target in w.balls.iter().filter(|b| b.side != me.side && b.alive()) {
                        for variant in 0..flight::variants(kit.attack.flight) {
                            let aim = [target.x, target.y];
                            let what = format!(
                                "seed {seed}: {} {} from {shooter} at {aim:?}, {variant}",
                                kit.fighter, sp.name
                            );
                            let p = fire_special(&w, shooter, kit, sp, 1.0, variant, aim, &ctx).expect(&what);
                            let again = fire_special(&w, shooter, kit, sp, 1.0, variant, aim, &ctx);
                            assert_eq!(again.as_ref(), Some(&p), "{what}");
                            assert!(p.hits.is_sorted_by_key(|h| h.slot), "{what}");
                            assert!(p.bites.is_sorted_by_key(|b| b.slot), "{what}");
                            assert!(p.marks.is_sorted_by_key(|m| m.slot), "{what}");
                            let mut slots = p.hits.iter().map(|h| h.slot).chain(p.bites.iter().map(|b| b.slot));
                            assert!(slots.all(|s| s <= 7) && p.marks.iter().all(|m| m.slot <= 7), "{what}");
                            for h in &p.hits {
                                assert!(h.ball != shooter && w.balls[h.ball].alive() && h.damage > 0.0, "{what}");
                            }
                            // a copy copies Trumpet's two shots here
                            let flies = match (sp.form, sp.trick) {
                                (Form::Wave | Form::EveryBall | Form::Crash, _) | (_, Some(Trick::Rewind)) => None,
                                (Form::Beam | Form::Fan, _) | (_, Some(Trick::SlipThrough)) => Some(Straight),
                                (_, Some(Trick::LightsOut)) => Some(Homing),
                                _ => Some(kit.attack.flight),
                            };
                            assert_eq!(p.traces.first().map(|t| t.flight), flies, "{what}");
                            let mut on = p.status.iter().map(|s| s.0).chain(p.pending.iter().map(|q| q.0));
                            assert!(on.all(|i| w.balls[i].alive()), "{what}");
                            assert!(!p.marks.is_empty(), "{what}");
                        }
                    }
                }
            }
        }
    }
}

/// `flight_of` names the flight each of the 150 specials flies as `fire_special` fires it, in every shape of that
/// flight: the plan's first trace flies that flight, and none where it names none. A special shot at the aim flies
/// that flight's own path in that shape, from the shooter's middle to the aim, cut where it stopped (a swarm's first
/// shot too, at the nearest ball, the aimed one here); a beam's and a fan's run on to the page's edge. A copy flies
/// the special it copies, as the shooter's own: asked for the copy itself, `flight_of` names none.
#[test]
fn flight_of_names_the_flight_fired() {
    let mut balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [150.0, 520.0]),
        ball(B, 0, [400.0, 321.0]),
        ball(B, 1, [560.0, 150.0]),
    ];
    // short of its starting HP, with HP lost to give back: a rewind has something to work on
    balls[0].hp = 300.0;
    let w = world(balls, &[]);
    let aim = [400.0, 321.0];
    let trumpet = kit("TRUMPET").expect("Trumpet's kit");
    for kit in KITS.iter() {
        for sp in &kit.specials {
            let copy = sp.trick == Some(Trick::Copy);
            if copy {
                assert_eq!(flight_of(kit, sp), None, "{}", sp.name);
            }
            // a copy fires each of Trumpet's specials here: a big ring, two shots and a beam
            let fired: Vec<&'static Special> = if copy {
                trumpet.specials.iter().collect()
            } else {
                vec![sp]
            };
            for as_fired in fired {
                let ctx = SpecialCtx {
                    enemy_last: Some(as_fired),
                    lost_last_enemy_turn: vec![(0, 10.0)],
                };
                let flies = flight_of(kit, as_fired);
                for variant in 0..flies.map_or(1, flight::variants) {
                    let what = format!("{} {} as {}, shape {variant}", kit.fighter, sp.name, as_fired.name);
                    let p = fire_special(&w, 0, kit, sp, 1.0, variant, aim, &ctx).expect(&what);
                    let first = p.traces.first();
                    assert_eq!(first.map(|t| t.flight), flies, "{what}");
                    let at_aim = !matches!(as_fired.form, Form::Beam | Form::Fan);
                    if let (Some(trace), Some(f), true) = (first, flies, at_aim) {
                        let way = flight::path(f, variant, SHOOTER, aim);
                        assert!(way.pts.starts_with(&trace.path.pts), "{what}");
                    }
                }
            }
        }
    }
}
