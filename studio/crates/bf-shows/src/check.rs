//! Whether a fighter's show holds up in every frame it may have to draw ([`check`]): what the bench's `--check` tells
//! whoever wrote it, and what the tests ask of all sixty.
//!
//! It plays matches until it has turns of all four attacks, from both sides of the page, with few balls and with many,
//! ending in every way they can (a hit, a pop, a dome, a friend, a note in the way, a miss, many at once), and draws
//! what the show has in their frames, without the page under it: as the video sees them, close up, and from over the
//! page's four corners. How a show looks is not its business: that is for eyes, and the bench.

use std::sync::Arc;
use std::time::Instant;

use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W};
use bf_barfight::{Hit, Match, Side, Turn};
use bf_content::build_bar_picture_with;
use bf_core::fightfile::FightFile;
use bf_picture::config::FPS;
use bf_picture::img::Rgb8;
use bf_picture::page::camera::wishes_seen;
use bf_picture::page::strike::{LAST, Show, Shows, luma};
use bf_picture::page::{BarPicture, shot_head};
use rayon::prelude::*;

use crate::show_of;
use crate::turns::{self, ATTACKS, ENDS, End, Which};

/// What a check found.
#[derive(Clone, Debug, Default)]
pub struct Checked {
    /// How many turns it went through, and how many frames of them it drew.
    pub turns: usize,
    pub frames: usize,
    /// How long a frame with the show takes next to the same one without it: on average, and at its slowest with where
    /// that was. Nothing for a check that was not asked for it.
    pub cost: Option<(f64, f64, String)>,
    /// The most the whole picture's brightness moves from one frame to the next next to what it may there, levels of 255,
    /// and where; as `cost`.
    pub step: Option<(Step, String)>,
    /// For each attack that wants something of the camera (`Act::camera`): in how many of the frames in which the camera can
    /// be there it has that in its picture, of how many, and in how many turns.
    pub seen: Vec<(&'static str, [usize; 2], usize)>,
    /// What is wrong, a line each: none for a show that holds up.
    pub faults: Vec<String>,
}

/// The most a frame may take with a show, next to the same frame without it, on average and at its slowest.
pub const MEAN: f64 = 1.5;
pub const SLOWEST: f64 = 2.0;

/// The most the mean brightness of the whole picture moves from one frame to the next, levels of 255: more is a flash,
/// and this mode has none; and as the match's last pop bursts, for a beat and a half: its light may fill the room, and the
/// room goes dark round it, so that whatever big thing is on its way off the page then leaves a darker picture behind it.
pub const STEP: f64 = 8.0;
pub const LAST_POP: f64 = 18.0;

/// A step of the whole picture's brightness from one frame to the next, levels of 255: how big it is, and the most it may
/// be there ([`STEP`], [`LAST_POP`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub by: f64,
    pub most: f64,
}

impl Step {
    /// How big it is next to what it may be: above 1 it is a flash.
    pub fn share(&self) -> f64 {
        self.by / self.most
    }
}

/// The least share of the frames in which the camera can be there that it has what an attack wants of it: less, and hardly
/// anybody sees it.
pub const SEEN: f64 = 0.35;
/// Over how many of the fighter's matches that is counted besides the ones drawn, with one ball a side and with three: a
/// few turns say little (the camera has what the BASS GUITAR's slingshot wants in seven frames of ten over many matches,
/// and in none of some).
const COUNTED: u64 = 40;

/// How big the balls are close up, pixels.
const CLOSE: f64 = 28.0;
/// How big a part of what lies round a struck ball the frame of its hit changes at least, a share.
const STRUCK: f64 = 0.06;
/// How far round it that is, balls.
const ROUND: f64 = 2.4;

/// A turn to go through.
struct Case {
    pic: Arc<BarPicture>,
    k: usize,
    shows: Shows,
    /// Its attack; that, how it ends and from which side, for a fault's line.
    which: Which,
    name: String,
    /// Whether it is gone through frame by frame, timed and looked at for a flash: one turn of each special is, its plain
    /// hit from the left if there is one, and one of each of the ordinary attack's three endings.
    first: bool,
    /// The fight file, for the same match's picture without the shows.
    ff: FightFile,
}

