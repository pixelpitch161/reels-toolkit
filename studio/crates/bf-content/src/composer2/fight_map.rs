//! Step 1 of Composer 2: the fight map. What the composer reads of a recorded fight before it writes a note: every
//! landed hit of each fighter on the song's sixteenths, graded (plain, strong, heavy), the light moments (a swing, a
//! jump, the tuba's oom and pah), the special moves and how long each one's own sound lasts, and where the fight
//! ends. Built once per render, from the recording alone.
//!
//! Which events are whose is a fighter kind's business ([`Reads`], from its idiom sheet). A fighter without a sheet
//! is read with [`Reads::ANY`]: its hits all count as its ordinary attack, and it has no light moments.

use bf_core::event::{Event, Value};
use bf_core::recording::Recording;
use bf_core::show::Show;

/// How hard a hit is against its fighter's usual.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    /// One of the fighter's usual hits.
    Plain,
    /// Clearly above its usual: it pushes the note that starts on it and re-strikes a held one.
    Strong,
    /// Rare and hard: it gets its own sound, and the drummer's kick.
    Heavy,
}

/// A landed hit.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    /// When it landed, in seconds.
    pub t: f64,
    /// The sixteenth of the song nearest to it (0 is the start of the episode).
    pub s16: i64,
    /// Its damage.
    pub damage: f64,
    /// It came from a special move, not the fighter's ordinary attack.
    pub special: bool,
    pub grade: Grade,
    /// The hit that ends the fight.
    pub ko: bool,
}

/// A light moment: a visible move that is not a landed hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub t: f64,
    pub s16: i64,
}

/// A special move as it starts.
#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    pub t: f64,
    pub s16: i64,
    /// The ability's name, as the recording has it.
    pub name: String,
    /// How long the move's own sound lasts, in seconds.
    pub secs: f64,
}

/// Which events of a recording are a fighter kind's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reads {
    /// The hit kinds of its ordinary attack (a hit of any other kind came from a special move). Empty: every hit
    /// is ordinary.
    pub plain_hits: &'static [&'static str],
    /// The event kinds of its light moments (the fighter's side is the event's first field).
    pub lights: &'static [&'static str],
    /// How long each special move's own sound lasts, by the ability's name, in seconds.
    pub moves: &'static [(&'static str, f64)],
    /// Its own events that carry a special move's sound after the ability has begun (a held chord, a charge let
    /// go), by the event's kind, and how long each lasts, in seconds: the written part makes room for them too.
    pub sounds: &'static [(&'static str, f64)],
    /// As `sounds`, for a sound whose length is the music's: how long each lasts, in beats.
    pub beats: &'static [(&'static str, f64)],
}

impl Reads {
    /// A fighter without an idiom sheet.
    pub const ANY: Reads = Reads {
        plain_hits: &[],
        lights: &[],
        moves: &[],
        sounds: &[],
        beats: &[],
    };
}

/// How long a special move's sound is taken to last when the sheet does not name it, in seconds.
pub const MOVE_SECS: f64 = 0.6;
/// A strong hit is over this many times the fighter's median damage.
pub const STRONG: f64 = 1.2;
/// A hit can be heavy from this many times the median damage.
pub const HEAVY: f64 = 1.25;
/// The least and the most heavy hits a fighter has in a fight (fewer only when it lands fewer hits).
pub const HEAVY_RANGE: (usize, usize) = (3, 10);
/// A fighter that lands fewer hits a bar than this has each of its usual hits count as strong.
pub const SPARSE: f64 = 2.0;

/// The fight as the composer reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct FightMap {
    /// FIGHT!, in seconds.
    pub t_fight: f64,
    /// The K.O., in seconds: where the written parts stop.
    pub t_end: f64,
    /// The length of a sixteenth, in seconds.
    pub s16: f64,
    /// The first sixteenth of the fight.
    pub fight16: i64,
    /// The sixteenth the K.O. falls in (the last one a written note may start on is the one before the K.O. hit).
    pub end16: i64,
    /// Each fighter's landed hits, in time order.
    pub hits: [Vec<Hit>; 2],
    /// Each fighter's light moments, in time order, without those a landed hit of its own shares a sixteenth with.
    pub lights: [Vec<Moment>; 2],
    /// Each fighter's special moves, in time order.
    pub moves: [Vec<Move>; 2],
}

