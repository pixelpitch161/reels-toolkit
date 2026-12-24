//! The second form's part on made-up deeds: that nobody plays the A before it does, in any key; that its chords stand in the
//! right bars; that the band is silent where it does not dare; that form 1 has none of it; and that the last A comes out of
//! silence in each of the four endings.

use bf_core::event::Value;
use bf_core::fightfile::{FightFile, REWORK};
use bf_core::harmony::parse_chord;
use bf_core::show::Show;
use bf_sound::mix::Mix;
use bf_sound::traits::Sound;

use super::super::PianoSound;
use super::*;
use crate::SoundBuild;

/// The A, where nothing is transposed.
const A: i32 = 9;

fn n(x: i64) -> Value {
    Value::Int(x)
}
fn x(x: f64) -> Value {
    Value::Float(x)
}

/// What the PIANO on side `k` does `q` beats of `beat` after `t0`.
struct By {
    k: i64,
    t0: f64,
    beat: f64,
    all: Vec<Event>,
}

impl By {
    fn new(k: usize, t0: f64, beat: f64) -> By {
        By {
            k: k as i64,
            t0,
            beat,
            all: Vec::new(),
        }
    }

    fn at(&self, q: f64) -> f64 {
        self.t0 + q * self.beat
    }

    fn does(&mut self, q: f64, kind: &str, rest: Vec<Value>) {
        let mut fields = vec![n(self.k)];
        fields.extend(rest);
        self.all.push(Event {
            t: self.at(q),
            kind: kind.into(),
            fields,
        });
    }

    /// Its eight notes from beat `q` on, an eighth each.
    fn tune(&mut self, q: f64, stage: i64) {
        let notes = [
            (key::E, 76),
            (key::DS, 75),
            (key::E, 76),
            (key::DS, 75),
            (key::E, 76),
            (key::B, 71),
            (key::D, 74),
            (key::C, 72),
        ];
        for (i, (k, m)) in notes.into_iter().enumerate() {
            self.does(
                q + 0.5 * i as f64,
                "pn_note",
                vec![n(i as i64), n(k), n(0), n(m), n(stage), n(0)],
            );
        }
    }

    /// A whole tune: eight notes, a hole of kind `how`, `long` beats long, and the wrong key.
    fn round(&mut self, q: f64, how: i64, long: f64) {
        let (over, stamp) = (self.at(q + 4.0), self.at(q + 4.0 + long));
        self.does(
            q,
            "pn_round",
            vec![n(1), n(1), n(0), x(over), x(stamp), x(stamp), n(how)],
        );
        self.tune(q, 1);
        self.does(q + 4.0, "pn_hole", vec![n(1), n(how), x(long * self.beat)]);
        self.does(q + 4.0 + long, "pn_stamp", vec![n(0), n(key::G)]);
    }

    /// Everything it can do, in 64 beats.
    fn everything(mut self) -> Vec<Event> {
        // (it opens on FIGHT!, two bars before)
        self.does(-8.0, "pn_open", vec![]);
        self.does(0.0, "pn_pose", vec![]);
        self.round(0.0, 0, 2.0);
        self.does(6.0, "pn_ham", vec![n(1), n(0), n(key::G), n(1)]);
        let hit = |s: &str, q: f64, e: &By| Event {
            t: e.at(q),
            kind: "hit".into(),
            fields: vec![
                n(e.k),
                n(1 - e.k),
                x(1.0),
                x(0.0),
                x(0.0),
                Value::Str(s.into()),
                n(key::G),
            ],
        };
        let hits = [
            hit("sour", 7.0, &self),
            hit("ropes", 7.6, &self),
            hit("key", 1.0, &self),
        ];
        self.all.extend(hits);
        self.does(7.0, "pn_end", vec![n(1), x(0.0), x(0.0), n(1)]);
        // CHOPSTICKS
        for i in 0..11 {
            self.does(8.0 + 0.5 * f64::from(i), "pnc_tap", vec![n(i64::from(i)), n(65), n(67)]);
        }
        self.does(14.0, "pnc_clap", vec![x(0.0), x(0.0), n(1)]);
        self.does(15.0, "pnc_flick", vec![]);
        // INSIDE JOB
        self.does(16.0, "pnj_start", vec![x(0.0), x(0.0), n(0)]);
        self.does(16.5, "pnj_open", vec![x(self.at(17.5))]);
        self.does(17.5, "pnj_clap", vec![x(0.0), x(0.0), n(1)]);
        for (i, (q, m)) in [(18.0, 64), (18.5, 72), (19.5, 64), (20.0, 72), (21.0, 64), (21.5, 72)]
            .into_iter()
            .enumerate()
        {
            self.does(q, "pnj_key", vec![n(i as i64), n(m)]);
        }
        self.does(23.0, "pnj_knock", vec![]);
        self.does(24.5, "pnj_shiver", vec![n(0), n(71)]);
        self.does(25.0, "pnj_shiver", vec![n(1), n(74)]);
        self.does(25.5, "pnj_pop", vec![]);
        self.does(28.0, "pnj_end", vec![n(1)]);
        // RIGHT NOTE
        self.does(32.0, "pnr_start", vec![n(1)]);
        self.tune(32.0, 4);
        self.does(37.0, "pnr_thrown", vec![x(0.0), x(0.0), x(self.at(39.0))]);
        self.does(39.0, "pnr_sit", vec![]);
        self.does(40.0, "pnr_shut", vec![]);
        self.does(42.0, "pn_a", vec![x(0.0), x(0.0), n(1)]);
        self.does(46.0, "pnr_land", vec![]);
        for (i, m) in [60, 64, 69, 71].into_iter().enumerate() {
            let falls = x(self.at(44.0 + i as f64));
            self.does(43.0, "pnr_plank", vec![n(i as i64), x(0.0), x(0.0), falls, n(m), n(0)]);
        }
        self.does(50.0, "pnr_end", vec![]);
        // and it dares
        self.does(52.0, "pn_dare", vec![n(0)]);
        self.all.sort_by(|a, b| a.t.total_cmp(&b.t));
        self.all
    }
}

