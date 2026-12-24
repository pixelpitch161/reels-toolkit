//! What each move sounds like, from the events the engine tells it by (`bf_sim::brain::ophi`; the design's section 8 lists what
//! is in them). Times are the events' own where they have one, else beats from the move's first.
//!
//! T is the key's note and R the root of the chord of the moment, both in the horn's lowest octave; every number is half steps
//! over one of them.

use bf_core::event::Event;
use bf_sound::synth;
use bf_sound::traits::Played;

use super::horn::{Desk, How, note};
use super::{noises, pan_of, seed_at};

/// The notes of the *Dies irae* (13th century) as Berlioz has this horn play them in the *Symphonie fantastique* (1830), over T.
pub(super) const DIES: [i32; 8] = [15, 14, 15, 12, 14, 10, 12, 12];
/// Grieg's *In the Hall of the Mountain King* (1875), over T: a note for each of the 24 squares.
pub(super) const KING: [i32; 24] = [0, 2, 3, 5, 7, 3, 7, 6, 2, 6, 5, 1, 5, 0, 2, 3, 5, 7, 3, 7, 12, 10, 7, 3];
/// Its next note, on which the snake looks round; and, for a snake that bites itself, its last one, half a step wrong.
const LOOK: i32 = 7;
const WRONG: i32 = 1;

/// How loud the noises are on the shared effects, each set against the band and the enemy's notes in two whole fights.
const SLIDE: f64 = 0.24;
const CLACK: f64 = 0.55;
const JAWS: f64 = 0.80;
const WHIP: f64 = 0.98;
const BLOW: f64 = 0.68;
const ROPES: f64 = 0.55;
/// How loud its horn barks when it bites, over a note of a written tune.
const BARK: f64 = 1.9;

// ------------------------------------------------------------------------------------------ WHIPLASH

/// The beat of the run's key `i` of `k` from the bite on, as the picture lights it: a real whip's wave grows faster.
pub(super) fn hump(i: usize, k: usize) -> f64 {
    let u = i as f64 / k.max(1) as f64;
    0.25 + 0.75 * bf_core::dmath::pow(u, 2.0 / 3.0)
}

/// Its ball slides to the enemy's flank, and rattles: the only warning there is.
pub(super) fn bar(d: &mut Desk, e: &Event) -> Played {
    let (t0, x0, special) = (e.f(3), e.f(4), e.i(10));
    let beat = d.beat;
    let on = |x: f64| t0 + x * beat;
    let (from, to, seed) = (pan_of(e.f(5), e.f(6)), pan_of(e.f(7), e.f(8)), seed_at(t0));
    let r = d.root(d.at(t0))?;
    if x0 < 0.5 {
        d.fx(noises::slide(0.95 * beat, seed), on(0.0), SLIDE, 0.5 * (from + to));
        // to the left it goes down, to the right up; where the written part has something to say it says that
        let third = if d.minor() { 3 } else { 4 };
        let (a, b) = if e.i(9) > 0 { (7, third) } else { (third, 7) };
        if !d.written(on(0.0), on(0.75)) {
            let n = note(r + a, 0.75 * beat, How::Veiled, 0.6).slides(r + b, 0.1 * beat, 0.5 * beat);
            d.play(n, d.at(t0))?;
        }
    }
    let clacks: &[f64] = match special {
        // it only seems to yawn
        1 => &[],
        3 => &[1.0, 1.25, 1.75],
        6 => &[1.0, 1.25],
        _ => &[1.0, 1.25, 1.5, 1.75],
    };
    for &x in clacks {
        let u = (x - 1.0) / 0.75;
        let x_seed = seed + (4.0 * x) as u64;
        d.fx(
            noises::clack(0.35 + 0.65 * u, x_seed),
            on(x),
            CLACK * (0.62 + 0.38 * u),
            to,
        );
    }
    if special == 1 {
        let n = note(r + 7, 0.95 * beat, How::Veiled, 0.7).slides(r, 0.15 * beat, 0.75 * beat);
        d.play(n, on(1.0))?;
    }
    if special == 3 {
        d.fx(noises::soft_key(seed + 9), on(1.5), 0.6 * CLACK, to);
    }
    Ok(())
}

