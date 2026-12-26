//! Glockenspiel, one tiny tap: ting. A pause. Then something far, far too big arrives.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "GLOCKENSPIEL",
    size: Size::Light,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Cuckoo",
            "Taps once, very gently. Behind an enemy, at the end of its row, a little door opens, and a giant cuckoo shoots out and pecks the first enemy there. Every time it is an hour later: one peck more, up to four.",
        ),
        Move::new(
            "ROOM SERVICE",
            "A golden hotel bell lands beside an enemy up to 4 squares away. Every enemy who stands or steps beside it has to ring, once a turn, and something falls on its head: a flowerpot, then a bathtub, then the whole hotel.",
        ),
        Move::new(
            "RING THE BELL",
            "The column an enemy stands in, up to 5 squares away, stands up like the strongman's tower at a fair, a golden bell on top. One tiny tap: the enemy shoots up, past everybody hanging on there, ding, and falls all the way down.",
        ),
        Move::new(
            "SNOW GLOBE",
            "Taps on the glass, and the picture zooms out: the whole stage stands in a snow globe. It is shaken, and all enemies tumble about and land hard, deep in the snow. On their next turn they get only one square far.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Foe(first_in_their_rows, cuckoo),
    Act::Own(beside_somebody, room_service),
    Act::Foe(on_a_long_column, ring_the_bell),
    Act::All(always, snow_globe),
])
.lead(|slot, steps| match (slot, steps) {
    // (the tower gets up while it still walks, and it has to be there for the mighty swing)
    (Slot::Lv3, 1..) => 2.0,
    (Slot::Low, 0) => 3.0,
    (Slot::Low, _) => 2.0,
    _ => 0.0,
});

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// What time it was last: nobody sees that, but it counts.
    Clock { hour: u8 },
    /// The bell of ROOM SERVICE.
    Bell {
        /// Where it stands.
        at: u8,
        /// How often somebody has rung it.
        rings: u8,
        /// In whose turn that was last (its number).
        rang: u16,
        /// On which beat of that turn something falls on the one who rang (0: it has).
        due: u8,
    },
    /// The snow that somebody is in up to its head after the SNOW GLOBE.
    Snow { on: u8 },
}

impl Lasts for Own {
    /// Who stands beside the bell when its turn starts rings on beat 1, and it falls on beat 2.
    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        let Own::Bell { at, rings, rang, due } = *self else {
            return;
        };
        if rang == fight.now.sn {
            if due == beat {
                // (never on somebody's big beat: half a beat after it)
                fight.later(if beat >= 4 { 0.5 } else { 0.0 }, |fight| falls(fight, it, who));
            }
        } else if beat == 1 && fight.against(it.by, who) && !fight.of(who).away && fight.far(at.into(), who) <= 1 {
            ting(fight, it, who, (at, rings), 2);
        }
    }

    /// Who steps beside it rings right there, and it falls a beat later. (No brain knows of that before.)
    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, how: How) {
        let Own::Bell { at, rings, rang, .. } = *self else {
            return;
        };
        let walks = how == How::Step && fight.now.walks == Some(who as u8);
        let news = rang != fight.now.sn && it.born != fight.now.sn;
        if walks && news && fight.against(it.by, who) && fight.dist(at.into(), to) <= 1 {
            let Some(now) = fight.now_is() else { return };
            let due = (now - fight.now.hit + 5.0).ceil().clamp(2.0, 4.0);
            ting(fight, it, who, (at, rings), due as u8);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(*self, Own::Snow { on } if usize::from(on) == who) {
            fight.end(it);
        }
    }

    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        if matches!(*self, Own::Snow { on } if usize::from(on) == who) {
            limits.steps = limits.steps.min(1);
        }
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Snow { on } => Some(on.into()),
            _ => None,
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Bell { at, .. } => Squares::just(at.into()),
            _ => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Bell { at, rings, rang, due } = *self else {
            return None;
        };
        let new = to(at.into()) as u8;
        (new != at).then_some(
            Own::Bell {
                at: new,
                rings,
                rang,
                due,
            }
            .into(),
        )
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match *self {
            // (the bigger half of its pecks is still to come, or they start again)
            Own::Clock { hour } => [0.06, 0.12, 0.18, 0.0][usize::from(hour.clamp(1, HOURS)) - 1],
            // (whoever it is, and wherever they are: the enemies' heads must not find out from this)
            Own::Bell { rings, .. } => [1.0, 1.0, 0.4, 0.0][usize::from(rings.min(3))],
            Own::Snow { .. } => 0.25,
        }
    }
}

