//! Piano, the unfinished tune: A crazy little grand that stops before the last note every time, and everybody waits for the bang.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "PIANO",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Wrong note",
            "The square under a fighter up to 4 squares away becomes a red piano key, pressed down, with a small bomb wired to it. When that fighter leaves it, walking or pushed, the key comes up: bang.",
        ),
        Move::new(
            "BLACK AND WHITE",
            "The whole stage turns into piano keys, black and white like a chessboard. The Piano plays one colour now and the other on its next turn: every enemy who stands on that colour is thrown into the air.",
        ),
        Move::new(
            "PIANO ROLL",
            "The brake is off: the grand rolls up to 6 squares, may turn once, and scoops up every enemy in its way onto its lid. Then it stops dead, and all of them shoot off, one behind the other.",
        ),
        Move::new(
            "HIGH STRUNG",
            "Ties every enemy within 4 squares to itself, each by a piano string with a bomb on it. On the Piano's next big beat the longest string snaps, and that bomb goes off: so they all crowd round the Piano.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(|fight, me| fight.near(me, 4), wrong_note),
        Act::Own(colours, black_and_white),
        Act::Own(rides, piano_roll),
        Act::All(|fight, me| !fight.near(me, 4).is_empty(), high_strung),
    ])
    // (it rolls instead of walking first)
    .walk(Slot::Lv3, Walk::STILL),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The red key of Wrong note.
    RedKey(RedKey),
    /// The stage of BLACK AND WHITE.
    Keys {
        /// The colour that is played next: see [`colour`].
        next: u8,
    },
    /// The strings of HIGH STRUNG.
    Strings {
        /// Whom they tie to the Piano, a bit each.
        on: u8,
        /// The turn they came in.
        sn: u16,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match self {
            Own::RedKey(key) => Some(key.on.into()),
            _ => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::RedKey(key) if to(key.at.into()) != usize::from(key.at) => {
                let at = to(key.at.into()) as u8;
                Some(Own::RedKey(RedKey { at, ..key }).into())
            }
            _ => None,
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        match *self {
            // (nobody has left it, and there it goes by itself)
            Own::RedKey(key) if fight.now.sn >= key.until => key.comes_up(fight, it),
            Own::Keys { next } if who == it.by => {
                let there = on_colour(fight, it.by, next);
                fight.does(it, say("chord").whom(there).n(next.into()));
                fight.end(it);
                for v in there {
                    fight.bites(it, v, 1.1);
                }
                let up = red_keys(fight, it.by, there);
                for (red, key) in up {
                    key.comes_up(fight, red);
                }
            }
            _ => {}
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        if beat == 4 {
            next_big_beat(*self, fight, it, who);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        // (a missed turn has no beats, and in a head none go by)
        next_big_beat(*self, fight, it, who);
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At, _: How) {
        if let Own::RedKey(key) = *self
            && who == usize::from(key.on)
            && from == usize::from(key.at)
            && to != from
        {
            key.is_left(fight, it);
        }
    }

    fn out(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Strings { on, sn } = *self
            && on >> who & 1 == 1
        {
            match on & !(1 << who) {
                0 => fight.end(it),
                on => fight.becomes(it, Own::Strings { on, sn }),
            }
        }
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        if let Own::RedKey(key) = *self
            && who == usize::from(key.on)
            && fight.at(who) == usize::from(key.at)
        {
            // (its first step is the dear one)
            let hurts = key.share() * fight.field.average * fight.field.strength[it.by];
            for q in fight.round_about(key.at.into(), 1) {
                floor.cost[q] += hurts;
            }
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::RedKey(key) => 0.85 * key.share(),
            Own::Keys { next } => 0.1 + on_colour(fight, it.by, next).len() as f64,
            Own::Strings { on, .. } => longest(fight, it.by, on).map_or(0.0, |last| {
                let far = fight.straight(fight.at(it.by), fight.at(last));
                1.3 + 0.1 * far.min(6.0) + 0.6 * beside(fight, it.by, last).len() as f64
            }),
        }
    }
}

// ---- Wrong note

/// A square that is a red key now, pressed down.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RedKey {
    /// Where it is.
    at: u8,
    /// Who stands on it.
    on: u8,
    /// How many bombs are wired to it.
    bombs: u8,
    /// In which turn it comes up by itself.
    until: u16,
}

impl RedKey {
    /// What all of its bombs do, as a share of an average hit.
    fn share(&self) -> f64 {
        0.7 * f64::from(self.bombs)
    }

    /// Up it comes, and off goes all that is wired to it. Tells of the `bang` (whom, where; n: how many bombs).
    fn comes_up(self, fight: &mut Fight, it: It) {
        let on = self.on.into();
        fight.does(it, say("bang").on(on).at(self.at.into()).n(self.bombs.into()));
        fight.end(it);
        fight.bites(it, on, self.share());
    }

    /// Whoever stood on it is off it: up it comes, and if the hit that did this has an echo, after that.
    fn is_left(self, fight: &mut Fight, it: It) {
        let waits = echoes(fight, self.on.into());
        fight.later(waits, |fight| {
            if fight.stays_on(it) {
                self.comes_up(fight, it);
            }
        });
    }
}

/// For how many more beats `v` is still hit, also by the move that is being played (by the echo of a hit, say).
fn echoes(fight: &mut Fight, v: usize) -> f64 {
    let hitting = std::mem::take(&mut fight.now.hitting);
    let more = fight.still_hit(v);
    fight.now.hitting = hitting;
    more
}

/// The red key that `stay` is, if it is one.
fn red_key(stay: &crate::lasting::Stay) -> Option<(It, RedKey)> {
    match stay.own {
        All::Piano(Own::RedKey(key)) => Some((stay.it(), key)),
        _ => None,
    }
}

/// The red keys of the side of `me` under some of these enemies.
fn red_keys(fight: &Fight, me: usize, under: Heads) -> Vec<(It, RedKey)> {
    let under = |key: &RedKey| under.has(key.on.into()) && fight.at(key.on.into()) == usize::from(key.at);
    let all = fight.stays.iter().filter_map(red_key);
    all.filter(|(it, key)| under(key) && !fight.against(it.by, me))
        .collect()
}

/// There lies a red `key` of `me` now (whom it is under, where; n: how many bombs are wired to it).
fn lies(fight: &mut Fight, me: usize, key: RedKey) {
    let it = say("key").on(key.on.into()).at(key.at.into()).n(key.bombs.into());
    fight.comes_to_stay(me, Own::RedKey(key), Span::Open, it);
}

/// Tells of the `note` that flies there (from where, to where, at whom). The square under that one becomes a red `key`, or if
/// it is one already, that gets `another` bomb (n: how many it has then).
fn wrong_note(fight: &mut Fight, me: usize, foe: usize) {
    let (from, at) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("note").at(from).at(at).on(foe));
    let old = red_keys(fight, me, [foe].into_iter().collect());
    if let Some(&(it, key)) = old.first() {
        let bombs = key.bombs + 1;
        fight.becomes(it, Own::RedKey(RedKey { bombs, ..key }));
        fight.does(it, say("another").on(foe).at(at).n(bombs.into()));
    } else {
        let key = RedKey {
            at: at as u8,
            on: foe as u8,
            bombs: 1,
            until: fight.rounds(2),
        };
        lies(fight, me, key);
    }
    fight.hit(me, foe, 0.4);
}