/// The strike: a bark, and the hump that runs up its body, a key and a half step at a time, into the crack.
pub(super) fn bite(d: &mut Desk, e: &Event, rest: &[&Event]) -> Played {
    let (t, ending, keys, crack) = (d.at(e.t), e.i(6), e.i(7).clamp(1, 12) as usize, e.f(8));
    let (pan, seed, beat) = (pan_of(e.f(3), e.f(4)), seed_at(e.t), d.beat);
    let r = d.root(t)?;
    if e.i(5) != 1 {
        // nobody there
        d.fx(noises::snap_air(seed), t, 0.8 * CLACK, pan);
        return d.play(note(r, 0.3 * beat, How::Air, 0.4), t);
    }
    d.fx(noises::jaws(0.0, seed), t, JAWS, pan);
    d.play(note(r, 0.25 * beat, How::Bark, BARK), t)?;
    if crack <= t {
        return Ok(());
    }
    if ending == 1 {
        // the neck goes round it
        d.fx(noises::swish(0.7 * beat, seed + 1), t + 0.25 * beat, 0.36, pan);
        let n = note(r + 7, 0.25 * beat, How::Held, 0.9).slides(r, 0.02, 0.2 * beat);
        return d.play(n, crack - 0.25 * beat);
    }
    let double = rest.iter().find(|n| n.kind == "op_crack").is_some_and(|n| n.i(8) == 3);
    // (the first half of a double ends on the fifth, and the second on the root)
    let r = if double { r + 7 } else { r };
    let first = hump(0, keys) * beat;
    let steps: Vec<(f64, i32)> = (0..keys)
        .map(|i| (hump(i, keys) * beat - first, r + (keys - i) as i32))
        .collect();
    let end = crack - t - first;
    d.fx(
        noises::swish((0.5 * beat).min(end), seed + 2),
        crack - (0.5 * beat).min(end),
        0.26,
        pan,
    );
    if keys >= 7 {
        return d.run(&steps, end, 0.45, 0.95, t + first);
    }
    for (j, &(at, m)) in steps.iter().enumerate() {
        let next = steps.get(j + 1).map_or(end, |s| s.0);
        let u = (j + 1) as f64 / keys as f64;
        d.play(note(m, 0.8 * (next - at), How::Short, 0.55 + 0.40 * u), t + first + at)?;
    }
    Ok(())
}

/// The enemy goes: with a crack, or, wound off the neck, as a spinning top.
pub(super) fn crack(d: &mut Desk, e: &Event) -> Played {
    let (t, how, slam) = (d.at(e.t), e.i(8), e.f(7));
    let (pan, seed, beat) = (pan_of(e.f(3), e.f(4)), seed_at(e.t), d.beat);
    let r = d.root(t)?;
    if how == 2 {
        d.fx(noises::whir(1.9 * beat, seed), t, 0.48, pan);
        d.fx(noises::blow(f64::from(r), 0.6, seed), t, 0.9 * BLOW, 0.0);
        let n = note(r + 7, 1.9 * beat, How::Flutter, 1.1).slides(r, TOP.0 * beat, TOP.1 * beat);
        return d.play(n.fades(0.4), t);
    }
    let first = how == 3;
    d.fx(noises::whip(seed), t, WHIP, pan);
    d.fx(noises::blow(f64::from(r), 1.0, seed), t, BLOW, 0.0);
    let m = if first { r + 7 } else { r };
    d.play(note(m, 0.5 * beat, How::Bark, 1.3 * BARK), t)?;
    if first {
        d.fx(noises::squash(seed + 1), t, ROPES, pan);
    }
    into_the_ropes(d, slam, pan_of(e.f(3) + 2.0 * e.f(5), e.f(4) + 2.0 * e.f(6)));
    Ok(())
}