fn side(e: &Event, i: usize) -> Option<usize> {
    match e.fields.get(i)? {
        Value::Int(n) => usize::try_from(*n).ok().filter(|k| *k < 2),
        Value::Float(x) if *x == 0.0 || *x == 1.0 => Some(*x as usize),
        _ => None,
    }
}

fn number(e: &Event, i: usize) -> Option<f64> {
    match e.fields.get(i)? {
        Value::Int(n) => Some(*n as f64),
        Value::Float(x) if x.is_finite() => Some(*x),
        _ => None,
    }
}

fn text(e: &Event, i: usize) -> Option<&str> {
    match e.fields.get(i)? {
        Value::Str(s) => Some(s),
        _ => None,
    }
}

fn median(mut xs: Vec<f64>) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    xs.sort_by(f64::total_cmp);
    xs[xs.len() / 2]
}

/// Grades one fighter's hits in place: the K.O. hit and the heavy ones (hardest first, one a bar), then the strong.
fn grade(hits: &mut [Hit], fight_bars: f64) {
    let usual = median(hits.iter().map(|h| h.damage).collect());
    let sparse = (hits.len() as f64) < SPARSE * fight_bars.max(1.0);
    for h in hits.iter_mut() {
        h.grade = if h.damage > STRONG * usual || (sparse && h.damage >= usual) {
            Grade::Strong
        } else {
            Grade::Plain
        };
    }
    // hardest first, the earlier of two equals first
    let ranked = |keep: &dyn Fn(&Hit) -> bool| -> Vec<usize> {
        let mut ix: Vec<usize> = (0..hits.len()).filter(|&i| keep(&hits[i])).collect();
        ix.sort_by(|&a, &b| hits[b].damage.total_cmp(&hits[a].damage).then(a.cmp(&b)));
        ix
    };
    let mut wanted = ranked(&|h| h.damage >= HEAVY * usual && h.damage > usual);
    if wanted.len() < HEAVY_RANGE.0 {
        // a fighter whose hits are all alike: its special moves' hits
        wanted = ranked(&|h| h.special);
    }
    if wanted.len() < HEAVY_RANGE.0 {
        wanted = ranked(&|_| true);
        wanted.truncate(HEAVY_RANGE.0);
    }
    let mut bars: Vec<i64> = Vec::new();
    let mut count = 0;
    if let Some(i) = hits.iter().position(|h| h.ko) {
        hits[i].grade = Grade::Heavy;
        bars.push(hits[i].s16.div_euclid(16));
        count += 1;
    }
    for i in wanted {
        if count >= HEAVY_RANGE.1 {
            break;
        }
        let bar = hits[i].s16.div_euclid(16);
        if bars.contains(&bar) {
            continue;
        }
        bars.push(bar);
        hits[i].grade = Grade::Heavy;
        count += 1;
    }
}

impl FightMap {
    /// The map of the fight `rec` as `show` cuts it, each fighter's events read as `reads` says (left corner first).
    pub fn read(rec: &Recording, show: &Show, reads: [&Reads; 2]) -> FightMap {
        let grid = &show.grid;
        FightMap::of_events(&rec.events, grid.s16, grid.t_fight, show.t_ko, show.win, reads)
    }

