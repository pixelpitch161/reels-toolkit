//! What the Ukulele's second form plays while it surfs: the waves, a wipeout, and its three specials, beat by beat as the
//! picture has them.

use bf_sound::synth;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::Technique;

use super::super::look::form2::story::{Lava, Palm, Story, Surf, Tube, Wipe};
use super::strings::Four;
use super::{Desk, Dip, FIRST, HUSH, LAST, noises, seed_at, strings, within};
use bf_core::surfing::Kind;

/// How heavy a wave's water is, by its kind.
fn weight(kind: Kind) -> f64 {
    match kind {
        Kind::Nose => 0.3,
        Kind::Axe => 0.62,
        Kind::Falls => 1.0,
    }
}

/// A low half, whole or no silence before a wave lands.
fn hole(from: f64, to: f64, down: f64) -> Dip {
    Dip::before(from, to - 0.02, down)
}

/// Every time the band gives way.
pub(super) fn silences(s: &Story) -> Vec<Dip> {
    let mut all = Vec::new();
    for w in &s.surfs {
        let at = |b: f64| w.w.ta + b * w.w.beat;
        if w.w.fell.is_some_and(|f| f < at(1.0)) {
            continue;
        }
        match w.w.kind {
            Kind::Nose => {}
            Kind::Axe => all.push(hole(at(1.0), at(2.0), 0.4)),
            Kind::Falls => all.push(hole(at(1.0), at(2.0), HUSH)),
        }
    }
    for w in &s.wipes {
        all.push(Dip {
            a: w.t + 0.06,
            z: w.land,
            to: 0.12,
            foe: 0.45,
            go: 0.08,
            back: 0.05,
        });
    }
    for p in &s.palms {
        // the longest joke it has is that nobody plays
        all.push(Dip {
            a: p.t0,
            z: (p.t0 + 7.95 * p.beat).min(p.end + 0.6 * p.beat),
            to: HUSH,
            foe: 0.12,
            go: 0.08,
            back: 0.06,
        });
    }
    for l in &s.lavas {
        let at = |b: f64| l.at(b).min(l.end);
        let mut dip = |a: f64, z: f64, to: f64, back: f64| {
            if at(z) > at(a) + 0.05 {
                all.push(Dip {
                    a: at(a),
                    z: at(z),
                    to,
                    foe: 2.0 * to,
                    go: 0.08,
                    back,
                });
            }
        };
        dip(0.0, 6.0, 0.14, 0.02);
        dip(5.95, 7.0, 0.02, 0.02);
        dip(6.95, 10.0, 0.14, 0.02);
        dip(9.95, 11.9, 0.05, 0.3);
    }
    if let Some(d) = &s.tube {
        let end = d.end.unwrap_or(f64::MAX);
        all.push(Dip {
            a: d.t0,
            z: d.at(20.0).min(end),
            to: 0.0,
            foe: 0.0,
            go: 0.12,
            back: 0.02,
        });
        if let Some(r) = d.ripples.get(1) {
            // and once more, for something very small
            all.push(Dip {
                a: r.0 - 0.2,
                z: r.1,
                to: 0.03,
                foe: 0.03,
                go: 0.4,
                back: 0.1,
            });
        }
    }
    all
}

// ------------------------------------------------------------------ SURF'S UP