/// Checks the attacks that the show of the fighter `name` draws (none of a stub's), or `only` one of them, drawing every
/// `every`th frame (1 for all of them); `cost` for what it costs and whether the whole picture flashes too, which takes a
/// while longer.
///
/// # Errors
/// If its matches cannot be played or drawn.
pub fn check(name: &str, only: Option<Which>, every: usize, cost: bool) -> Result<Checked, String> {
    check_show(name, show_of(name), only, every, cost)
}

/// [`check`] of the show `show` as the fighter `name`'s.
///
/// # Errors
/// As [`check`].
pub fn check_show(
    name: &str,
    show: &'static Show,
    only: Option<Which>,
    every: usize,
    cost: bool,
) -> Result<Checked, String> {
    if show.blank() {
        return Ok(Checked::default());
    }
    let attacks: Vec<(Which, &'static str)> = (ATTACKS.into_iter())
        .filter(|(w, _)| show.act(*w).drawn() && only.is_none_or(|o| o == *w))
        .collect();
    let mut cases = Vec::new();
    for (left, balls) in [(true, 3), (false, 4), (true, 1)] {
        find(name, show, &attacks, (left, balls), &mut cases)?;
    }
    let mut all = Checked::default();
    for (which, attack) in &attacks {
        if cases.iter().any(|c| c.which == *which && c.first) {
            continue;
        }
        // (one that never hits plainly, as one that only gives HP back, is gone through as it comes)
        match cases.iter_mut().find(|c| c.which == *which) {
            Some(c) => c.first = true,
            None => all.faults.push(format!(
                "{attack}: it never came up in any match, so nothing of it was checked"
            )),
        }
    }
    camera(name, show, &attacks, &cases, &mut all)?;
    let every = every.max(1);
    let parts: Vec<Checked> = (cases.par_iter()).map(|c| go_through(c, every, cost)).collect();
    let mut costs = Vec::new();
    for p in parts {
        all.turns += 1;
        all.frames += p.frames;
        all.faults.extend(p.faults);
        costs.extend(p.cost);
        if p.step
            .as_ref()
            .is_some_and(|s| all.step.as_ref().is_none_or(|a| s.0.share() > a.0.share()))
        {
            all.step = p.step;
        }
    }
    if let Some(top) = costs.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
        let mean = costs.iter().map(|c| c.0).sum::<f64>() / costs.len() as f64;
        if mean > MEAN {
            let line = format!("its frames take {mean:.2} times as long as without it (at most {MEAN})");
            all.faults.push(line);
        }
        if top.1 > SLOWEST {
            let line = format!(
                "{}: this frame takes {:.2} times as long as without the show (at most {SLOWEST})",
                top.2, top.1
            );
            all.faults.push(line);
        }
        all.cost = Some((mean, top.1, top.2.clone()));
    }
    // (one turn can say the same in a hundred frames)
    all.faults.dedup();
    all.faults.truncate(24);
    Ok(all)
}