/// Over which beats of the top the horn sinks from the fifth to the root: from, for how long.
const TOP: (f64, f64) = (0.15, 1.6);

/// The top touches a rope: a knock on the note the horn has just sunk to.
pub(super) fn spin(d: &mut Desk, e: &Event, t_top: f64) -> Played {
    let t = d.at(e.t);
    let u = (((e.t - t_top) / d.beat - TOP.0) / TOP.1).clamp(0.0, 1.0);
    let m = f64::from(d.root(d.at(t_top))?) + 7.0 * (1.0 - u * u);
    let (pan, seed) = (pan_of(e.f(4), e.f(5)), seed_at(e.t));
    d.fx(noises::drum(synth::mtof(m + 12.0), 0.8, seed), t, 0.45, pan);
    d.fx(noises::twang(synth::mtof(m + 12.0), seed), t, 0.28, pan);
    Ok(())
}

/// Somebody is thrown into the ropes at `t` (0: nobody is).
fn into_the_ropes(d: &mut Desk, t: f64, pan: f64) {
    if t > 0.0 {
        let seed = seed_at(t);
        d.fx(noises::squash(seed), t, ROPES, pan);
        d.fx(noises::twang(98.0, seed + 1), t + 0.07, 0.5 * ROPES, pan);
    }
}

/// It bit thin air: the head flies on into the ropes, the wrong note in its throat; they fire it back.
pub(super) fn miss(d: &mut Desk, e: &Event) -> Played {
    if e.i(5) != 1 {
        return Ok(());
    }
    let (beat, back, pan) = (d.beat, e.f(6), pan_of(e.f(3), e.f(4)));
    let (flat, fired) = (back - beat, back - 0.5 * beat);
    let r = d.root(d.at(e.t))?;
    let seed = seed_at(e.t);
    d.fx(noises::squash(seed), flat, 1.2 * ROPES, pan);
    let n = note(r + 1, 0.95 * beat, How::Choked, 0.95).slides(r, 0.5 * beat, 0.4 * beat);
    d.play(n, flat)?;
    d.fx(noises::twang(123.0, seed + 1), fired, 1.1 * ROPES, pan);
    d.fx(noises::swish(0.42 * beat, seed + 2), fired, 0.2, 0.5 * pan);
    Ok(())
}

/// Out of the ropes, from behind.
pub(super) fn back(d: &mut Desk, e: &Event) -> Played {
    let (t, pan, seed) = (d.at(e.t), pan_of(e.f(3), e.f(4)), seed_at(e.t));
    if e.i(5) != 1 {
        d.fx(noises::snap_air(seed), t, 0.7 * CLACK, pan);
        return Ok(());
    }
    d.fx(noises::jaws(0.1, seed), t, JAWS, pan);
    d.play(note(d.root(t)?, 0.4 * d.beat, How::Bark, BARK), t)
}

/// It plays dead: three of the four famous notes, softer and softer. The eye opens where the fourth should be.
pub(super) fn dead(d: &mut Desk, e: &Event) -> Played {
    let (t0, rolls) = (d.at(e.f(3)), e.f(5));
    flopped(d, t0, 0.5 * d.beat, 0.95)?;
    d.fx(noises::slide(0.5 * d.beat, seed_at(rolls)), rolls, 1.2 * SLIDE, d.pan);
    Ok(())
}

/// It flops on its back at `t`, and plays the three notes, `gap` seconds from one to the next.
pub(super) fn flopped(d: &mut Desk, t: f64, gap: f64, gain: f64) -> Played {
    d.fx(noises::flop(seed_at(t)), t, 0.7, d.pan);
    let home = d.tonic();
    for (j, &by) in DIES[..3].iter().enumerate() {
        let g = gain * [1.0, 0.72, 0.46][j];
        d.play(note(home + by, 0.85 * gap, How::Veiled, g), t + gap * j as f64)?;
    }
    Ok(())
}