/// What each of `n` enemies gets of a move that takes them all.
fn part(n: usize) -> f64 {
    [1.0, 0.65, 0.5, 0.4][n.clamp(1, 4) - 1]
}

/// Whether `own` is something of the kind that `which` picks.
fn is(own: &All, which: fn(&Own) -> bool) -> bool {
    matches!(own, All::Glockenspiel(own) if which(own))
}

// ---- Cuckoo

/// How late it can get.
const HOURS: u8 = 4;
/// What each peck but the last takes, and what the last one does.
const PECK: f64 = 0.2;
const LAST: f64 = 0.7;

/// The first enemies of `me` in every row, seen from its left and from its right end.
fn first_in_their_rows(fight: &Fight, me: usize) -> Heads {
    let is_first = |v: usize| [-1, 1].into_iter().any(|side| is_first_from(fight, me, v, side));
    fight.near(me, FAR).only(is_first)
}

/// Whether nobody of its own side is between `v` and the right (`side` 1) or the left end (-1) of its row.
fn is_first_from(fight: &Fight, me: usize, v: usize, side: i8) -> bool {
    let place = |w: usize| fight.field.sq(fight.at(w));
    let mine = place(v);
    let before = |w: usize| place(w).r == mine.r && (place(w).c - mine.c) * side > 0;
    !fight.foes(me).into_iter().any(before)
}

/// Tells of the `door` at the end of the row (whom it is behind; n: how many pecks, below 0 if it is the left end), and of every
/// `peck` (n: which one).
fn cuckoo(fight: &mut Fight, me: usize, foe: usize) {
    let mut clock = None;
    for (it, own) in fight.stays_of(me) {
        if let All::Glockenspiel(Own::Clock { hour }) = own {
            clock = Some((it, hour));
        }
    }
    let hour = clock.map_or(0, |(_, hour)| hour % HOURS) + 1;
    match clock {
        Some((it, _)) => fight.becomes(it, Own::Clock { hour }),
        None => {
            fight.comes_to_stay(me, Own::Clock { hour }, Span::Open, say("clock"));
        }
    }
    // behind it, as this one sees it; and at the other end if somebody is before it there
    let (place, mine) = (fight.field.sq(fight.at(foe)), fight.field.sq(fight.at(me)));
    let behind = if place.c > mine.c || (place.c == mine.c && 2 * place.c >= fight.field.stage.map.w() as i8) {
        1
    } else {
        -1
    };
    let side = if is_first_from(fight, me, foe, behind) {
        behind
    } else {
        -behind
    };
    let stage = &fight.field.stage;
    let row = (0..stage.n()).filter(|&q| stage.sq[q].r == place.r);
    let end = row.max_by_key(|&q| stage.sq[q].c * side).unwrap_or(fight.at(foe));
    fight.tell(
        me,
        say("door")
            .on(foe)
            .at(end)
            .n(f64::from(i8::try_from(hour).unwrap_or(1) * side)),
    );
    for i in 0..hour {
        let last = i + 1 == hour;
        fight.later(0.5 * f64::from(i), |fight| {
            if fight.alive(foe) {
                fight.tell(me, say("peck").on(foe).n(f64::from(i)));
                fight.hit(me, foe, if last { LAST } else { PECK });
            }
        });
    }
}

// ---- ROOM SERVICE