// ---- BLACK AND WHITE

/// Which colour the key on `q` has: 0 for white, 1 for black.
fn colour(fight: &Fight, q: At) -> u8 {
    let q = fight.field.sq(q);
    (q.c + q.r).rem_euclid(2) as u8
}

/// The enemies of `me` who stand on keys of that colour.
fn on_colour(fight: &Fight, me: usize, which: u8) -> Heads {
    fight.near(me, FAR).only(|v| colour(fight, fight.at(v)) == which)
}

/// The colours that enemies stand on.
fn colours(fight: &Fight, me: usize) -> Vec<Aim> {
    let there = |k: &u8| !on_colour(fight, me, *k).is_empty();
    (0..2).filter(there).map(|k| Aim::Far(Dir(0), k)).collect()
}

/// One colour now: the `keys` come with it (n: which one, whom it throws up, and which squares are red keys then), and see
/// [`Own::Keys`] for the `chord` of the other.
fn black_and_white(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Far(_, first) = aim else { return };
    let there = on_colour(fight, me, first);
    let red: Vec<(It, RedKey)> = fight.stays.iter().filter_map(red_key).collect();
    let keys = say("keys").all(red.iter().map(|r| r.1.at.into()));
    let keys = keys.whom(there).n(first.into());
    fight.comes_to_stay(me, Own::Keys { next: 1 - first }, Span::Open, keys);
    // (what has come last is drawn on top: the red keys are laid again on the new ones)
    for (it, key) in red {
        fight.does(it, say("again"));
        fight.end(it);
        lies(fight, it.by, key);
    }
    for v in there {
        fight.hit(me, v, 1.1);
    }
    // whoever flies up is off its red key, too
    for (it, key) in red_keys(fight, me, there) {
        key.is_left(fight, it);
    }
}