/// A wave, from the paddling on the bar's first beat to the ropes.
pub(super) fn wave(d: &mut Desk, w: &Surf) -> Played {
    let beat = w.w.beat;
    let at = |b: f64| w.w.ta + b * beat;
    let kind = w.w.kind;
    let big = weight(kind);
    let fell = w.w.fell.unwrap_or(f64::MAX);
    let seed = 200 + 7 * w.n as u64;
    let got = w.catch.map(|c| c.1);
    // the water: it comes, it takes hold, it breaks
    let rush = if kind == Kind::Falls { 2.0 } else { 1.5 };
    d.fx_until(noises::surge(rush * beat, big, seed), at(-1.0), 0.12 + 0.22 * big, fell);
    if fell < at(kind.blow()) {
        // (nobody on it any more: it falls down where it is)
        return Ok(());
    }
    let hits = matches!(got, Some(0 | 1));
    let land = at(kind.blow());
    d.fx(
        noises::breaks(big, seed + 1),
        land,
        (0.26 + 0.42 * big) * if hits { 1.0 } else { 0.55 },
    );
    if hits && !w.empty {
        // the wood of the board, or its lip, on somebody
        d.fx(noises::knock(0.6 + 0.4 * big, seed + 2), land, 0.34);
    }
    if kind == Kind::Nose && hits {
        d.fx(noises::spray(0.3, seed + 3), land, 0.24);
    }
    if kind == Kind::Falls {
        d.fx(synth::kick(1.0, 0.3, 120.0, 42.0), land, 0.42);
        d.fx(synth::crash(1.1), land, 0.13);
    } else if kind == Kind::Axe {
        d.fx(synth::crash(0.8), land, 0.09);
    }
    if w.empty {
        // somebody has it by the neck: a dead string, and the sea does the rest
        d.say(strings::muted(d.open[1], 1, 0.8, seed), at(0.5), 0.7);
        return Ok(());
    }
    strums(d, w)?;
    Ok(())
}

/// The ukulele on a wave.
fn strums(d: &mut Desk, w: &Surf) -> Played {
    let beat = w.w.beat;
    let at = |b: f64| w.w.ta + b * beat;
    let seed = 400 + 13 * w.n as u64;
    // what has passed since the fight began makes it no higher, only heavier
    let set = (w.n - 1) / 3;
    match w.w.kind {
        Kind::Nose => {
            d.stroke(false, at(-1.0), 0.85 * beat, 1.05)?;
            d.stroke(false, at(0.0), 0.4 * beat, 0.95)?;
            // the stroke the nose lands on is the widest
            let c = d.shape(at(0.5))?;
            d.fan(&c, at(0.5), 0.8 * beat, 1.2);
            d.stroke(true, at(1.5), 0.4 * beat, 0.95)?;
            d.stroke(false, at(2.0), 0.4 * beat, 0.95)?;
            d.stroke(true, at(2.5), 0.4 * beat, 0.9)?;
        }
        Kind::Axe => {
            d.stroke(false, at(-1.0), 0.85 * beat, 1.05)?;
            d.stroke(false, at(0.0), 0.4 * beat, 1.0)?;
            // it takes off, and there is nothing under it
            d.stroke(true, at(0.5), 0.3 * beat, 1.15)?;
            for b in [1.0, 1.5] {
                d.fx(synth::hat(0.05, false), at(b), 0.10);
            }
            let c = d.shape(at(2.0))?;
            d.fan(&c, at(2.0), 0.45 * beat, 1.45);
            d.stroke(true, at(2.5), 0.45 * beat, 1.0)?;
        }
        Kind::Falls => {
            let low = d.shape(at(0.0))?[1];
            for i in 0..8u32 {
                let u = f64::from(i) / 7.0;
                let t = at(-1.0 + 0.25 * f64::from(i));
                let how = if u < 0.4 { Technique::Thumb } else { Technique::Nails };
                let x = strings::pick(low, 1, 0.3 + 0.7 * u, 0.24 * beat, how, seed + u64::from(i));
                d.say(x, t, 0.5 + 0.85 * u);
                d.fx(
                    noises::tom(if i % 4 < 2 { 92.0 } else { 78.0 }, 0.3 + 0.7 * u, seed + 9),
                    t,
                    0.05 + 0.24 * u,
                );
                if set >= 1 && i % 2 == 0 {
                    d.fx(synth::kick(0.7, 0.18, 110.0, 44.0), t, 0.10 + 0.16 * u);
                }
                if set >= 2 {
                    d.bass(low, t, 0.23 * beat, 0.3 + 0.7 * u);
                }
            }
            let c = d.shape(at(2.0))?;
            d.chunk(&c, at(2.0), 1.7);
            d.note(low, at(2.0), 1.0, 0.4 * beat, 1.3);
            // out of the eye
            d.stroke(true, at(2.5), 0.5 * beat, 1.5)?;
        }
    }
    Ok(())
}