/// Somebody hits an empty skin, and it sits behind them.
pub(super) fn skin(d: &mut Desk, e: &Event) {
    let (t, seed) = (e.t, seed_at(e.t));
    d.fx(noises::husk(0.42, seed), t, 0.42, pan_of(e.f(3), e.f(4)));
    d.fx(
        noises::slide(0.2, seed + 1),
        t + 0.05,
        0.8 * SLIDE,
        pan_of(e.f(5), e.f(6)),
    );
}

// ----------------------------------------------------------------------------------- FORBIDDEN FRUIT

/// The apple: a whisper, a silence, and everybody in the major: Haydn's trick in *The Creation* (1798), where there is light.
pub(super) fn fruit(d: &mut Desk, e: &Event, rest: &[&Event]) -> Played {
    let (t0, first, beat) = (e.f(3), e.i(4) == 1, d.beat);
    let on = |x: f64| t0 + x * beat;
    let (tree, apple, seed) = (pan_of(e.f(5), e.f(6)), pan_of(e.f(7), e.f(8)), seed_at(t0));
    let home = d.tonic();
    let h = f64::from(home);
    d.fx(noises::slide(0.8 * beat, seed), on(0.0), 1.1 * SLIDE, tree);
    d.play(note(home, 0.95 * beat, How::Veiled, 0.85), on(0.0))?;
    // (a bare fifth: whether it is a sad story is not said yet)
    let held = if first { 3.0 } else { 1.5 };
    let hush = synth::pad(&[h + 12.0, h + 19.0, h + 24.0], held * beat, 900.0, 0.3);
    d.fx(hush, on(0.0), 0.16, 0.0);
    if first {
        d.play(
            note(home + 7, 0.9 * beat, How::Veiled, 0.8).slides(home + 3, 0.2 * beat, 0.6 * beat),
            on(1.0),
        )?;
        d.play(
            note(home + 5, 0.9 * beat, How::Veiled, 0.8).slides(home + 2, 0.2 * beat, 0.6 * beat),
            on(2.0),
        )?;
    } else {
        d.play(
            note(home + 7, 0.45 * beat, How::Veiled, 0.85).slides(home + 3, 0.05 * beat, 0.35 * beat),
            on(1.0),
        )?;
    }
    for n in rest {
        match n.kind.as_str() {
            "opa_crime" => crime(d, n, home)?,
            "opa_point" => points(d, n, first, home, apple)?,
            "opa_bolt" => bolt(d, n, home)?,
            "opa_end" => break,
            _ => {}
        }
    }
    Ok(())
}

/// CHOMP; or it bounces off somebody's head.
fn crime(d: &mut Desk, e: &Event, home: i32) -> Played {
    let (t, pan, seed) = (d.at(e.f(6)), pan_of(e.f(4), e.f(5)), seed_at(e.f(6)));
    if e.i(3) == 3 {
        d.fx(noises::swish(0.4 * d.beat, seed), t - 0.42 * d.beat, 0.18, 0.5 * pan);
        d.fx(noises::bonk(seed), t, 0.5, pan);
        return d.play(note(home + 7, 0.2 * d.beat, How::Short, 0.9), t);
    }
    d.fx(noises::crunch(seed), t, 0.62, pan);
    d.play(note(home, 0.3 * d.beat, How::Short, 1.1), t)
}

/// The cloud stops over the snake, and the snake tells tales: the falling third of every playground. Then it whistles.
fn points(d: &mut Desk, e: &Event, first: bool, home: i32, pan: f64) -> Played {
    let (t, lock, bolt, beat) = (d.at(e.f(3)), d.at(e.f(4)), e.f(5), d.beat);
    let seed = seed_at(t);
    let from = t - beat;
    let secs = bolt - 0.5 * beat - from;
    d.fx(noises::thunder(secs, seed), from, 0.55, 0.4 * pan);
    d.fx(
        noises::roll(f64::from(home), secs, 0.15, 0.7, seed + 1),
        from,
        0.28,
        0.0,
    );
    let (gap, how) = if first { (0.5, How::Short) } else { (0.25, How::Choked) };
    d.play(note(home + 10, 0.7 * gap * beat, how, 0.9), t)?;
    d.play(note(home + 7, 0.9 * gap * beat, how, 0.9), t + gap * beat)?;
    if first {
        for (j, by) in [12, 14, 15].into_iter().enumerate() {
            let n = note(home + by, 0.12 * beat, How::Short, 0.62);
            d.play(n, lock + beat * j as f64 / 6.0)?;
        }
    }
    Ok(())
}