// ---- PIANO ROLL

/// How many squares it rolls.
const ROLLS: usize = 6;

/// The square it rolls onto from `q`: nobody stands there, or an enemy that it can scoop up.
fn rolls_onto(fight: &Fight, me: usize, q: At, dir: Dir) -> Option<At> {
    let to = fight.step(q, dir)?;
    let scoops = |v: usize| v == me || fight.against(me, v) && !fight.of(v).dug;
    (!fight.shut_to(to, me) && fight.who(to).is_none_or(scoops)).then_some(to)
}

/// Where the ones on its lid land, one behind the other, the furthest first: up to `n` free squares in front of it.
fn in_front(fight: &Fight, me: usize, end: At, dir: Dir, n: usize) -> Row {
    let row = fight.row(end, dir, Line::flies(n as u8 + 2));
    let free = |q: At| q == fight.at(me) || fight.free(q) || fight.who(q).is_some_and(|v| fight.against(me, v));
    row.reversed().only(free).at_most(n)
}

/// Every group of enemies that it can take along, each on the way that shows it best: straight on, or round one bend. The
/// squares are the one where it turns and the one where it brakes.
fn rides(fight: &Fight, me: usize) -> Vec<Aim> {
    let start = fight.at(me);
    let mut best: Vec<(u8, f64, Aim)> = Vec::new();
    let taken = |q: At| fight.who(q).filter(|&v| v != me).map_or(0, |v| 1u8 << v);
    let mut ends = |group: u8, (turn, end): (At, At), dir: Dir, n: usize| {
        if group == 0 {
            return;
        }
        let some = group.count_ones() as usize;
        let room = in_front(fight, me, end, dir, some).len();
        let sits = if taken(end) == 0 { 1.5 } else { 0.0 };
        // (towards the wall the grand would hide them)
        let seen = if dir.dr() < 0 { 0.0 } else { 0.4 };
        let good = 2.0 * room as f64 + sits + seen + 0.1 * n as f64;
        let ride = (group, good, Aim::Spots(turn, end));
        match best.iter_mut().find(|b| b.0 == group) {
            Some(old) if old.1 >= good => {}
            Some(old) => *old = ride,
            None => best.push(ride),
        }
    };
    for dir in Dir::ALL {
        let (mut q, mut group) = (start, 0);
        for n in 1..=ROLLS {
            let Some(to) = rolls_onto(fight, me, q, dir) else { break };
            (q, group) = (to, group | taken(to));
            ends(group, (q, q), dir, n);
            for bend in [-2, -1, 1, 2] {
                let (mut t, mut more) = (q, group);
                for m in n + 1..=ROLLS {
                    let Some(to) = rolls_onto(fight, me, t, dir.turned(bend)) else {
                        break;
                    };
                    (t, more) = (to, more | taken(to));
                    ends(more, (q, t), dir.turned(bend), m);
                }
            }
        }
    }
    best.sort_by_key(|b| (std::cmp::Reverse(b.0.count_ones()), b.0));
    best.into_iter().take(10).map(|b| b.2).collect()
}