/// It has lost its board: the open strings one by one, the high one last, and that one is where the board lands.
pub(super) fn wipeout(d: &mut Desk, w: &Wipe) {
    d.fx(noises::breaks(0.5, seed_at(w.t)), w.t, 0.5);
    let gap = (w.land - w.t) / 3.0;
    for (i, j) in [3, 2, 1].into_iter().enumerate() {
        let t = w.t + gap * i as f64;
        let x = strings::pick(
            d.open[j],
            j,
            0.75,
            f64::min(0.95 * gap, 0.5),
            Technique::Nails,
            seed_at(t),
        );
        d.say(x, t, 0.95);
    }
    let on_head = w.bonk.is_some_and(|b| b.3);
    let x = strings::pick(d.open[0], 0, 0.9, 0.5, Technique::Nails, 91);
    d.say(x, w.land, 1.1);
    d.fx(noises::knock(1.0, 92), w.land, 0.5);
    if on_head {
        d.fx(noises::bonk(93), w.land, 0.45);
    }
}

// ------------------------------------------------------------------ FACEPALM

/// Four half steps down, the hand, and two coconuts that sound exactly alike.
pub(super) fn palm(d: &mut Desk, p: &Palm) -> Played {
    let beat = p.beat;
    let at = |b: f64| p.t0 + b * beat;
    let end = p.end + 0.02;
    // it shoots up out of the canvas
    if at(0.0) < end {
        let x = strings::slide(d.open[1], 1, 0.85, 0.02, 0.42 * beat, -12.0);
        d.say(strings::upto(x, 0.8 * beat, 0.05), at(0.0), 1.2);
        d.fx(noises::boing(96.0, 0.7 * beat, 301), at(0.0), 0.16);
    }
    for (i, &t) in p.notches.iter().enumerate() {
        let m = d.open[0] - i as f64;
        let j = d.on(m);
        d.say(
            strings::pick(m, j, 0.9, 0.16 * beat, Technique::Nails, 310 + i as u64),
            t,
            1.25,
        );
        d.bass(m, t, 0.3 * beat, 1.0);
        d.fx(noises::knock(0.25, 320 + i as u64), t, 0.28);
        d.fx(noises::creak(0.38 * beat, 330 + i as u64), t + 0.05, 0.13);
    }
    let Some((t, _, hit)) = p.smack else {
        return Ok(());
    };
    d.fx(synth::whoosh(0.16, 300.0, 2600.0, true, 341), t - 0.16, 0.12);
    d.fx(noises::slap(342), t, if hit { 1.05 } else { 0.7 });
    d.fx(synth::kick(1.0, 0.3, 130.0, 42.0), t, 0.4);
    let c = d.shape(t)?;
    d.chunk(&c, t, 1.9);
    // and up again, and it cannot stop
    let up = at(5.5);
    if up < end {
        d.fx(noises::boing(128.0, 1.7 * beat, 343), up, 0.30);
        for (i, j) in [0, 1, 2, 3].into_iter().enumerate() {
            let t = up + 0.25 * beat * i as f64;
            d.note(d.open[j], t, 0.45, 0.6 * beat, 0.7);
        }
    }
    for n in &p.nuts {
        if n.hit {
            d.fx(noises::bonk(7), n.land, 0.62);
        } else {
            d.fx(noises::tom(150.0, 0.3, 8), n.land, 0.3);
            d.fx(noises::knock(0.4, 9), n.land, 0.24);
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ FLOOR IS LAVA

/// The riff in eighths, from the beat after the eruption: half steps from its lowest note. It never gets anywhere.
const RIFF: [f64; 6] = [0.0, 0.0, 1.0, 0.0, -2.0, 0.0];

/// The chord it all hangs on: a string a rock.
fn rocks(d: &Desk, l: &Lava) -> Result<Four, bf_sound::music::MusicError> {
    d.shape(l.at(2.0))
}

/// The floor, the rocks, the riff, and nothing; the ride, a wave, and what is left ticks.
pub(super) fn lava(d: &mut Desk, l: &Lava) -> Played {
    let beat = l.beat;
    let at = |b: f64| l.at(b);
    let end = l.end + 0.02;
    let c = rocks(d, l)?;
    let low = c[1];
    d.fx_until(noises::rumble(2.0 * beat, 351), at(0.0), 0.62, end);
    for i in 0..8u32 {
        let u = f64::from(i) / 7.0;
        let t = at(0.25 * f64::from(i));
        if t < end {
            d.say(
                strings::muted(low, 1, 0.3 + 0.6 * u, 360 + u64::from(i)),
                t,
                0.35 + 0.6 * u,
            );
            d.fx(noises::tom(66.0, 0.2 + 0.6 * u, 361), t, 0.05 + 0.2 * u);
        }
    }
    if at(2.0) < end {
        // the floor is lava
        d.fx(noises::drum(1.0, 352), at(2.0), 0.7);
        d.fx(noises::slap(353), at(2.0), 0.3);
        d.fx(synth::whoosh(0.7 * beat, 180.0, 1500.0, true, 354), at(2.0), 0.16);
        d.fx_until(noises::rumble(3.9 * beat, 355), at(2.0), 0.34, end.min(at(6.0)));
        for (j, m) in c.iter().enumerate() {
            d.note(*m, at(2.0 + 0.25 * j as f64), 0.9, 0.5 * beat, 1.15);
            d.fx(noises::knock(0.7, 356 + j as u64), at(2.0 + 0.25 * j as f64), 0.2);
        }
    }
    for (i, by) in RIFF.into_iter().enumerate() {
        let b = 3.0 + 0.5 * i as f64;
        if at(b) < end {
            for h in [0.0, 0.25] {
                let x = strings::pick(low + by, 1, 0.85, 0.2 * beat, Technique::Nails, 370 + i as u64);
                d.say(x, at(b + h), if h == 0.0 { 1.1 } else { 0.8 });
            }
            d.bass(low + by, at(b), 0.42 * beat, 1.0);
            if i % 2 == 0 {
                d.fx(noises::tom(74.0, 0.8, 371), at(b), 0.32);
            }
        }
    }
    // a rock under somebody says its own note, and is gone
    for (i, p) in l.pops.iter().enumerate() {
        if let Some(&r) = l.rocks.get(i) {
            d.say(
                strings::roll(&[c[r % 4]; 4], 0.8, 0.0, false, 0.35 * beat, 380),
                p.t1,
                0.9,
            );
        }
        d.fx(noises::blub(150.0, 0.12), p.t, 0.34);
        d.fx(noises::knock(0.8, 381), p.t1, 0.36);
    }
    for (i, s) in l.sinks.iter().enumerate() {
        for n in 0..4u32 {
            let f = 260.0 - 38.0 * f64::from(n);
            d.fx(
                noises::blub(f, 0.1),
                s.0 + 0.09 * f64::from(n),
                0.30 - 0.04 * f64::from(n),
            );
        }
        d.fx(noises::hiss(0.45, 385 + i as u64), s.0 + 0.04, 0.24);
    }
    if let Some((from, until, _, _)) = l.ride {
        d.fx_until(noises::rumble((until - from).max(0.2), 390), from, 0.3, end);
        for i in 0..3u32 {
            let t = from + f64::from(i) * beat;
            if t < until - 0.05 {
                d.fx(noises::tom(74.0, 0.9, 391), t, 0.36);
                d.fx(noises::tom(98.0, 0.6, 392), t + 0.75 * beat, 0.2);
                d.bass(low, t, 0.42 * beat, 1.1);
                d.bass(low + RIFF[2 * i as usize], t + 0.5 * beat, 0.42 * beat, 1.0);
                d.chunk(&c, t + 0.5 * beat, 1.1);
            }
        }
    }
    for (i, v) in l.carves.iter().enumerate() {
        // red water does not spray, it slops
        d.fx(noises::blub(105.0 + 18.0 * i as f64, 0.2), v.0, 0.42);
        d.fx(noises::knock(0.9, 395 + i as u64), v.0, 0.3);
        d.fx(noises::hiss(0.35, 396 + i as u64), v.0 + 0.02, 0.18);
    }
    if let Some((t, _, _)) = l.hiss {
        // and at last there is a wave
        d.fx(noises::surge(0.9 * beat, 0.7, 401), t - 0.9 * beat, 0.34);
        d.fx(noises::breaks(0.75, 402), t, 0.7);
        d.fx(noises::hiss(1.5 * beat, 403), t + 0.03, 0.85);
        d.fx(synth::crash(1.0), t, 0.13);
        d.fan(&c, t, 1.1 * beat, 1.5);
        for (i, b) in [0.75, 1.0, 1.3].into_iter().enumerate() {
            d.fx(noises::nail(404 + i as u64), t + b * beat, 0.34 - 0.08 * i as f64);
        }
        d.say(strings::harmonic(d.open[0], 0, 0.45, 0.8 * beat), t + 1.5 * beat, 0.5);
    }
    Ok(())
}

/// Who is ridden has to play the riff itself.
pub(super) fn ridden(d: &mut Desk, l: &Lava) -> Played {
    let Some((from, until, _, _)) = l.ride else {
        return Ok(());
    };
    let low = rocks(d, l)?[1];
    let m = within(low, d.ctx.voices[1 - d.k].register());
    for (i, by) in RIFF.into_iter().enumerate() {
        let t = from + 0.5 * l.beat * i as f64;
        if t < until - 0.05 && t < d.over {
            d.enemy(m + by, t, 0.4 * l.beat, 1.15)?;
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ HANG TEN

/// What a pick does with a note of a surf band: four sixteenths of it, through the spring.
fn surfed(d: &mut Desk, midi: f64, t: f64, beats: f64, beat: f64) {
    let s16 = 0.25 * beat;
    // (as long as it can on its lowest string: never a note higher than when it was tender)
    let j = if midi <= d.open[1] + 12.01 { 1 } else { d.on(midi) };
    let x = strings::tremolo(midi, j, beats * beat, s16, 0.95, 1.0, seed_at(t));
    d.say(noises::spring(&x, 0.42), t, 1.5);
}

/// One line of an old farewell, tenderly, as a surf band has it, from inside the wave; and its last note.
pub(super) fn tube(d: &mut Desk, s: &Tube) -> Played {
    let beat = s.beat;
    let at = |b: f64| s.at(b);
    let home = d.tonic();
    let end = s.end.or(s.shut).unwrap_or(f64::MAX) + 0.02;
    // the sea leaves
    let mut out = noises::surge(2.7 * beat, 0.6, 501);
    out.reverse();
    d.fx_until(out, at(0.0), 0.36, end);
    for (i, r) in s.ripples.iter().enumerate() {
        // the smallest wave there is, and it is the first note of the song
        d.say(
            strings::harmonic(home - 5.0, d.on(home - 5.0), 0.4, 0.9 * beat),
            r.1,
            if i == 0 { 0.7 } else { 0.95 },
        );
        d.fx(noises::blub(880.0, 0.07), r.1, 0.2);
    }
    // it is alone with its tune, and something gets up behind it
    d.fx_until(noises::surge(3.4 * beat, 1.0, 502), at(4.6), 0.5, end);
    for &(b, by, long) in FIRST[0] {
        if at(4.0 + b) < end {
            d.note(home + by, at(4.0 + b), 0.55, 0.97 * long * beat, 1.3);
        }
    }
    for i in 0..4u32 {
        if at(7.0) < end {
            let u = f64::from(i) / 3.0;
            d.fx(
                noises::tom(120.0 - 14.0 * f64::from(i), 0.5 + 0.5 * u, 503),
                at(7.0 + 0.25 * f64::from(i)),
                0.2 + 0.2 * u,
            );
        }
    }
    if at(8.0) < end {
        band(d, s, home, end);
    }
    // inside: dry and close, and the sea is on the other side of a wall
    if at(12.0) < end {
        d.fx_until(noises::inside(6.0 * beat, 505), at(12.0), 0.55, end.min(at(18.0)));
        for &(b, by, _) in &FIRST[1][..2] {
            d.note(home + by, at(12.0 + b), 0.7, 0.9 * beat, 1.15);
        }
        // four steps to the nose, on bare feet
        for i in 0..4u32 {
            d.fx(
                noises::knock(0.5, 510 + u64::from(i)),
                at(12.0 + 0.5 * f64::from(i)),
                0.34,
            );
        }
        let mut x = strings::tremolo(home + 4.0, d.on(home + 4.0), 0.95 * beat, beat / 6.0, 0.3, 0.8, 514);
        x.reverse();
        d.say(x, at(14.0), 0.9);
    }
    // three knocks on ten toes, and the song is in them
    for (i, by) in [0.0, -1.0, 0.0].into_iter().enumerate() {
        let t = at(15.0 + i as f64);
        if t < end {
            let c = d.shape(t)?;
            d.chunk(&c, t, 1.1);
            d.note(home + by, t, 0.9, 0.5 * beat, 1.4);
            d.fx(noises::bonk(520), t, 0.5);
            d.fx(noises::tom(82.0, 0.8, 521), t, 0.3);
        }
    }
    if at(18.0) < end {
        // it shuts
        d.fx(noises::breaks(1.0, 530), at(18.0), 1.5);
        d.fx(noises::drum(1.0, 531), at(18.0), 0.6);
        d.fx(synth::crash(1.6), at(18.0), 0.24);
        for &(b, by, _) in &LAST[2..4] {
            // (all four strings, the tune on top)
            let top = home + by;
            let under = [top - 4.0, top - 9.0, top - 7.0, top];
            d.say(
                strings::roll(&under.map(|m| m.max(d.open[1])), 0.95, 0.009, false, 0.5 * beat, 532),
                at(16.0 + b),
                1.6,
            );
        }
    }
    if at(19.0) < end {
        // there is nobody in the ring. The song has one note to go
        d.note(home - 1.0, at(19.0), 0.6, 1.0 * beat, 1.15);
    }
    if at(20.0) < end && s.hits.iter().any(|h| h.1 == 6) {
        let c = [home, home - 5.0, home, home + 4.0];
        d.fan(&c, at(20.0), 2.0 * beat, 1.7);
        d.fx(noises::drum(0.9, 540), at(20.0), 0.55);
        d.fx(noises::breaks(0.2, 541), at(20.0), 0.3);
        d.bass(home, at(20.0), 1.8 * beat, 1.2);
    }
    Ok(())
}

/// Four beats of a surf band: the same tune, and the ring goes round two corners.
fn band(d: &mut Desk, s: &Tube, home: f64, end: f64) {
    let beat = s.beat;
    let at = |b: f64| s.at(8.0 + b);
    for &(b, by, long) in FIRST[0] {
        surfed(d, home + by, at(b), long, beat);
    }
    let four = home + 5.0;
    for i in 0..8u32 {
        let b = 0.5 * f64::from(i);
        let by = [0.0, 0.0, 4.0, 4.0, 7.0, 7.0, 4.0, 4.0][i as usize];
        d.bass(four + by - 12.0, at(b), 0.42 * beat, 1.1);
        d.fx(synth::hat(0.04, false), at(b), 0.12);
    }
    for b in [0.0, 1.5, 2.0] {
        d.fx(synth::kick(1.0, 0.24, 120.0, 45.0), at(b), 0.42);
    }
    for b in [1.0, 1.5, 3.0] {
        d.fx(synth::snare(0.16), at(b), 0.26);
    }
    d.fx_until(noises::inside(4.0 * beat, 550), at(0.0), 0.5, end);
    // the frame and the ropes
    for (i, h) in s.hits.iter().filter(|h| h.1 < 2).enumerate() {
        d.fx(noises::breaks(0.8, 551 + i as u64), h.0, 0.8);
        d.fx(synth::crash(0.9), h.0, 0.14);
        d.fx(noises::drum(0.9, 553), h.0, 0.4);
    }
}

/// The nose dips, and the enemy goes down the whole ring on its back, and down its own scale.
pub(super) fn slides_off(d: &mut Desk, s: &Tube) -> Played {
    let t = s.at(14.0);
    if t > d.over || s.end.is_some_and(|e| e < t) || s.shut.is_some_and(|e| e < t) {
        return Ok(());
    }
    let top = within(d.tonic() + 4.0, d.ctx.voices[1 - d.k].register());
    let low = d.ctx.voices[1 - d.k].register().0;
    for (i, by) in [0.0, -2.0, -4.0, -5.0, -7.0, -9.0, -11.0, -12.0]
        .into_iter()
        .enumerate()
    {
        let m = top + by;
        if m >= f64::from(low) {
            d.enemy(m, t + 0.115 * s.beat * i as f64, 0.13 * s.beat, 0.95)?;
        }
    }
    Ok(())
}