fn mine(all: &[Event]) -> Vec<&Event> {
    all.iter().collect()
}

// ---------------------------------------------------------------- the notes

/// Every note and every chord there is before it plays the A: the A is in none, so it is in none in any key.
#[test]
fn nobody_plays_the_a_before_it_does() {
    let hammers = [key::E, key::DS, key::D, key::C, key::B].map(left);
    let wrong = [key::C, key::D, key::E, key::F, key::G, key::B].map(sour);
    let mut notes = [hammers.as_slice(), wrong.as_flattened(), &PICKUP, &RAG_END].concat();
    notes.extend(RAG_LEFT.iter().flat_map(|l| l.2));
    notes.extend(ends::before_the_a());
    for m in notes {
        assert_ne!(m.rem_euclid(12), A, "{m}");
        assert!((36..=76).contains(&m), "{m}");
    }
    for key_pc in 0..12 {
        for chord in [FIFTH, THIRD, SEVENTH] {
            let name = named(chord, key_pc);
            assert!(
                !parse_chord(&name).unwrap().pcs().contains(&key_pc),
                "{name} in {key_pc}"
            );
        }
        assert!(parse_chord(&named(HOME_CHORD, key_pc)).unwrap().pcs().contains(&key_pc));
    }
}

/// The A of its tune is the home note of the fight's key, and the highest note there is, an E, is never over 81.
#[test]
fn it_is_in_the_fights_key() {
    for key_pc in 0..12 {
        let by = shift(key_pc);
        assert_eq!((A + by).rem_euclid(12), key_pc);
        assert!((-6..=5).contains(&by), "{by}");
        assert!(76 + by <= 81);
    }
}

// ---------------------------------------------------------------- the silences and the chords

const BEAT: f64 = 0.5;
const T: f64 = 4.0;

/// How loud the band is `q` beats after [`T`].
fn band(all: &[Event], q: f64) -> f64 {
    silences(&mine(all), BEAT, UNDER)
        .iter()
        .filter(|d| d.a <= T + q * BEAT && T + q * BEAT < d.z)
        .fold(1.0, |g, d| g.min(d.band))
}

#[test]
fn the_band_is_silent_where_it_does_not_dare() {
    let all = By::new(0, T, BEAT).everything();
    let at = |q: f64| band(&all, q);
    // the tune, the hole, the wrong key
    assert_eq!(
        [at(0.1), at(3.9), at(4.1), at(5.9), at(6.1)],
        [UNDER[0], UNDER[0], 0.0, 0.0, 1.0]
    );
    // both sticks have come together
    assert_eq!([at(13.2), at(14.1), at(14.9), at(15.1)], [UNDER[0], 0.0, 0.0, 1.0]);
    // somebody is in there, and it does not know what that was
    assert_eq!([at(18.1), at(22.1), at(25.4), at(25.6)], [UNDER[0], 0.0, 0.0, 1.0]);
    // the bomb: from its last note to the A
    assert_eq!([at(32.1), at(36.1), at(41.9), at(42.1)], [UNDER[0], 0.0, 0.0, UNDER[0]]);
    assert_eq!([at(49.0), at(50.1), at(52.1)], [AWAY, 1.0, UNDER[0]]);
}