/// How long the snake's only major chord is held, beats.
pub(super) const LIGHT: f64 = 1.5;

/// The bolt.
fn bolt(d: &mut Desk, e: &Event, home: i32) -> Played {
    let (t, pan, seed) = (d.at(e.t), pan_of(e.f(3), e.f(4)), seed_at(e.t));
    let secs = LIGHT * d.beat;
    let h = f64::from(home);
    d.fx(noises::bolt(seed), t, 0.85, pan);
    let chord: Vec<f64> = [0.0, 7.0, 12.0, 16.0, 19.0, 24.0, 28.0]
        .iter()
        .map(|by| h + by)
        .collect();
    d.fx(noises::tutti(&chord, secs, seed), t, 0.60, 0.0);
    d.fx(noises::blow(h, 1.0, seed), t, BLOW, 0.0);
    d.fx(synth::crash(1.1), t, 0.10, 0.0);
    d.play(note(home, secs, How::Bark, 1.7), t)?;
    into_the_ropes(d, e.f(8), pan_of(e.f(3) + 2.0 * e.f(5), e.f(4) + 2.0 * e.f(6)));
    Ok(())
}

/// The enemy's own instrument is one of everybody.
pub(super) fn joins(d: &mut Desk, e: &Event) -> Played {
    for by in [4, 7] {
        d.enemy(12 + by, d.at(e.t), 0.8 * LIGHT * d.beat, 0.6)?;
    }
    Ok(())
}

// --------------------------------------------------------------------------------------------- SNAKE

/// The game: a square a note, the band a few plucked strings, then brushes, then nobody.
pub(super) fn game(d: &mut Desk, e: &Event, rest: &[&Event]) -> Played {
    let (t0, beat, home) = (e.f(3), d.beat, d.tonic());
    let on = |x: f64| t0 + x * beat;
    let (h, seed) = (f64::from(home), seed_at(t0));
    for (j, by) in [0.0, -5.0, 0.0, -5.0].into_iter().enumerate() {
        let x = j as f64;
        d.fx(noises::pizz(h + by, 0.42, seed + j as u64), on(x), 0.65, 0.0);
        if j < 3 {
            // (roots and fifths: the tune is a minor one in every key)
            for up in [12.0, 19.0] {
                d.fx(noises::pizz(h + up, 0.12, seed + 7 + j as u64), on(x + 0.5), 0.24, 0.15);
            }
        }
    }
    for j in 0..16u32 {
        let (x, u) = (4.0 + 0.25 * f64::from(j), f64::from(j) / 15.0);
        let hard = 0.25 + 0.55 * u + if j % 4 == 0 { 0.2 } else { 0.0 };
        d.fx(
            noises::brush(hard, seed + 20 + u64::from(j)),
            on(x),
            0.16 + 0.26 * hard,
            -0.1,
        );
        if j % 4 == 0 {
            d.fx(
                noises::drum(62.0, 0.5 + 0.4 * u, seed + 40),
                on(x),
                0.32 + 0.12 * u,
                0.0,
            );
        }
    }
    for (j, x) in [8.0, 8.5, 9.0].into_iter().enumerate() {
        d.fx(noises::drum(118.0 - 18.0 * j as f64, 0.9, seed + 50), on(x), 0.52, 0.0);
    }
    let mut filled = 0;
    for n in rest {
        let t = d.at(n.t);
        match n.kind.as_str() {
            "opb_step" => {
                let i = (n.i(3) - 1).clamp(0, 23) as usize;
                filled = i + 1;
                // (the last three stand as far apart as the first seven)
                let gap = if (7..21).contains(&i) { 0.25 } else { 0.5 };
                let u = i as f64 / 23.0;
                d.play(note(home + KING[i], 0.62 * gap * beat, How::Short, 0.62 + 0.55 * u), t)?;
                d.fx(noises::click(seed + i as u64), t, 0.20 + 0.07 * u, d.pan);
            }
            "opb_shove" => d.fx(
                synth::thud(0.12, 240.0, 95.0, seed_at(t)),
                t,
                0.32,
                pan_of(n.f(3), n.f(4)),
            ),
            "opb_look" => {
                d.play(note(home + LOOK, 1.95 * beat, How::Held, 1.05).fades(0.08), n.f(3))?;
            }
            "opb_bite" => gulp(d, n, filled, home)?,
            "opb_pop" => pop(d, n)?,
            "opb_end" => break,
            _ => {}
        }
    }
    Ok(())
}