/// What the flowerpot, the bathtub and the hotel do.
const FALLS: [f64; 3] = [0.6, 0.7, 0.9];
/// When the bell lands and when it rings the first time.
const LANDS: f64 = -3.0;
const RINGS: f64 = -1.0;

/// An enemy up to 4 squares away, and the free square beside it that the bell does most on.
fn beside_somebody(fight: &Fight, me: usize) -> Vec<Aim> {
    let walked = |q: At| fight.now.path.has(q) || usize::from(fight.now.start) == q;
    let best = |v: usize| {
        let at = fight.field.sq(fight.at(v));
        let spots = fight.spots(fight.at(v), 1).into_iter();
        best_of(spots, |q| {
            let place = fight.field.sq(q);
            // (beside it rather than behind it, where nobody sees it)
            let seen = match place.r - at.r {
                0 => 0.3,
                1 => 0.2,
                _ => 0.0,
            };
            let more = fight.foes(me).only(|w| w != v && fight.far(q, w) <= 1).len();
            0.5 * more as f64 + seen - if walked(q) { 2.0 } else { 0.0 }
        })
    };
    let near = fight.near(me, 4).into_iter();
    near.filter_map(|v| Some(Aim::At(v, best(v)?))).collect()
}

/// The `bell` comes to stay. The first `ting` (of whom; n: how often it has rung before) and what `falls` (on whom, where, and which
/// of the three) are part of the move.
fn room_service(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, at) = aim else { return };
    fight.end_all(|by, own| by == me && is(own, |own| matches!(own, Own::Bell { .. })));
    let bell = Own::Bell {
        at: at as u8,
        rings: 1,
        rang: fight.now.sn,
        due: 0,
    };
    fight.later(LANDS, |fight| {
        fight.comes_to_stay(me, bell, Span::Rounds(2), say("bell").at(at).on(foe));
    });
    fight.later(RINGS, |fight| fight.tell(me, say("ting").on(foe).at(at).n(0.0)));
    fight.tell(me, say("falls").on(foe).at(fight.at(foe)).n(0.0));
    fight.hit(me, foe, FALLS[0]);
}

/// `who` has to ring the bell, and on beat `due` it falls.
fn ting(fight: &mut Fight, it: It, who: usize, (at, rings): (u8, u8), due: u8) {
    fight.does(it, say("ting").on(who).at(at.into()).n(f64::from(rings)));
    let rang = fight.now.sn;
    fight.becomes(
        it,
        Own::Bell {
            at,
            rings: rings + 1,
            rang,
            due,
        },
    );
}

/// The next thing falls on `who`. After the hotel the bell is gone.
fn falls(fight: &mut Fight, it: It, who: usize) {
    let bell = fight.stays_of(it.by).find(|s| s.0.id == it.id).map(|s| s.1);
    let Some(All::Glockenspiel(Own::Bell { at, rings, rang, .. })) = bell else {
        return;
    };
    let which = usize::from(rings).clamp(1, 3) - 1;
    fight.becomes(
        it,
        Own::Bell {
            at,
            rings,
            rang,
            due: 0,
        },
    );
    if fight.alive(who) {
        fight.does(it, say("falls").on(who).at(fight.at(who)).n(which as f64));
        fight.bites(it, who, FALLS[which]);
    }
    if rings >= 3 {
        fight.end(it);
    }
}

// ---- RING THE BELL

/// How many squares of a column get up, at least and at most: a longer tower would stand behind the name of the move.
const LONG: (usize, usize) = (3, 4);
/// How long before the bell the enemy starts on its way up, and what the bell, the boards and an elbow on the way do.
const SHOOTS: f64 = 0.85;
const DING: f64 = 1.1;
const THUD: f64 = 0.8;
const ELBOW: f64 = 0.4;

fn on_a_long_column(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5).only(|v| column(fight, me, v).len() >= LONG.0)
}