/// In the long holes the band is back, far away; and one that is broken off is over.
#[test]
fn a_long_hole_and_one_that_is_broken_off() {
    for (how, far) in [(holes::POKES, holes::DIES + 0.25), (holes::MINE, holes::CLICK + 1.0)] {
        let mut by = By::new(0, T, BEAT);
        by.round(0.0, how, 6.0);
        let heard = [4.1, 4.0 + far - 0.1, 4.0 + far + 0.1, 8.9, 9.1, 10.1].map(|q| band(&by.all, q));
        assert_eq!(heard, [0.0, 0.0, FAR, FAR, 0.0, 1.0], "hole {how}");
        by.does(5.0, "pn_drop", vec![]);
        by.all.sort_by(|a, b| a.t.total_cmp(&b.t));
        assert_eq!([4.9, 5.1, 7.0].map(|q| band(&by.all, q)), [0.0, 1.0, 1.0], "hole {how}");
    }
}

#[test]
fn its_chords_are_in_the_bars_it_plays_in() {
    let grid = Grid::new(120.0);
    let all = By::new(0, 2.0 * grid.bar, grid.beat).everything();
    let bars = wanted(&all, 0, &grid);
    let want = [
        (2, FIFTH),
        (3, THIRD),
        (4, SEVENTH),
        (5, SEVENTH),
        (6, THIRD),
        (8, THIRD),
        (10, FIFTH),
        (11, FIFTH),
        (12, HOME_CHORD),
        (15, HOME_CHORD),
    ];
    for (bar, chord) in want {
        assert_eq!(bars.get(&bar), Some(&chord), "bar {bar}");
    }
    // the other side has done nothing, and a fight without it has no chords of its
    assert!(wanted(&all, 1, &grid).is_empty());
}

// ---------------------------------------------------------------- in a fight

/// The example episode's fight with the PIANO on side `k`, in its form `form`; it does everything it can from the bar FIGHT!
/// is in, or nothing but be there.
fn fight(k: usize, form: i64, arrangement: &str, busy: bool) -> (Recording, FightFile) {
    let read = |rel: &str| std::fs::read_to_string(bf_testdata::repo_root().join(rel)).unwrap();
    let mut rec = Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec")).unwrap();
    let of_it = FightFile::parse(&read("studio/fights/flute_vs_trombone.toml")).unwrap();
    let names = if k == 0 {
        ["PIANO", "TROMBONE"]
    } else {
        ["FLUTE", "PIANO"]
    };
    let mut ff = crate::starter(names[0], names[1]).unwrap();
    ff.tempo_bpm = of_it.tempo_bpm;
    ff.music.arrangement = arrangement.into();
    rec.names = ff.fighters.clone();
    rec.events.retain(|e| e.who() != Some(k));
    let grid = Grid::new(ff.tempo_bpm);
    let by = By::new(k, 4.0 * grid.bar, grid.beat);
    if busy {
        rec.events.extend(by.everything());
    } else if form == 2 {
        rec.events
            .extend(By::new(k, 4.0 * grid.bar, grid.beat).everything().into_iter().take(2));
    }
    rec.events.sort_by(|a, b| a.t.total_cmp(&b.t));
    rec.rules.insert("rework".into(), n(REWORK));
    let forms = if k == 0 { [form, 1] } else { [1, form] };
    rec.rules.insert("forms".into(), Value::List(forms.map(n).to_vec()));
    (rec, ff)
}

fn samples_at(t: f64) -> usize {
    (t.max(0.0) * bf_sound::SRF) as usize
}

fn top(mix: &Mix, bus: &str, a: f64, z: f64) -> f64 {
    let x = mix.bus(bus).unwrap_or(&[]);
    let to = samples_at(z).min(x.len());
    x[samples_at(a).min(to)..to]
        .iter()
        .flatten()
        .fold(0.0, |m, v| m.max(v.abs()))
}

/// The same, as the master turns the bus down.
fn heard(mix: &Mix, bus: &str, a: f64, z: f64) -> f64 {
    let mut x = mix.bus(bus).unwrap_or(&[]).to_vec();
    Ride::over(mix.rides().get(bus).map_or(&[], Vec::as_slice), &mut x);
    let to = samples_at(z).min(x.len());
    x[samples_at(a).min(to)..to]
        .iter()
        .flatten()
        .fold(0.0, |m, v| m.max(v.abs()))
}