    /// The map of a list of events: sixteenths `s16` seconds long, the fight from `t_fight` to the K.O. at `t_ko`,
    /// which fighter `win` won.
    pub fn of_events(events: &[Event], s16: f64, t_fight: f64, t_ko: f64, win: usize, reads: [&Reads; 2]) -> FightMap {
        let slot = |t: f64| (t / s16).round() as i64;
        let mut hits: [Vec<Hit>; 2] = [Vec::new(), Vec::new()];
        let mut lights: [Vec<Moment>; 2] = [Vec::new(), Vec::new()];
        let mut moves: [Vec<Move>; 2] = [Vec::new(), Vec::new()];
        for e in events {
            if !e.t.is_finite() || e.t < t_fight - 1e-9 || e.t > t_ko + 0.01 {
                continue;
            }
            let Some(k) = side(e, 0) else { continue };
            match e.kind.as_str() {
                "hit" => {
                    let Some(damage) = number(e, 2).filter(|d| *d > 0.0) else {
                        continue;
                    };
                    let plain = reads[k].plain_hits;
                    let special = !plain.is_empty() && !text(e, 5).is_some_and(|kind| plain.contains(&kind));
                    hits[k].push(Hit {
                        t: e.t,
                        s16: slot(e.t),
                        damage,
                        special,
                        grade: Grade::Plain,
                        ko: false,
                    });
                }
                "ability" => {
                    let Some(name) = text(e, 1) else { continue };
                    let secs = reads[k]
                        .moves
                        .iter()
                        .find(|(n, _)| *n == name)
                        .map_or(MOVE_SECS, |(_, s)| *s);
                    moves[k].push(Move {
                        t: e.t,
                        s16: slot(e.t),
                        name: name.to_string(),
                        secs,
                    });
                }
                kind if reads[k].lights.contains(&kind) => lights[k].push(Moment { t: e.t, s16: slot(e.t) }),
                kind => {
                    let secs = reads[k].sounds.iter().find(|(n, _)| *n == kind).map(|(_, secs)| *secs);
                    let beats = reads[k].beats.iter().find(|(n, _)| *n == kind);
                    if let Some(secs) = secs.or(beats.map(|(_, b)| b * 4.0 * s16)) {
                        moves[k].push(Move {
                            t: e.t,
                            s16: slot(e.t),
                            name: kind.to_string(),
                            secs,
                        });
                    }
                }
            }
        }
        // the K.O. hit: the winner's last hit, when it lands with the K.O.
        if let Some(last) = hits[win].last_mut().filter(|h| (h.t - t_ko).abs() < 0.05) {
            last.ko = true;
        }
        let fight_bars = (t_ko - t_fight) / (16.0 * s16);
        for k in 0..2 {
            grade(&mut hits[k], fight_bars);
            let own: Vec<i64> = hits[k].iter().map(|h| h.s16).collect();
            lights[k].retain(|m| own.binary_search(&m.s16).is_err());
            lights[k].dedup_by_key(|m| m.s16);
        }
        FightMap {
            t_fight,
            t_end: t_ko,
            s16,
            fight16: slot(t_fight),
            end16: (t_ko / s16).floor() as i64,
            hits,
            lights,
            moves,
        }
    }

    /// Who lands the first hit, if anyone lands one (the left corner on a tie).
    pub fn first(&self) -> Option<usize> {
        match (self.hits[0].first(), self.hits[1].first()) {
            (Some(a), Some(b)) => Some(usize::from(b.t < a.t)),
            (Some(_), None) => Some(0),
            (None, Some(_)) => Some(1),
            (None, None) => None,
        }
    }

    /// Fighter `k`'s hits on the sixteenths from `a16` up to, not including, `b16`.
    pub fn hits_in(&self, k: usize, a16: i64, b16: i64) -> &[Hit] {
        let h = &self.hits[k];
        let (a, b) = (h.partition_point(|x| x.s16 < a16), h.partition_point(|x| x.s16 < b16));
        &h[a..b.max(a)]
    }

    /// Fighter `k`'s light moments on the sixteenths from `a16` up to, not including, `b16`.
    pub fn lights_in(&self, k: usize, a16: i64, b16: i64) -> &[Moment] {
        let m = &self.lights[k];
        let (a, b) = (m.partition_point(|x| x.s16 < a16), m.partition_point(|x| x.s16 < b16));
        &m[a..b.max(a)]
    }

    /// The fighter's median damage (0 without hits): its usual hit.
    pub fn usual(&self, k: usize) -> f64 {
        median(self.hits[k].iter().map(|h| h.damage).collect())
    }