/// The squares of the column of `foe` that get up, its foot (the nearest to whoever looks at it) first: first those behind the enemy,
/// then those before it. The Glockenspiel stays below: it ends where that one stands or has walked. There may be gaps in it.
fn column(fight: &Fight, me: usize, foe: usize) -> Row {
    let place = fight.field.sq(fight.at(foe));
    let mut on = Squares::just(fight.at(foe));
    for way in [-1_i8, 1] {
        for i in 1..=5_i8 {
            let r = place.r + way * i;
            let Some(q) = fight.field.stage.find(crate::stage::Sq::new(place.c, r)) else {
                continue;
            };
            if on.many() == LONG.1 || q == fight.at(me) || fight.now.path.has(q) {
                break;
            }
            on.add(q);
        }
    }
    let mut all = Row::new();
    let mut left: Vec<At> = on.into_iter().collect();
    left.sort_by_key(|&q| -fight.field.sq(q).r);
    for q in left {
        all.push(q);
    }
    all
}

/// Tells of the `tower` (its squares from its foot up, and who goes up), of whom it `passes` on the way, and of the `ding` and the
/// `thud`.
fn ring_the_bell(fight: &mut Fight, me: usize, foe: usize) {
    let tower = column(fight, me, foe);
    fight.tell(me, say("tower").all(tower).on(foe));
    let squares: Squares = tower.into_iter().collect();
    let others = fight.foes_on(me, squares).only(|v| v != foe);
    let height = |fight: &Fight, v: usize| {
        let i = tower.into_iter().position(|q| q == fight.at(v)).unwrap_or(0);
        i as f64 / tower.len() as f64
    };
    for v in others.sorted_by(|v| (100.0 * height(fight, v)) as i32) {
        let up = height(fight, v);
        fight.later(-SHOOTS * (1.0 - up), |fight| {
            fight.tell(me, say("passes").on(v).n(up));
            fight.hit(me, v, ELBOW);
        });
    }
    fight.tell(me, say("ding").on(foe));
    fight.hit(me, foe, DING);
    fight.later(1.0, |fight| {
        if fight.alive(foe) {
            fight.tell(me, say("thud").on(foe));
            fight.hit(me, foe, THUD);
        }
    });
}

// ---- SNOW GLOBE