/// It bites: the enemy, home at last, and its keys clap shut in one wave round everything it is; or itself.
fn gulp(d: &mut Desk, e: &Event, filled: usize, home: i32) -> Played {
    let (t, pan, seed, beat) = (d.at(e.t), pan_of(e.f(4), e.f(5)), seed_at(e.t), d.beat);
    d.fx(noises::jaws(0.5, seed), t, 1.3 * JAWS, pan);
    if e.i(3) != 1 {
        d.fx(noises::bonk(seed), t, 0.4, pan);
        d.play(note(home + WRONG, 1.3 * beat, How::Choked, 1.25).fades(0.5), t)?;
        d.fx(noises::springs(0.8 * beat, seed + 1), t + 0.25 * beat, 0.40, pan);
        return Ok(());
    }
    d.fx(noises::blow(f64::from(home), 1.0, seed), t, 1.15 * BLOW, 0.0);
    d.play(note(home, 0.25 * beat, How::Bark, 1.3 * BARK), t)?;
    let from = 0.22;
    let count = filled.max(1);
    let steps: Vec<(f64, i32)> = (0..count)
        .map(|j| {
            (
                (1.0 - from) * beat * j as f64 / count as f64,
                home + (count - 1 - j) as i32,
            )
        })
        .collect();
    d.run(&steps, (1.0 - from) * beat, 0.7, 1.15, t + from * beat)?;
    for j in 0..12u32 {
        let u = f64::from(j) / 12.0;
        let x = noises::clack(0.4 + 0.5 * u, seed + 3 + u64::from(j));
        d.fx(
            x,
            t + beat * (from + (1.0 - from) * u),
            CLACK * (0.4 + 0.3 * u),
            0.5 * pan,
        );
    }
    Ok(())
}

/// POP.
fn pop(d: &mut Desk, e: &Event) -> Played {
    let (t, pan, seed) = (d.at(e.t), pan_of(e.f(3), e.f(4)), seed_at(e.t));
    d.fx(noises::cork(seed), t, 1.25, pan);
    let home = d.home(t)?;
    d.fx(noises::blow(f64::from(home), 0.5, seed), t, 0.8 * BLOW, 0.0);
    d.play(note(home + 12, 0.2 * d.beat, How::Short, 1.45), t)?;
    let slam = e.f(7);
    if slam > 0.0 {
        let home = d.home(d.at(slam))?;
        d.play(note(home, 0.4 * d.beat, How::Bark, 0.9 * BARK), slam)?;
    }
    into_the_ropes(d, slam, pan_of(e.f(3) + 2.0 * e.f(5), e.f(4) + 2.0 * e.f(6)));
    Ok(())
}

// -------------------------------------------------------------------------------------- BAD HAIR DAY