/// A band of one steady tone.
fn with_a_band(show: &Show) -> Mix {
    let mut mix = Mix::new(show.grid.dur + 4.0);
    mix.place("band", &Sig::Mono(vec![0.25; samples_at(show.grid.dur)]), 0.0, 1.0, 0.0);
    mix
}

/// In both arrangements: its notes when it plays them, and nothing of its own and no band in a hole.
#[test]
fn it_plays_and_it_does_not() {
    for arrangement in ["classic", "composed"] {
        let (rec, ff) = fight(0, 2, arrangement, true);
        let show = Show::new(&rec, &ff).unwrap();
        let b = SoundBuild::new(&show, &rec, &ff).unwrap();
        let part = PianoSound::new(0);
        let mut mix = with_a_band(&show);
        let loud = top(&mix, "band", 1.0, 1.1);
        part.play(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
        part.give_way(&b.ctx, &mut mix).unwrap();
        let own = part.bus(&b.ctx);
        let at = |q: f64| 4.0 * show.grid.bar + q * show.grid.beat;
        for q in [0.0, 2.0, 3.5, 6.0, 8.0, 18.0, 25.5, 32.0, 42.0, 45.0, 52.0] {
            assert!(top(&mix, &own, at(q), at(q) + 0.15) > 0.05, "{arrangement}: beat {q}");
        }
        for q in [4.5, 40.5] {
            assert!(top(&mix, &own, at(q), at(q) + 0.2) < 0.01, "{arrangement}: beat {q}");
            let band = heard(&mix, "band", at(q), at(q) + 0.05) / loud;
            assert!(band < 1e-6, "{arrangement}: beat {q}: {band}");
        }
        assert!(
            top(&mix, "fx", at(42.0), at(42.0) + 0.2) > 0.3,
            "{arrangement}: the A is a bomb"
        );
        for bus in [own.as_str(), "fx"] {
            assert!(top(&mix, bus, 0.0, 1e3) < 2.0, "{arrangement}: {bus}");
            assert!(mix.bus(bus).unwrap().iter().flatten().all(|v| v.is_finite()));
        }
        assert!(part.own_solo(&b.ctx));
    }
}

/// The first form does not know what any of this is: with all of it in the fight it plays what it plays without.
#[test]
fn the_first_form_has_none_of_it() {
    for arrangement in ["classic", "composed"] {
        let (mut with, ff) = fight(0, 1, arrangement, true);
        with.events.retain(|e| e.kind != "pn_pose" && e.kind != "hit");
        let mut without = with.clone();
        without.events.retain(|e| !e.kind.starts_with("pn"));
        assert!(with.events.len() > without.events.len() + 40);
        let [a, b] = [&with, &without].map(|rec| {
            let show = Show::new(rec, &ff).unwrap();
            let b = SoundBuild::new(&show, rec, &ff).unwrap();
            let part = PianoSound::new(0);
            assert!(!part.own_solo(&b.ctx));
            let mut mix = with_a_band(&show);
            part.title_blast(&b.ctx, b.bed.as_ref(), &mut mix, 0.0).unwrap();
            part.count_in(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
            part.play(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
            part.give_way(&b.ctx, &mut mix).unwrap();
            part.stinger(&b.ctx, b.bed.as_ref(), &mut mix, 50.0).unwrap();
            part.last_bar(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
            assert!(mix.rides().is_empty());
            let names = mix.bus_names().iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
            let own = names.iter().map(|s| mix.bus(s).unwrap().to_vec()).collect::<Vec<_>>();
            (names, own)
        });
        assert!(a == b, "{arrangement}");
    }
}

/// Composed: the composer writes it nothing in the fight, its chords are the song's, and the first form has the theme's.
#[test]
fn the_composer_leaves_the_tune_to_it() {
    let (rec, ff) = fight(0, 2, "composed", true);
    let show = Show::new(&rec, &ff).unwrap();
    let b = SoundBuild::new(&show, &rec, &ff).unwrap();
    let key_pc = b.ctx.harmony.key_pc;
    let own = chords(&rec, &b.ctx.harmony, &show.grid, 0);
    assert!(own.len() > 8, "{own:?}");
    for (bar, name) in &own {
        assert_eq!(&b.ctx.harmony.chords[*bar], name, "bar {bar}");
    }
    for t in (0..200).map(|i| 4.0 * show.grid.bar + 0.1 * f64::from(i)) {
        assert_eq!(b.ctx.line_at("PIANO", t), Ok(None), "at {t}");
    }
    assert!((0..100).any(|i| matches!(
        b.ctx.line_at("TROMBONE", 4.0 * show.grid.bar + 0.2 * f64::from(i)),
        Ok(Some(_))
    )));
    // before it has played the A, whoever plays in its bars has no home note to play
    let a = 4.0 * show.grid.bar + 42.0 * show.grid.beat;
    for (bar, name) in own.iter().filter(|(bar, _)| (*bar + 1) as f64 * show.grid.bar < a) {
        assert!(!parse_chord(name).unwrap().pcs().contains(&key_pc), "bar {bar}: {name}");
    }
    let (rec, ff) = fight(0, 1, "composed", false);
    let show = Show::new(&rec, &ff).unwrap();
    let b = SoundBuild::new(&show, &rec, &ff).unwrap();
    assert!(chords(&rec, &b.ctx.harmony, &show.grid, 0).is_empty() && bars(&rec, &show.grid, 0).is_empty());
    assert!((0..100).any(|i| matches!(
        b.ctx.line_at("PIANO", 4.0 * show.grid.bar + 0.2 * f64::from(i)),
        Ok(Some(_))
    )));
}

/// The enemy's silence on the A: it is played all the same, and not twice where it was heard.
#[test]
fn nobody_takes_the_a_from_it() {
    let (rec, ff) = fight(0, 2, "composed", true);
    let show = Show::new(&rec, &ff).unwrap();
    let b = SoundBuild::new(&show, &rec, &ff).unwrap();
    let part = PianoSound::new(0);
    let own = part.bus(&b.ctx);
    let a = 4.0 * show.grid.bar + 42.0 * show.grid.beat;
    let mut mix = with_a_band(&show);
    part.play(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
    let there = |mix: &Mix| [own.as_str(), "fx"].map(|bus| top(mix, bus, a, a + 0.3));
    let played = there(&mix);
    part.last_bar(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
    assert_eq!(there(&mix), played);
    for cut in [vec![own.as_str(), "fx"], vec![own.as_str()]] {
        for bus in cut {
            mix.bus_mut(bus).fill([0.0; 2]);
        }
        part.last_bar(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
        for (x, was) in there(&mix).into_iter().zip(played) {
            assert!((x / was - 1.0).abs() < 0.2, "{x} and it was {was}");
        }
    }
}

/// All four endings: two beats of nothing at all, and then the last note.
#[test]
fn the_last_note_comes_out_of_silence() {
    let mut kinds = Vec::new();
    for (k, busy, arrangement) in [
        (0, false, "composed"),
        (0, true, "composed"),
        (1, false, "composed"),
        (1, true, "composed"),
        (1, true, "classic"),
    ] {
        let (rec, ff) = fight(k, 2, arrangement, busy);
        let show = Show::new(&rec, &ff).unwrap();
        let b = SoundBuild::new(&show, &rec, &ff).unwrap();
        let part = PianoSound::new(k);
        let mut mix = with_a_band(&show);
        let own = part.bus(&b.ctx);
        let loud = top(&mix, "band", 1.0, 1.1);
        // (a string that still rings, and a sound of somebody's)
        for bus in [own.as_str(), "fx"] {
            mix.place(bus, &Sig::Mono(vec![0.2; samples_at(show.grid.dur)]), 0.0, 1.0, 0.0);
        }
        part.last_bar(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
        let e = ending::Ending::of(&show, &rec.events, k);
        kinds.push(e.kind);
        let way = e.way();
        for bus in ["band", "fx", own.as_str()] {
            // (the B before it rings to its end)
            let left = heard(&mix, bus, e.at(-0.9), e.at(-0.1));
            assert!(left < 0.03, "{:?}: {bus} {left}", e.kind);
        }
        assert!(way.iter().all(|w| w.0 < 0.0) && way.len() > 3, "{:?}: {way:?}", e.kind);
        assert!(top(&mix, &own, e.a, e.a + 0.2) > 0.2, "{:?}", e.kind);
        assert!(heard(&mix, "band", e.at(0.5), e.at(1.0)) > 0.9 * loud, "{:?}", e.kind);
        assert!(mix.bus("fx").unwrap().iter().flatten().all(|v| v.is_finite()));
    }
    for kind in [
        ending::Kind::Cat,
        ending::Kind::Falls,
        ending::Kind::Dares,
        ending::Kind::Hits,
    ] {
        assert!(kinds.contains(&kind), "{kinds:?}");
    }
}