/// It rolls on beats 2 and 3 and brakes on the big one. Tells of the `roll` as it sets off (from where, over which squares;
/// n: how many beats it takes), of every `scoop` (whom, where), of the `brake` (where, who is on its lid, the one at the back
/// first; n: which way it goes), and of everybody that `flies` off it (whom, to where; n: how many flew before it).
fn piano_roll(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Spots(turn, end) = aim else { return };
    let start = fight.at(me);
    let (mut way, mut dir) = (vec![start], Dir(0));
    for to in [turn, end] {
        let mut from = way[way.len() - 1];
        if from != to {
            dir = fight.field.stage.dir_to(from, to);
        }
        while from != to && way.len() <= ROLLS {
            let Some(q) = fight.step(from, dir) else { break };
            way.push(q);
            from = q;
        }
    }
    let each = (2.0 / (way.len() - 1).max(1) as f64).min(0.5);
    let takes = each * (way.len() - 1) as f64;
    fight.later(-takes, |fight| {
        fight.tell(me, say("roll").all(way.iter().copied()).n(takes))
    });
    let mut lid = Heads::new();
    for i in 1..way.len() {
        fight.later(each * i as f64 - takes, |fight| {
            // (something on its way may have stopped it, or taken it elsewhere)
            let (from, to) = (way[i - 1], way[i]);
            if !fight.alive(me)
                || fight.at(me) != from
                || rolls_onto(fight, me, from, dir_of(fight, from, to)) != Some(to)
            {
                return;
            }
            if let Some(v) = fight.who(to) {
                fight.tell(me, say("scoop").on(v).at(to).n(lid.len() as f64));
                fight.leave(v);
                lid.push(v);
            }
            fight.send(me, to, Way::slides(each).landing());
        });
    }
    // it stops dead, and off they go: the last one it has scooped up sits in front
    let front = in_front(fight, me, fight.at(me), dir, lid.len());
    // (whoever is on its lid gets off it even if something on the way has put the Piano out)
    let there = fight.alive(me);
    if there {
        fight.tell(me, say("brake").at(fight.at(me)).whom(lid).n(dir.0.into()));
    }
    let off = lid.reversed();
    let near = fight.step(fight.at(me), dir).unwrap_or(fight.at(me));
    for (i, v) in off.into_iter().enumerate() {
        // (all of them are off it on the big beat, before the first hit: the ones behind only fly longer)
        let way = Way::flies(0.7 + FLIES * i as f64, 0.9);
        fight.back(v, front.get(i).unwrap_or(near), way);
        if there && fight.alive(v) {
            fight.tell(me, say("flies").on(v).at(fight.at(v)).n(i as f64));
        }
    }
    if !there {
        return;
    }
    let share = if lid.len() == 1 { 1.8 } else { 1.2 };
    for (i, v) in off.into_iter().enumerate() {
        let waits = echoes(fight, v).max(FLIES * i as f64);
        fight.later(waits, |fight| {
            fight.hit(me, v, share);
        });
    }
}

/// How many beats after one another they fly off its lid.
const FLIES: f64 = 0.25;

fn dir_of(fight: &Fight, from: At, to: At) -> Dir {
    fight.field.stage.dir_to(from, to)
}

// ---- HIGH STRUNG

/// Tells of the `strings` (whom they tie to it).
fn high_strung(fight: &mut Fight, me: usize) {
    let tied = fight.near(me, 4);
    let on = tied.into_iter().fold(0, |all, v| all | 1u8 << v);
    let own = Own::Strings { on, sn: fight.now.sn };
    fight.comes_to_stay(me, own, Span::Open, say("strings").whom(tied));
    for v in tied {
        fight.hit(me, v, 0.6);
    }
}

/// Who hangs on the longest string of `me`: of those on the stage the one furthest away from it.
fn longest(fight: &Fight, me: usize, on: u8) -> Option<usize> {
    let from = fight.at(me);
    let tied = fight.there().only(|v| on >> v & 1 == 1);
    best_of(tied, |v| fight.straight(from, fight.at(v)))
}

/// The enemies of `me` next to that one.
fn beside(fight: &Fight, me: usize, last: usize) -> Heads {
    fight.near_to(me, fight.at(last), 1).only(|v| v != last)
}

/// On the big beat of the Piano's next turn one of its strings snaps.
fn next_big_beat(own: Own, fight: &mut Fight, it: It, who: usize) {
    if let Own::Strings { on, sn } = own
        && who == it.by
        && fight.now.sn > sn
    {
        snaps(fight, it, on);
    }
}