/// Medusa: the famous phrase three times, each about twice as fast, as Berlioz has it; and once backwards.
pub(super) fn hair(d: &mut Desk, e: &Event, rest: &[&Event]) -> Played {
    let (t0, beat, home) = (e.f(3), d.beat, d.tonic());
    let on = |x: f64| t0 + x * beat;
    let (h, seed, pan) = (f64::from(home), seed_at(t0), pan_of(e.f(4), e.f(5)));
    // it rattles, and sees nothing
    for x in [0.0, 0.25] {
        d.fx(noises::clack(0.6, seed + (4.0 * x) as u64), on(x), 0.8 * CLACK, pan);
    }
    d.fx(noises::hiss(0.5 * beat, seed), on(0.0), 0.22, 0.0);
    d.fx(noises::swish(0.4 * beat, seed + 1), on(0.5), 0.24, 0.5 * pan);
    d.play(
        note(home + 7, 0.95 * beat, How::Veiled, 0.8).slides(home + 2, 0.2 * beat, 0.7 * beat),
        on(1.0),
    )?;
    // she rises, and all of it is asleep; on the fourth note her eyes open
    d.fx(noises::thunder(3.0 * beat, seed + 2), on(2.9), 0.36, 0.0);
    d.fx(noises::hiss(2.6 * beat, seed + 3), on(3.2), 0.13, 0.0);
    for (j, &by) in DIES[..4].iter().enumerate() {
        // (the fourth makes room for the first of the next)
        let long = if j < 3 { 0.92 } else { 0.45 };
        d.play(note(home + by, long * beat, How::Veiled, 0.95), on(3.0 + j as f64))?;
    }
    d.fx(noises::bell(h + 12.0, seed + 4), on(3.0), 0.42, 0.0);
    d.fx(noises::bell(h + 12.0, seed + 4), on(6.0), 0.50, 0.0);
    // the beams close in; it is stone on the fourth
    for (j, &by) in DIES[..4].iter().enumerate() {
        let t = on(6.5 + 0.5 * j as f64);
        d.play(note(home + by, 0.44 * beat, How::Held, 1.0), t)?;
        doubled(d, h + f64::from(by), t, 0.42, seed + j as u64);
    }
    // the hair bites, each time on a note
    for (j, &by) in DIES.iter().enumerate() {
        let t = on(8.25 + 0.25 * j as f64);
        d.play(note(home + by, 0.17 * beat, How::Short, 0.95 + 0.03 * j as f64), t)?;
        doubled(d, h + f64::from(by), t, 0.40, seed + 10 + j as u64);
    }
    let mut stone = None;
    for n in rest {
        let t = d.at(n.t);
        match n.kind.as_str() {
            "opc_stone" if n.i(3) == 1 => {
                let secs = (on(8.0) - n.t).max(0.3 * beat);
                d.fx(noises::creep(secs, seed + 20), n.t, 0.42, pan_of(n.f(4), n.f(5)));
            }
            "opc_stone" => {
                stone = Some(n.t);
                d.fx(noises::slab(seed + 21), t, 0.60, pan_of(n.f(4), n.f(5)));
            }
            "opc_hair" => {
                let (g, s) = (if n.i(6) == 1 { 0.8 } else { 0.45 }, seed + 22 + n.i(3).unsigned_abs());
                d.fx(noises::jaws(0.25, s), t, g * JAWS, pan_of(n.f(4), n.f(5)));
                d.fx(
                    noises::hiss(0.3 * beat, s),
                    t,
                    0.14,
                    if n.i(3) % 2 == 0 { 0.4 } else { -0.4 },
                );
            }
            "opc_ours" => ours(d, n, home)?,
            "opc_glance" => {
                d.fx(noises::bounce(seed + 30), t, 0.36, 0.3);
                d.fx(noises::bounce(seed + 31), t + 0.05, 0.26, -0.3);
                // the beams come back, and so does the tune
                for (j, &by) in DIES[..4].iter().rev().enumerate() {
                    let n = note(home + by, 0.23 * beat, How::Veiled, 0.95 - 0.1 * j as f64);
                    d.play(n, t + 0.25 * beat * j as f64)?;
                }
                d.fx(noises::creep(0.5 * beat, seed + 32), on(12.0), 0.36, 0.0);
            }
            "opc_hop" => {
                let to = pan_of(n.f(3), n.f(4));
                d.fx(synth::thud(0.16, 210.0, 80.0, seed), n.f(5), 0.55, to);
                d.fx(noises::soft_key(seed + 33), n.f(5) + 0.03, 0.30, to);
            }
            "opc_end" => break,
            _ => {}
        }
    }
    // her beams, one from each side, until it is stone
    let secs = (stone.unwrap_or(on(8.0)) - on(6.0)).clamp(0.2, 4.0 * beat);
    let f = synth::mtof(h + 24.0);
    for (j, side) in [-0.5, 0.5].into_iter().enumerate() {
        d.fx(
            noises::beams(secs, f, 1.19 * f, seed + 50 + j as u64),
            on(6.0),
            0.15,
            side,
        );
    }
    Ok(())
}