    /// Whether one of fighter `k`'s own special-move sounds plays at time `t`.
    pub fn in_move(&self, k: usize, t: f64) -> bool {
        self.moves[k].iter().any(|m| m.t - 1e-9 <= t && t < m.t + m.secs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S16: f64 = 0.125;

    fn hit(t: f64, k: i64, damage: f64, kind: &str) -> Event {
        Event {
            t,
            kind: "hit".into(),
            fields: vec![
                Value::Int(k),
                Value::Int(1 - k),
                Value::Float(damage),
                Value::Float(0.0),
                Value::Float(0.0),
                Value::Str(kind.into()),
                Value::Int(0),
            ],
        }
    }

    fn ev(t: f64, kind: &str, fields: Vec<Value>) -> Event {
        Event {
            t,
            kind: kind.into(),
            fields,
        }
    }

    const BRASS: Reads = Reads {
        plain_hits: &["piston"],
        lights: &["punch"],
        moves: &[("FANFARE", 1.0)],
        sounds: &[("charge", 0.5)],
        beats: &[("hold", 2.0)],
    };

    fn map(events: &[Event], t_ko: f64, win: usize) -> FightMap {
        FightMap::of_events(events, S16, 4.0, t_ko, win, [&BRASS, &Reads::ANY])
    }

    fn heavy(m: &FightMap, k: usize) -> Vec<f64> {
        m.hits[k]
            .iter()
            .filter(|h| h.grade == Grade::Heavy)
            .map(|h| h.t)
            .collect()
    }

    #[test]
    fn a_hit_sits_on_its_nearest_sixteenth_and_events_outside_the_fight_are_left_out() {
        let m = map(
            &[
                hit(3.0, 0, 1.0, "piston"),
                hit(4.05, 0, 1.0, "piston"),
                hit(4.07, 0, 1.0, "piston"),
                hit(9.0, 0, 1.0, "piston"),
            ],
            8.0,
            0,
        );
        assert_eq!(m.hits[0].iter().map(|h| h.s16).collect::<Vec<_>>(), [32, 33]);
        assert_eq!((m.fight16, m.end16), (32, 64));
        assert_eq!(m.first(), Some(0));
        assert_eq!(m.hits_in(0, 32, 33).len(), 1);
        assert!(m.hits_in(0, 40, 30).is_empty());
    }

    #[test]
    fn heavy_hits_are_rare_one_a_bar_and_the_ko_hit_is_one() {
        // 30 usual hits over 15 bars, six hard ones (two of them in one bar), the K.O. hit a usual one
        let mut events: Vec<Event> = (0..30).map(|i| hit(4.0 + i as f64, 0, 1.0, "piston")).collect();
        for (t, d) in [
            (6.1, 3.0),
            (6.6, 2.5),
            (11.1, 2.0),
            (15.1, 2.2),
            (21.1, 1.9),
            (27.1, 4.0),
        ] {
            events.push(hit(t, 0, d, "piston"));
        }
        events.push(hit(34.0, 0, 1.0, "piston"));
        events.sort_by(|a, b| a.t.total_cmp(&b.t));
        let m = map(&events, 34.0, 0);
        let h = heavy(&m, 0);
        // 6.6 shares its bar (bar 3: 6.0 to 8.0) with the harder 6.1
        assert_eq!(h, [6.1, 11.1, 15.1, 21.1, 27.1, 34.0]);
        assert!(m.hits[0].last().unwrap().ko);
        let strong = m.hits[0].iter().filter(|x| x.grade == Grade::Strong).count();
        assert_eq!(strong, 1, "the hard hit that lost its bar is strong");
        // never two in a bar, between 3 and 10
        let mut bars: Vec<i64> = m.hits[0]
            .iter()
            .filter(|x| x.grade == Grade::Heavy)
            .map(|x| x.s16.div_euclid(16))
            .collect();
        let n = bars.len();
        bars.dedup();
        assert_eq!(bars.len(), n);
        assert!((HEAVY_RANGE.0..=HEAVY_RANGE.1).contains(&n));
    }

    #[test]
    fn more_than_ten_hard_hits_keep_the_ten_hardest() {
        let mut events: Vec<Event> = (0..80).map(|i| hit(4.0 + 0.5 * i as f64, 0, 1.0, "piston")).collect();
        for i in 0..14 {
            events.push(hit(4.2 + 2.0 * i as f64, 0, 2.0 + 0.1 * i as f64, "piston"));
        }
        events.sort_by(|a, b| a.t.total_cmp(&b.t));
        let m = map(&events, 60.0, 1);
        let h = heavy(&m, 0);
        assert_eq!(h.len(), 10);
        // the four softest of the fourteen are left as strong hits
        assert!(h.iter().all(|t| *t > 4.2 + 2.0 * 3.5));
    }

    #[test]
    fn a_fighter_whose_hits_are_all_alike_gets_its_special_moves_hits() {
        let mut events: Vec<Event> = (0..40).map(|i| hit(4.0 + 0.5 * i as f64, 0, 0.66, "piston")).collect();
        for t in [7.3, 12.3, 17.3, 20.3] {
            events.push(hit(t, 0, 0.66, "shockwave"));
        }
        events.sort_by(|a, b| a.t.total_cmp(&b.t));
        let m = map(&events, 30.0, 1);
        assert_eq!(heavy(&m, 0), [7.3, 12.3, 17.3, 20.3]);
        assert!(m.hits[0].iter().filter(|h| h.special).count() == 4);
    }

    #[test]
    fn a_fighter_with_few_hits_or_none() {
        let m = map(&[hit(5.0, 1, 2.0, "cut"), hit(9.0, 1, 1.0, "cut")], 20.0, 0);
        assert!(m.hits[0].is_empty() && heavy(&m, 0).is_empty());
        assert_eq!(m.first(), Some(1));
        // two hits: both heavy (fewer than three to choose from), neither the K.O. hit (the winner is the other)
        assert_eq!(heavy(&m, 1), [5.0, 9.0]);
        assert!(m.hits[1].iter().all(|h| !h.ko && !h.special));
        let none = map(&[], 20.0, 0);
        assert_eq!(none.first(), None);
        assert_eq!(none.usual(0), 0.0);
    }

    #[test]
    fn light_moments_and_moves() {
        let m = map(
            &[
                ev(4.5, "punch", vec![Value::Int(0), Value::Int(0)]),
                hit(4.52, 0, 1.0, "piston"),
                ev(5.0, "punch", vec![Value::Int(0), Value::Int(1)]),
                ev(5.0, "punch", vec![Value::Int(1), Value::Int(1)]),
                ev(
                    6.0,
                    "ability",
                    vec![
                        Value::Int(0),
                        Value::Str("FANFARE".into()),
                        Value::Str("shockwave".into()),
                        Value::Int(1),
                    ],
                ),
                ev(
                    7.0,
                    "ability",
                    vec![
                        Value::Int(1),
                        Value::Str("SQUEAK".into()),
                        Value::Str("stun".into()),
                        Value::Int(1),
                    ],
                ),
                // a sound of a move that comes after its ability: the fighter's own only
                ev(9.0, "charge", vec![Value::Int(0)]),
                ev(9.5, "charge", vec![Value::Int(1)]),
                // and one as long as the music makes it: two beats
                ev(12.0, "hold", vec![Value::Int(0)]),
            ],
            20.0,
            0,
        );
        // the punch that shares its sixteenth with the landed hit is the hit; the other fighter has no light kinds
        assert_eq!(m.lights[0].iter().map(|l| l.s16).collect::<Vec<_>>(), [40]);
        assert!(m.lights[1].is_empty());
        assert_eq!(m.lights_in(0, 40, 41).len(), 1);
        assert_eq!((m.moves[0][0].name.as_str(), m.moves[0][0].secs), ("FANFARE", 1.0));
        assert_eq!(m.moves[1][0].secs, MOVE_SECS);
        assert_eq!((m.moves[0][1].name.as_str(), m.moves[0][1].secs), ("charge", 0.5));
        assert!(m.in_move(0, 9.2) && !m.in_move(1, 9.6));
        assert_eq!((m.moves[0][2].name.as_str(), m.moves[0][2].secs), ("hold", 8.0 * S16));
        assert_eq!((m.moves[0].len(), m.moves[1].len()), (3, 1));
        assert!(m.in_move(0, 6.5) && !m.in_move(0, 7.01) && !m.in_move(1, 6.5));
    }
}