/// The longest one snaps. Tells of the `snap` (whom, from where to where; n: how many more its bomb gets).
fn snaps(fight: &mut Fight, it: It, on: u8) {
    let Some(last) = longest(fight, it.by, on) else {
        fight.end(it);
        return;
    };
    let more = beside(fight, it.by, last);
    // (the move of that beat may still be hitting them: the bomb waits for that)
    let hit = more.into_iter().chain([last]).map(|v| fight.still_hit(v));
    let waits = hit.fold(0.0, f64::max);
    fight.later(waits, |fight| {
        let (from, to) = (fight.at(it.by), fight.at(last));
        fight.does(it, say("snap").on(last).at(from).at(to).n(more.len() as f64));
        fight.end(it);
        fight.bites(it, last, 1.9);
        for v in more {
            fight.bites(it, v, 0.6);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// What an average hit so many times as hard takes.
    fn hits(fight: &Fight, share: f64) -> f64 {
        share * fight.field.average
    }

    fn near(lost: u16, share: f64, fight: &Fight) -> bool {
        (f64::from(lost) / hits(fight, share) - 1.0).abs() < 0.25
    }

    #[test]
    fn the_red_key_goes_off_as_soon_as_it_is_left() {
        let who = [("PIANO", (1, 3)), ("TUBA", (4, 3))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 1, "it stands still and holds its breath");
        // Played on again it gets a second bomb; and the first step sets both off.
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(1))));
        assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (2, 1));
        walks(&mut fight, 1, &[(4, 4), (4, 5)]);
        let lost = losses(&fight, 1);
        assert!(lost.len() == 3 && near(lost[2].1, 1.4, &fight), "{lost:?}");
        assert!(fight.stays.is_empty());
        // A push does it, too; and after two rounds it goes off by itself.
        for pushed in [true, false] {
            let mut fight = on_stage(&who);
            play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
            if pushed {
                fight.push(1, Dir(0), 1);
            } else {
                for me in [1, 0, 1] {
                    walks(&mut fight, me, &[]);
                }
                assert_eq!(losses(&fight, 1).len(), 1);
                walks(&mut fight, 0, &[]);
            }
            let lost = losses(&fight, 1);
            assert!(lost.len() == 2 && near(lost[1].1, 0.7, &fight), "{lost:?}");
        }
    }

    #[test]
    fn first_one_colour_and_then_the_other() {
        let who = [("PIANO", (0, 0)), ("OBOE", (0, 6)), ("TUBA", (4, 4)), ("HARP", (6, 3))];
        let mut fight = on_stage(&who);
        let aims = fight.act(0, Slot::Lv2).aims(&fight, 0);
        assert_eq!(aims, [Aim::Far(Dir(0), 0), Aim::Far(Dir(0), 1)]);
        play_at(&mut fight, 0, Slot::Lv2, aims[0]);
        assert_eq!([2, 3].map(|v| losses(&fight, v).len()), [1, 0]);
        // One of them steps onto the colour that is over; the other one stays where it is, and gets the second chord.
        walks(&mut fight, 2, &[(5, 4), (5, 5)]);
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 3, &[]);
        walks(&mut fight, 0, &[]);
        assert_eq!([2, 3].map(|v| losses(&fight, v).len()), [1, 1]);
        assert!(fight.stays.is_empty());
        // Whoever flies up is off its red key.
        let mut fight = on_stage(&[("PIANO", (0, 4)), ("TUBA", (4, 4))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        walks(&mut fight, 1, &[]);
        turn(&mut fight, 0, &[], Some((Slot::Lv2, Aim::Far(Dir(0), 0))));
        assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (3, 1));
    }

    #[test]
    fn it_takes_them_along_on_its_lid_and_brakes() {
        let who = [("PIANO", (0, 0)), ("OBOE", (0, 6)), ("TUBA", (2, 0)), ("HARP", (3, 2))];
        let mut fight = on_stage(&who);
        let aims = fight.act(0, Slot::Lv3).aims(&fight, 0);
        assert!(aims.len() == 3, "both, or one of them: {aims:?}");
        play_at(&mut fight, 0, Slot::Lv3, aims[0]);
        let [me, tuba, harp] = [0, 2, 3].map(|v| sq(&fight, v));
        assert!(me.0 == 3 && me.1 >= 3, "round the bend: {me:?}");
        assert_eq!((tuba.0, harp.0), (3, 3));
        assert!(
            harp.1 > tuba.1 && tuba.1 > me.1,
            "one behind the other: {me:?} {tuba:?} {harp:?}"
        );
        assert!([2, 3].iter().all(|&v| near(losses(&fight, v)[0].1, 1.2, &fight)));
        // At the edge there is no room in front of it.
        let mut fight = on_stage(&[("PIANO", (4, 0)), ("TUBA", (6, 0))]);
        play(&mut fight, 0, Slot::Lv3);
        assert!(near(losses(&fight, 1)[0].1, 1.8, &fight) && !fight.of(1).away);
    }

    #[test]
    fn the_longest_string_snaps() {
        let who = [("PIANO", (0, 0)), ("OBOE", (0, 6)), ("TUBA", (2, 0)), ("HARP", (3, 1))];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        assert_eq!([2, 3].map(|v| losses(&fight, v).len()), [1, 1]);
        // The Tuba gets away and the Harp comes close: that is how it is the other one.
        walks(&mut fight, 2, &[(3, 0), (4, 0)]);
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 3, &[(2, 1), (1, 1)]);
        walks(&mut fight, 0, &[(0, 1)]);
        let [tuba, harp] = [2, 3].map(|v| losses(&fight, v));
        assert!(tuba.len() == 2 && near(tuba[1].1, 1.9, &fight), "{tuba:?}");
        assert!(harp.len() == 1 && fight.stays.is_empty());
    }
}