/// The band plucks along, an octave under.
fn doubled(d: &mut Desk, m: f64, t: f64, gain: f64, seed: u64) {
    d.fx(noises::pizz(m - 12.0, 0.3, seed), t, gain, 0.0);
    d.fx(noises::pizz(m, 0.22, seed + 1), t, 0.5 * gain, 0.2);
}

/// OURS: its longest strike, on the lowest note there is, an octave under the tune.
fn ours(d: &mut Desk, e: &Event, home: i32) -> Played {
    let (t, pan, seed) = (d.at(e.t), pan_of(e.f(3), e.f(4)), seed_at(e.t));
    if e.i(5) != 1 {
        d.fx(noises::snap_air(seed), t, CLACK, pan);
        return d.play(note(home + 1, 0.4 * d.beat, How::Choked, 1.0), t);
    }
    d.fx(noises::jaws(1.0, seed), t, 1.2 * JAWS, pan);
    d.fx(noises::burst(seed + 1), t, 0.85, pan);
    d.fx(noises::blow(f64::from(home), 1.0, seed), t, 1.15 * BLOW, 0.0);
    d.play(note(home, 0.5 * d.beat, How::Bark, 1.2 * BARK), t)
}

/// She crumbles behind it, over the longest and lowest note of the move.
pub(super) fn crumbles(d: &mut Desk, e: &Event) -> Played {
    if e.i(3) != 1 {
        return Ok(());
    }
    let (t, beat, seed) = (d.at(e.t), d.beat, seed_at(e.t));
    let home = d.home(t)?;
    d.fx(noises::rubble(2.2 * beat, seed), t, 0.75, 0.0);
    d.fx(
        noises::roll(f64::from(home), 1.9 * beat, 0.9, 0.2, seed + 1),
        t,
        0.30,
        0.0,
    );
    d.play(note(home, 1.9 * beat, How::Veiled, 0.9).fades(0.35), t)
}

#[cfg(test)]
mod tests {
    use super::super::super::voice::REGISTER;
    use super::*;

    /// Every note of the quoted tunes and of the longest run is on the horn in every key.
    #[test]
    fn every_note_is_on_the_horn_in_every_key() {
        for home in 35..=46 {
            let run = [1, 11, 7 + 11, 23, 24 - 1];
            for by in DIES.iter().chain(&KING).chain(&run).chain(&[LOOK, WRONG]) {
                assert!((REGISTER.0..=REGISTER.1).contains(&(home + by)), "{home} + {by}");
            }
        }
    }

    /// The whip's wave: a quarter after the bite, faster and faster, and the crack is where the next key would be.
    #[test]
    fn the_hump_runs_faster_and_faster() {
        for k in 4..=11 {
            let at: Vec<f64> = (0..=k).map(|i| hump(i, k)).collect();
            assert!((at[0] - 0.25).abs() < 1e-9 && (at[k] - 1.0).abs() < 1e-9);
            let gaps: Vec<f64> = at.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(gaps.windows(2).all(|g| g[1] < g[0]), "{k}: {gaps:?}");
        }
    }
}