/// It is `shaken` (whom that hits), and everybody who is left has `snow` round it until it has had its turn.
fn snow_globe(fight: &mut Fight, me: usize) {
    let all = fight.foes(me);
    fight.tell(me, say("shaken").whom(all));
    for v in all {
        fight.hit(me, v, 2.0 * part(all.len()));
    }
    for v in all.into_iter().filter(|&v| fight.alive(v)).collect::<Vec<_>>() {
        let snow = Own::Snow { on: v as u8 };
        fight.comes_to_stay(me, snow, Span::Open, say("snow").on(v).at(fight.at(v)));
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// What `v` lost so far, in average hits of `me`.
    fn lost(fight: &Fight, me: usize, v: usize) -> f64 {
        let all: u16 = losses(fight, v).iter().map(|l| l.1).sum();
        f64::from(all) / (fight.field.average * fight.field.strength[me])
    }

    fn is_about(is: f64, share: f64) {
        assert!((is - share).abs() <= 0.09 * share, "{is} is not {share}");
    }

    /// The numbers of everything called `name` that was told, one after the other.
    fn told(fight: &Fight, name: &str) -> Vec<f64> {
        let its = log(fight).iter().filter_map(|e| match &e.what {
            What::Does { name: n, n: k, .. } if n == name => Some(*k),
            _ => None,
        });
        its.collect()
    }

    #[test]
    fn every_time_it_is_an_hour_later() {
        let who = [
            ("GLOCKENSPIEL", (1, 1)),
            ("OBOE", (5, 3)),
            ("TUBA", (2, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        let first = fight.act(0, Slot::Ability).aims(&fight, 0);
        assert_eq!(first.len(), 2, "one from the left and one from the right");
        let mut before = 0.0;
        for share in [0.7, 0.9, 1.1, 1.3, 0.7] {
            play_at(&mut fight, 0, Slot::Ability, Aim::Foe(3));
            let now = lost(&fight, 0, 3);
            is_about(now - before, share);
            before = now;
            fight.now.sn += 1;
        }
        assert_eq!(
            told(&fight, "door"),
            [1.0, 2.0, 3.0, 4.0, 1.0],
            "from the right, past its own side"
        );
        assert!(losses(&fight, 1).is_empty());
        // (behind the Tuba, too; but there the Harp is before it)
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!(told(&fight, "door").last(), Some(&-2.0));
    }

    #[test]
    fn they_ring_it_themselves() {
        let who = [
            ("GLOCKENSPIEL", (0, 0)),
            ("OBOE", (3, 2)),
            ("TUBA", (4, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        let at = q(&fight, 3, 3);
        play_at(&mut fight, 0, Slot::Lv2, Aim::At(2, at));
        is_about(lost(&fight, 0, 2), 0.6);
        // its own side stands beside it and never rings
        walks(&mut fight, 1, &[]);
        // the Tuba is still there, and goes round it: once a turn
        walks(&mut fight, 2, &[(4, 4), (3, 4)]);
        is_about(lost(&fight, 0, 2), 1.3);
        walks(&mut fight, 0, &[]);
        // the Harp comes along: ting on its last step, and the hotel after its big beat
        walks(&mut fight, 3, &[(5, 5), (5, 4), (4, 4)]);
        is_about(lost(&fight, 0, 3), 0.9);
        let hotel = log(&fight)
            .iter()
            .rfind(|e| matches!(&e.what, What::Hurt { .. }))
            .unwrap();
        let rung = log(&fight)
            .iter()
            .rfind(|e| matches!(&e.what, What::Does { name, .. } if name == "ting"))
            .unwrap();
        assert!(
            (hotel.beat - rung.beat - 1.5).abs() < 1e-6,
            "{} {}",
            hotel.beat,
            rung.beat
        );
        assert_eq!(told(&fight, "falls"), [0.0, 1.0, 2.0]);
        assert!(fight.stays.is_empty(), "that was its last guest");
    }

    #[test]
    fn a_column_gets_up() {
        let who = [
            ("GLOCKENSPIEL", (2, 6)),
            ("OBOE", (3, 1)),
            ("TUBA", (3, 4)),
            ("HARP", (3, 2)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        is_about(lost(&fight, 0, 2), 1.9);
        is_about(lost(&fight, 0, 3), 0.4);
        assert!(losses(&fight, 1).is_empty(), "never its own side");
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((3, 4), (3, 2)));
        let squares = |fight: &Fight, me: usize, foe: usize| {
            let rows = column(fight, me, foe).into_iter().map(|q| fight.field.sq(q).r);
            rows.collect::<Vec<_>>()
        };
        assert_eq!(squares(&fight, 0, 2), [4, 3, 2, 1]);
        assert_eq!(
            squares(&fight, 0, 3),
            [3, 2, 1, 0],
            "what is missing behind it is there before it"
        );
        let fight = on_stage(&[("GLOCKENSPIEL", (3, 1)), ("TUBA", (3, 0))]);
        assert_eq!(on_a_long_column(&fight, 0).len(), 0, "it stands on it itself");
    }

    #[test]
    fn deep_in_the_snow_they_get_one_square_far() {
        let who = [
            ("GLOCKENSPIEL", (0, 0)),
            ("OBOE", (3, 2)),
            ("TUBA", (4, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        for v in [2, 3] {
            is_about(lost(&fight, 0, v), 1.3);
            assert_eq!(fight.limits(v, 3).steps, 1);
        }
        assert_eq!(fight.limits(1, 3).steps, 3);
        walks(&mut fight, 2, &[(4, 4)]);
        assert_eq!((fight.limits(2, 3).steps, fight.limits(3, 3).steps), (3, 1));
    }
}