/// Adds to `all` how much the camera sees of what the attacks of `show`, the fighter `name`'s, want of it: over the whole
/// matches of `cases`, and over [`COUNTED`] more against its first opponent.
fn camera(
    name: &str,
    show: &'static Show,
    attacks: &[(Which, &'static str)],
    cases: &[Case],
    all: &mut Checked,
) -> Result<(), String> {
    let wishing: Vec<_> = (attacks.iter())
        .filter(|(w, _)| show.act(*w).wish().is_some())
        .collect();
    let Some(vs) = turns::foes(name).next().filter(|_| !wishing.is_empty()) else {
        return Ok(());
    };
    // what each of them has seen: its frames, those it could have seen, its turns
    let mut told = vec![([0, 0], 0); wishing.len()];
    let mut count = |m: &Match, me: Side, shows: Shows| {
        for (k, _, [there, of]) in wishes_seen(m, shows) {
            let turn = &m.turns[k];
            for ((which, _), (seen, turns)) in wishing.iter().zip(&mut told) {
                if turn.side == me && turns::plays(turn, *which) {
                    *seen = [seen[0] + there, seen[1] + of];
                    *turns += 1;
                }
            }
        }
    };
    let mut gone: Vec<&Arc<BarPicture>> = Vec::new();
    for c in cases {
        if !gone.iter().any(|p| Arc::ptr_eq(p, &c.pic)) {
            gone.push(&c.pic);
            count(c.pic.record(), c.pic.record().turns[c.k].side, c.shows);
        }
    }
    let shows = Shows([show, show_of(vs)]);
    for balls in [1, 3] {
        turns::matches(&turns::fight([name, vs], balls, 118.0)?, COUNTED, |m, _| {
            count(m, Side::A, shows);
            false
        })?;
    }
    for ((_, attack), (seen, turns)) in wishing.into_iter().zip(told) {
        if (seen[0] as f64) < SEEN * seen[1] as f64 {
            all.faults.push(format!(
                "{attack}: the camera has what it wants of it in {} of {} frames only",
                seen[0], seen[1]
            ));
        }
        all.seen.push((attack, seen, turns));
    }
    Ok(())
}

/// A turn that is looked for: its attack, how it ends, and which of three endings its show then has by turns.
struct Wanted<'a> {
    which: Which,
    attack: &'a str,
    end: End,
    word: &'a str,
    nth: Option<usize>,
}

/// Adds to `cases` a turn of the fighter's for each of `attacks` and each end that its matches with `balls` a side have, on
/// the left side or the right.
fn find(
    name: &str,
    show: &'static Show,
    attacks: &[(Which, &'static str)],
    (left, balls): (bool, u8),
    cases: &mut Vec<Case>,
) -> Result<(), String> {
    let mut wanted: Vec<Wanted> = (attacks.iter())
        .flat_map(|&(which, attack)| {
            ENDS.iter().flat_map(move |&(end, word)| {
                // (the ordinary attack ends in one of three ways, by turns: each of them is gone through frame by frame)
                let three = which.is_none() && end == End::Hit && left && balls == 3;
                let ways = if three {
                    vec![Some(0), Some(1), Some(2)]
                } else {
                    vec![None]
                };
                ways.into_iter().map(move |nth| Wanted {
                    which,
                    attack,
                    end,
                    word,
                    nth,
                })
            })
        })
        .collect();
    // its first opponent; the others only for an attack that has not come up at all, and for the plain hit that is gone
    // through frame by frame
    for (i, vs) in turns::foes(name).enumerate() {
        if i > 0 {
            let first = |end: End| left && balls == 3 && end == End::Hit;
            wanted.retain(|w| first(w.end) || !cases.iter().any(|c| c.which == w.which));
        }
        if !wanted.is_empty() {
            against(name, show, vs, left, balls, &mut wanted, cases)?;
        }
    }
    Ok(())
}

/// [`find`] against the fighter `vs`: what it finds is no longer `wanted`.
fn against(
    name: &str,
    show: &'static Show,
    vs: &str,
    left: bool,
    balls: u8,
    wanted: &mut Vec<Wanted>,
    cases: &mut Vec<Case>,
) -> Result<(), String> {
    let (pair, shows) = if left {
        ([name, vs], Shows([show, show_of(vs)]))
    } else {
        ([vs, name], Shows([show_of(vs), show]))
    };
    let ff = turns::fight(pair, balls, if left { 118.0 } else { 150.0 })?;
    let me = usize::from(!left);
    let mut found: Vec<(Arc<Match>, u64, usize, Which, String, bool)> = Vec::new();
    turns::matches(&ff, 60, |m, seed| {
        for (k, turn) in m.turns.iter().enumerate().filter(|(_, t)| t.side.index() == me) {
            let is =
                |w: &Wanted| turns::plays(turn, w.which) && turns::fits(m, turn, w.end) && turns::ends_as(m, k, w.nth);
            let Some(at) = wanted.iter().position(is) else { continue };
            let w = wanted.remove(at);
            let side = if left { 'A' } else { 'B' };
            let ending = w.nth.map_or(String::new(), |n| format!(", ending {}", n + 1));
            let what = format!(
                "{} ({}{ending}, side {side} against {vs}, {balls} balls, match {seed}, turn {})",
                w.attack, w.word, turn.n
            );
            let first = left && balls == 3 && w.end == End::Hit;
            found.push((Arc::clone(m), seed, k, w.which, what, first));
        }
        wanted.is_empty()
    })?;
    let mut made: Vec<(u64, Arc<BarPicture>)> = Vec::new();
    for (m, seed, k, which, name, first) in found {
        let mut ff = ff.clone();
        ff.seed = Some(seed);
        let pic = match made.iter().find(|p| p.0 == seed) {
            Some((_, pic)) => Arc::clone(pic),
            None => {
                let pic = build_bar_picture_with(m, &ff, FPS, shows).map_err(|e| e.to_string())?;
                let pic = Arc::new(pic);
                made.push((seed, Arc::clone(&pic)));
                pic
            }
        };
        cases.push(Case {
            pic,
            k,
            shows,
            which,
            name,
            first,
            ff,
        });
    }
    Ok(())
}

/// Goes through the frames of one turn.
fn go_through(c: &Case, every: usize, cost: bool) -> Checked {
    let (m, turn) = (c.pic.record(), &c.pic.record().turns[c.k]);
    let beat = m.clock.bar / 4.0;
    let fps = f64::from(FPS);
    let mut out = Checked::default();
    // what stays (a dome, a charge, a mark) goes on through the turns after it
    let (from, one) = (turn.t_aim, turn.t_one);
    let last = (one + (LAST + 8.0) * beat).min(m.turns.last().map_or(one, |t| t.t_end));
    let every = if c.first { every } else { 3 * every + 5 };
    for f in (from * fps).ceil() as usize..=(last * fps) as usize {
        let t = f as f64 / fps;
        let b = (t - one) / beat;
        let of_it = b <= LAST;
        if !f.is_multiple_of(if of_it { every } else { 5 * every }) {
            continue;
        }
        let mut look = |view| {
            out.frames += 1;
            c.pic.strikes_alone(t, view)
        };
        let (_, page) = look((PAGE_W / 2.0, PAGE_H / 2.0, 0.5));
        // (it waits half a beat where something an earlier turn left goes off as it aims)
        let begins = if turn.hits.iter().any(|h| h.t < one) {
            -3.35
        } else {
            -3.85
        };
        if of_it && b > begins && b <= 0.0 && changed(&page, |_, _| true).0 < 12 {
            out.faults
                .push(format!("{}: nothing to see {b:.2} beats from its hit", c.name));
        }
        look(c.pic.camera(t));
        if f.is_multiple_of(3 * every) {
            let (x, y) = focus(m, turn, t);
            look((x, y, CLOSE / BALL_R));
        }
        if f.is_multiple_of(12 * every) {
            for (x, y) in [(0.0, 0.0), (PAGE_W, 0.0), (0.0, PAGE_H), (PAGE_W, PAGE_H)] {
                look((x, y, 2.0));
            }
        }
    }
    for hit in turn.hits.iter().filter(|h| h.from_turn == turn.n) {
        let (share, same) = strikes(c, hit);
        out.frames += 3;
        if share < STRUCK {
            out.faults.push(format!(
                "{}: nothing happens on ball {} on the very frame of its hit, {:.2} beats after the one",
                c.name,
                hit.ball,
                (hit.t - one) / beat
            ));
        }
        if !same {
            out.faults
                .push(format!("{}: the same frame drawn twice is not the same", c.name));
        }
    }
    if cost && c.first {
        match build_bar_picture_with(Arc::new(m.clone()), &c.ff, FPS, Shows::NONE) {
            Ok(bare) => out.cost = Some(costs(c, &bare, turn, beat)),
            Err(e) => out.faults.push(format!("{}: {e}", c.name)),
        }
        let (step, b) = steps(c, turn, beat);
        let place = format!("{}, {b:.1} beats from its hit", c.name);
        if step.share() > 1.0 {
            out.faults.push(format!(
                "{place}: the whole picture flashes, by {:.1} levels of 255 in one frame (at most {})",
                step.by, step.most
            ));
        }
        out.step = Some((step, place));
    }
    out
}

/// The most the mean brightness of the whole picture moves from one frame of the turn's video to the next, next to what
/// it may there, and how many beats from the hit that is. The two are looked at through the later one's camera: a camera
/// on its way over the page changes how bright the picture is too, and that is no flash.
fn steps(c: &Case, turn: &Turn, beat: f64) -> (Step, f64) {
    let fps = f64::from(FPS);
    let last_pop = |t: f64| (c.pic.record().t_ko).is_some_and(|ko| (ko..ko + 1.5 * beat).contains(&t));
    let frames = (turn.t_aim * fps).ceil() as usize..=((turn.t_one + LAST * beat) * fps) as usize;
    let mean = |t: f64, camera: f64| {
        let img = c.pic.look_at(t, c.pic.camera(camera));
        let all: f64 = (img.data.as_chunks::<3>().0.iter())
            .map(|&px| luma(px.map(f64::from)))
            .sum();
        all / (img.w * img.h) as f64
    };
    let none = Step { by: 0.0, most: STEP };
    let (mut worst, mut last) = ((none, 0.0), mean(turn.t_aim, turn.t_aim));
    // every other frame, and from each to the next where anything happens
    for t in frames.step_by(2).map(|f| f as f64 / fps) {
        let now = mean(t, t);
        let mut step = (now - last).abs();
        if step > STEP / 4.0 || turn.hits.iter().any(|h| (t - h.t).abs() < 3.0 / fps) {
            let (one, two) = (t - 1.0 / fps, t - 2.0 / fps);
            step = (now - mean(one, t)).abs().max((mean(one, one) - mean(two, one)).abs());
        }
        let step = Step {
            by: step,
            most: if last_pop(t) { LAST_POP } else { STEP },
        };
        if step.share() > worst.0.share() {
            worst = (step, (t - turn.t_one) / beat);
        }
        last = now;
    }
    worst
}

/// How big a part of what lies round the struck ball the frame of its hit changes from the one before, and whether that
/// frame drawn again is the same.
fn strikes(c: &Case, hit: &Hit) -> (f64, bool) {
    let [x, y] = c.pic.record().place(hit.ball, hit.t);
    let view = (x, y, 26.0 / BALL_R);
    let at = |t: f64| c.pic.strikes_alone(t, view).1;
    let (before, now) = (at(hit.t - 1.0 / f64::from(FPS)), at(hit.t + 1e-6));
    let r = ROUND * 26.0;
    let near = |x: usize, y: usize| {
        let (dx, dy) = (
            x as f64 + 0.5 - before.w as f64 / 2.0,
            y as f64 + 0.5 - before.h as f64 / 2.0,
        );
        dx * dx + dy * dy < r * r
    };
    let (mut round, mut other) = (0, 0);
    for y in 0..now.h {
        for x in (0..now.w).filter(|&x| near(x, y)) {
            round += 1;
            other += usize::from(before.px(x, y) != now.px(x, y));
        }
    }
    (other as f64 / f64::from(round), at(hit.t + 1e-6) == now)
}

/// How many pixels of `img` where `on` says are not the flat page's, and how many are.
fn changed(img: &Rgb8, on: impl Fn(usize, usize) -> bool) -> (usize, usize) {
    let flat = img.px(0, 0).to_vec();
    let (mut other, mut same) = (0, 0);
    for y in 0..img.h {
        for x in (0..img.w).filter(|&x| on(x, y)) {
            if img.px(x, y) == flat {
                same += 1;
            } else {
                other += 1;
            }
        }
    }
    (other, same)
}

/// The page point where the turn is at the time `t`: its shooter, its shot, what it hit.
fn focus(m: &Match, turn: &Turn, t: f64) -> (f64, f64) {
    let landed = (turn.hits.iter().rev()).find(|h| h.t <= t).map(|h| (h.x, h.y));
    landed
        .or_else(|| shot_head(m, turn, t.min(turn.t_one)).map(|p| (p[0], p[1])))
        .or_else(|| turn.ball.map(|i| m.place(i, turn.t_one)).map(|[x, y]| (x, y)))
        .unwrap_or((PAGE_W / 2.0, PAGE_H / 2.0))
}

/// How long the turn's frames take with the show, next to the same ones in the picture `bare` without it: on average,
/// and at the slowest with where that is.
fn costs(c: &Case, bare: &BarPicture, turn: &Turn, beat: f64) -> (f64, f64, String) {
    let time = |pic: &BarPicture, t: f64| {
        let from = Instant::now();
        std::hint::black_box(pic.look_at(t, pic.camera(t)));
        from.elapsed().as_secs_f64()
    };
    // (whatever else the machine does only makes it slower: the quickest of a few is what it takes)
    let ratio = |t: f64, tries: usize| {
        let best = |pic: &BarPicture| (0..tries).map(|_| time(pic, t)).fold(f64::INFINITY, f64::min);
        best(&c.pic) / best(bare)
    };
    let at: Vec<f64> = (0..28).map(|i| -3.9 + 0.3 * f64::from(i)).collect();
    let took: Vec<f64> = at.iter().map(|b| ratio(turn.t_one + b * beat, 1)).collect();
    let mut order: Vec<usize> = (0..at.len()).collect();
    order.sort_by(|&i, &j| took[j].total_cmp(&took[i]));
    let (mut top, mut top_at) = (0.0, 0.0);
    for &i in &order[..3] {
        let again = ratio(turn.t_one + at[i] * beat, 3);
        if again > top {
            (top, top_at) = (again, at[i]);
        }
    }
    let mut sorted = took.clone();
    sorted.sort_by(f64::total_cmp);
    // (the middle half: a frame the machine stumbled over counts for nothing)
    let mid = &sorted[sorted.len() / 4..sorted.len() * 3 / 4];
    let mean = mid.iter().sum::<f64>() / mid.len() as f64;
    (mean, top, format!("{}, {top_at:.1} beats from its hit", c.name))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use bf_picture::page::strike::{Act, Fx, Hit, MID, Strike, WHITE, up};

    use super::*;

    /// A show whose ordinary attack is drawn by `draw`, without the shared hits.
    fn show(draw: fn(&mut Fx, &Strike)) -> &'static Show {
        Box::leak(Box::new(Show {
            ordinary: Act::new(draw).hit(Hit::NONE),
            ..Show::STUB
        }))
    }

    /// What the check says of it.
    fn faults(draw: fn(&mut Fx, &Strike)) -> String {
        let found = check_show("CORNET", show(draw), None, 5, false).expect("its matches play");
        assert!(found.frames > 100, "{} frames", found.frames);
        found.faults.join("\n")
    }

    /// Something in the air where the shot is, all through the turn; on its hits, much more of it.
    fn sound(fx: &mut Fx, s: &Strike) {
        fx.star(up(s.me, MID), 1.0, WHITE, 0.05, s.seed);
        for b in s.blows.iter().filter(|b| b.landed()) {
            fx.star(up(b.at, MID), 2.0, WHITE, 0.05 + b.age, s.seed);
        }
    }

    #[test]
    fn a_show_that_holds_up_has_no_faults() {
        assert_eq!(faults(sound), "");
    }

    #[test]
    fn a_gap_in_the_wind_up_is_found() {
        let said = faults(|fx, s| {
            if !(-3.0..-2.0).contains(&s.b) {
                sound(fx, s);
            }
        });
        assert!(said.contains("nothing to see"), "{said}");
    }

    #[test]
    fn a_hit_nobody_draws_is_found() {
        let said = faults(|fx, s| fx.star(up(s.me, MID), 1.0, WHITE, 0.05, s.seed));
        assert!(said.contains("nothing happens on ball"), "{said}");
    }

    #[test]
    fn a_flash_of_the_whole_picture_is_found() {
        let step = |draw| {
            let mut cases = Vec::new();
            find("CORNET", show(draw), &ATTACKS, (true, 3), &mut cases).expect("its matches play");
            let c = cases.iter().find(|c| c.first).expect("a plain hit");
            let m = c.pic.record();
            steps(c, &m.turns[c.k], m.clock.bar / 4.0).0.by
        };
        let calm = step(sound);
        assert!(calm < STEP, "{calm}");
        let bright = step(|fx, s| {
            sound(fx, s);
            if (0.0..0.2).contains(&s.now) {
                fx.lit(up(s.me, 6.0), WHITE, 12.0, 60.0);
            }
        });
        assert!(bright > STEP, "{bright}");
    }

    #[test]
    fn an_attack_that_never_hits_is_gone_through_too() {
        // (TURNTABLES's REWIND only gives HP back)
        let rewind = Box::leak(Box::new(Show {
            low: Act::new(|fx, s| fx.star(up(s.me, MID), 1.0, WHITE, 0.05, s.seed)),
            ..Show::STUB
        }));
        let found = check_show("TURNTABLES", rewind, None, 30, true).expect("its matches play");
        assert!(found.step.is_some() && found.cost.is_some());
        assert!(
            !found.faults.iter().any(|f| f.contains("never came up")),
            "{:?}",
            found.faults
        );
    }

    #[test]
    fn a_show_that_is_not_the_same_twice_is_found() {
        static CALLS: AtomicU32 = AtomicU32::new(0);
        let said = faults(|fx, s| {
            sound(fx, s);
            let n = CALLS.fetch_add(1, Ordering::Relaxed);
            for b in s.blows.iter().filter(|b| b.landed()) {
                fx.star(up(b.at, MID), 1.0 + f64::from(n % 7) / 5.0, WHITE, 0.05, u64::from(n));
            }
        });
        assert!(said.contains("not the same"), "{said}");
    }
}
