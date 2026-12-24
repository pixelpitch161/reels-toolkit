//! The follow cam's tests: what must stay true of its pictures and of how it moves, measured over many whole matches
//! (every kit, one to four a side, the slowest tempo to the fastest). `cargo test ... page::camera -- --nocapture` prints
//! what it measured.

use bf_barfight::kit::KITS;
use bf_barfight::time::clock_at;
use bf_barfight::{Setup, run};
use bf_core::fightfile::BarSettings;

use super::*;
use crate::page::tests::name;

/// The middle of the free part of the screen, left of the buttons.
const CENTRE: (f64, f64) = (180.0, 334.0);

/// The matches the camera is measured on: every kit at least twice, one to four a side, at the slowest tempo a theme
/// has, the fastest and some between, on Bar Fight's own clock.
fn many() -> Vec<Match> {
    let n = KITS.len();
    let bpm = [118.0, 96.0, 172.0, 132.0, 150.0, 104.0, 140.0];
    let fight = |i: usize| {
        let kits = [&KITS[i % n], &KITS[(7 * i + 11 + i / n) % n]];
        let setup = Setup {
            names: kits.map(|kit| kit.fighter.to_string()),
            kits,
            bar: BarSettings {
                balls: (i % 4) as u8 + 1,
                ..BarSettings::DEFAULT
            },
            clock: clock_at(bpm[i % bpm.len()]),
            handicap: [1.0, 1.0],
            dmg_scale: 1.0,
            seed: 1000 + i as u64,
        };
        run(&setup, true)
    };
    (0..120).map(fight).collect()
}

/// Each frame of the match at 30 a second from `from` to `to`: its time and its view.
fn frames(keys: &[CamKey], from: f64, to: f64) -> impl Iterator<Item = (f64, View)> {
    let (a, b) = ((from * 30.0).ceil() as usize, (to * 30.0).floor() as usize);
    (a..=b).map(|f| f as f64 / 30.0).map(|t| (t, cam_at(keys, t)))
}

/// How far a ball `r` round at the page point (`x`, `y`) reaches out of the free part of the screen, in pixels.
fn out(view: View, [x, y, r]: Circle) -> f64 {
    let ((sx, sy), r) = (to_screen(view, x, y), r * view.2);
    [
        FREE[0] - (sx - r),
        sx - right_of(sy, r),
        FREE[1] - (sy - r),
        sy + r - FREE[3],
    ]
    .into_iter()
    .fold(0.0, f64::max)
}

/// How far the page point `p` is from the middle of the free part of the screen, in pixels.
fn off(view: View, p: [f64; 2]) -> f64 {
    let (x, y) = to_screen(view, p[0], p[1]);
    dmath::hypot(x - CENTRE.0, y - CENTRE.1)
}

/// The value a share `u` of the way up the sorted `v`.
fn part(v: &mut [f64], u: f64) -> f64 {
    assert!(!v.is_empty());
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * u).round() as usize]
}

/// The share of `v` that is at most `most`.
fn share(v: &[f64], most: f64) -> f64 {
    v.iter().filter(|&&x| x <= most).count() as f64 / v.len() as f64
}

/// What the camera made of some matches.
#[derive(Default)]
struct Seen {
    matches: usize,
    turns: usize,
    /// The balls' radius in every frame from the first aim to the K.O., on each aim, on each hit, on the K.O.
    all: Vec<f64>,
    aims: Vec<f64>,
    hits: Vec<f64>,
    kos: Vec<f64>,
    /// How far the picture moves from frame to frame while the match is on, and after the K.O.
    moves: Vec<f64>,
    after: Vec<f64>,
    /// How far from the middle of the free part a blow on one ball lands, and the K.O.
    off: Vec<f64>,
    ko_off: Vec<f64>,
    /// The turns that do not show whole what they are about, and how many start with their shooter hidden.
    cut: Vec<String>,
    hidden: usize,
    /// How much closer or farther one picture is than the one before, but the K.O.'s; and the K.O.'s.
    swing: Vec<f64>,
    ko_swing: Vec<f64>,
    /// How long the place of the last ball stays in the picture, in seconds.
    stay: Vec<f64>,
    /// The frames in which a shot's head flies, and those in which it is in the picture.
    flying: usize,
    seen: usize,
}

impl Seen {
    /// Looks at the match `m`.
    fn look(&mut self, m: &Match) {
        let (keys, framed) = framed_plan(m);
        self.matches += 1;
        let first = m.turns.first().map_or(0.0, |turn| turn.t_aim);
        let end = m.t_ko.unwrap_or(m.turns.last().map_or(0.0, |turn| turn.t_end));
        self.all.extend(frames(&keys, first, end).map(|(_, v)| BALL_R * v.2));
        let views: Vec<(f64, View)> = frames(&keys, 0.0, 60.9).collect();
        for w in views.windows(2) {
            let by = way_px(w[0].1, w[1].1);
            if w[1].0 <= end {
                &mut self.moves
            } else {
                &mut self.after
            }
            .push(by);
        }
        let ball = |t: f64, b: usize, r: f64| {
            let [x, y] = m.place(b, t);
            [x, y, r]
        };
        let mut last: Option<f64> = None;
        for f in &framed {
            let turn = &m.turns[f.turn];
            self.turns += 1;
            let (aim, hit) = (cam_at(&keys, f.aim), cam_at(&keys, f.hit));
            self.aims.push(BALL_R * aim.2);
            self.hits.push(BALL_R * hit.2);
            let ko = m.t_ko.is_some_and(|t| t >= turn.t_one && t < turn.t_end);
            let by = |a: f64, b: f64| (a / b).max(b / a);
            self.swing.extend(last.map(|last| by(last, aim.2)));
            if ko { &mut self.ko_swing } else { &mut self.swing }.push(by(aim.2, hit.2));
            last = Some(hit.2);
            // the shooter and the ring round its target as it aims, every ball it strikes as it strikes
            let on = struck(blows(turn));
            let me = ball(turn.t_one, turn.ball.expect("a shooter"), BALL_R);
            let mut whole = vec![(aim, me, "its shooter")];
            if Filmed::of(&turn.play) != Filmed::Home {
                whole.extend(ring(m, turn).map(|ring| (aim, ring, "its ring")));
            }
            if !ko {
                whole.extend(
                    on.iter()
                        .map(|&b| (hit, ball(turn.t_one, b, BALL_R), "a ball it strikes")),
                );
            }
            let far = whole
                .iter()
                .map(|&(view, c, what)| (out(view, c), what))
                .max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((far, what)) = far.filter(|&(far, _)| far > 1.0) {
                let (n, play) = (turn.n, &turn.play);
                self.cut
                    .push(format!("{}: turn {n} ({play:?}) shows {what} {far:.0} px out", name(m)));
            }
            // (an attack with a second act shares its picture with that)
            if let ([one], false, None) = (&on[..], ko, acts::of(m, f.turn)) {
                self.off.push(off(hit, m.place(*one, turn.t_one)));
            }
            let start = cam_at(&keys, turn.t_aim);
            let (x, y) = to_screen(start, me[0], me[1]);
            self.hidden += usize::from(!clear(x, y, BALL_R * start.2 - 6.0));
            // the head of a shot that hits
            if let Some(trace) = turn.traces.first().filter(|tr| !tr.contacts.is_empty()) {
                for (t, view) in frames(&keys, turn.t_aim, turn.t_one) {
                    if let Some([x, y]) = shot_pos(trace, turn.t_one, m.clock.bar, t) {
                        let (x, y) = to_screen(view, x, y);
                        self.flying += 1;
                        self.seen += usize::from((SEEN[0]..=SEEN[2]).contains(&x) && (SEEN[1]..=SEEN[3]).contains(&y));
                    }
                }
            }
        }
        if let Some(Ko { t, last, .. }) = ko(m) {
            // (the picture of the K.O. once it is there: after a blow on the last ball but one the camera may come in on
            // the last one's empty place only under K.O.!, within three beats)
            let at = m.place(last, t);
            let seen = frames(&keys, t, t + 6.0 / 8.0 * m.clock.bar + 0.05);
            let (size, far) = seen.fold((0.0, f64::INFINITY), |(size, far): (f64, f64), (_, v)| {
                (size.max(BALL_R * v.2), far.min(off(v, at)))
            });
            self.kos.push(size);
            self.ko_off.push(far);
            let gone = (frames(&keys, t, 60.9)).find(|&(_, v)| {
                let (x, y) = to_screen(v, at[0], at[1]);
                !(0.0..=W as f64).contains(&x) || !(0.0..=H as f64).contains(&y)
            });
            self.stay.extend(gone.map(|(gone, _)| gone - t));
        }
    }

    /// What it saw, in words.
    fn told(&mut self, what: &str) -> String {
        let row = |label: &str, v: &mut [f64], dec: usize| {
            let [least, low, mid, high, most] = [0.0, 0.1, 0.5, 0.9, 1.0].map(|u| part(v, u));
            format!("  {label:44} {least:6.dec$} {low:6.dec$} {mid:6.dec$} {high:6.dec$} {most:6.dec$}\n")
        };
        let mut s = format!("{what}: {} matches, {} turns\n", self.matches, self.turns);
        s += &format!(
            "  {:44} {:>6} {:>6} {:>6} {:>6} {:>6}\n",
            "", "least", "10%", "median", "90%", "most"
        );
        s += &row("ball radius, every frame of the match, px", &mut self.all, 1);
        s += &row("ball radius at the aim", &mut self.aims, 1);
        s += &row("ball radius on the hit", &mut self.hits, 1);
        s += &row("ball radius at the K.O.", &mut self.kos, 1);
        s += &row("a blow on one ball, from the middle, px", &mut self.off, 1);
        s += &row("the K.O., from the middle", &mut self.ko_off, 1);
        s += &row("the last place in the picture, s", &mut self.stay, 2);
        s += &row("zoom from picture to picture", &mut self.swing, 2);
        s += &row("... to the K.O.", &mut self.ko_swing, 2);
        s += &row("the picture's move, px a frame", &mut self.moves, 1);
        s += &row("... after the K.O.", &mut self.after, 1);
        s += &format!(
            "  at most 8.5 px a frame {:.2}%; dead still {:.1}%; shows all it is about {:.2}%; shooter hidden as its turn starts \
             {:.1}%; a shot's head in the picture {:.2}%\n",
            100.0 * share(&self.moves, 8.5),
            100.0 * share(&self.moves, 1e-9),
            100.0 * (1.0 - self.cut.len() as f64 / self.turns as f64),
            100.0 * self.hidden as f64 / self.turns as f64,
            100.0 * self.seen as f64 / self.flying as f64,
        );
        s
    }
}

/// The review's numbers for the camera (its report r08, 3.11): the balls are big, bigger on a blow, biggest at the K.O.;
/// what a turn is about is whole in the free part of the screen and its blow lands in the middle of it; nothing whips and
/// nothing lunges.
#[test]
fn the_pictures_hold_what_they_must() {
    let matches = many();
    for balls in 1..=4 {
        let mut some = Seen::default();
        matches
            .iter()
            .filter(|m| m.settings.balls == balls)
            .for_each(|m| some.look(m));
        println!("{}", some.told(&format!("{balls} a side")));
    }
    let mut all = Seen::default();
    matches.iter().for_each(|m| all.look(m));
    println!("{}", all.told("all"));
    println!("{}", all.cut.join("\n"));
    let turns = all.turns as f64;
    assert!(part(&mut all.all, 0.0) >= 16.0, "a ball is too small");
    assert!(part(&mut all.hits, 0.5) >= 26.0, "the blows are too far off");
    assert!(part(&mut all.kos, 0.0) >= 35.0, "a K.O. is too far off");
    assert!(all.cut.len() as f64 <= 0.01 * turns, "turns are cut: {:#?}", all.cut);
    assert!(part(&mut all.off, 1.0) <= 65.0, "a blow lands off the middle");
    assert!(part(&mut all.ko_off, 1.0) <= 30.0, "a K.O. is off the middle");
    assert!(share(&all.moves, 8.5) >= 0.98, "the camera hurries");
    assert!(
        all.hidden as f64 <= turns / 8.0,
        "too many turns start with their shooter hidden"
    );
    assert!(part(&mut all.swing, 1.0) <= 1.75, "the camera lunges");
    assert!(
        all.seen as f64 >= 0.98 * all.flying as f64,
        "the camera loses the shots"
    );
}

/// The camera never cuts, never moves off the music's grid and never moves with the beat: every glide starts and ends on
/// an eighth, but the punch, a sixteenth long on a blow; between the glides the picture creeps in and does nothing else.
#[test]
fn it_glides_on_the_grid_and_never_whips() {
    for m in many() {
        let (keys, eighth) = (cam_plan(&m), m.clock.bar / 8.0);
        let on_grid = |t: f64| (t / eighth - (t / eighth).round()).abs() < 1e-6;
        for w in keys.windows(2) {
            let (a, b) = (w[0], w[1]);
            let what = || format!("{}: {a:?} to {b:?}", name(&m));
            assert!(b.t > a.t, "{} takes no time", what());
            if b.even {
                let by = way_px(a.view(), b.view()) / ((b.t - a.t) * 30.0);
                assert!(b.z >= a.z && by < 0.6, "{} is no creep: {by:.2} px a frame", what());
            } else if a.view() != b.view() {
                let punch = (b.t - a.t - eighth / 2.0).abs() < 1e-6 && b.z > a.z;
                assert!(on_grid(a.t) && (on_grid(b.t) || punch), "{} is off the grid", what());
            }
        }
        for w in frames(&keys, 0.0, 60.99).collect::<Vec<_>>().windows(2) {
            let by = way_px(w[0].1, w[1].1);
            assert!(by < 30.0, "{}: {by:.0} px in the frame at {}", name(&m), w[1].0);
        }
    }
}

/// How many pixels of a ball's rim may be out of the free part of the screen as a blow lands on it: a ball in the page's
/// corner cannot come farther in.
const A_HAIR: f64 = 6.0;

/// The camera goes along with a ball that a blow knocks to another place: soon after it has come to rest there it is whole in
/// the free part of the screen, but where its attack's second act has the picture.
#[test]
fn the_camera_goes_along_with_a_knocked_ball() {
    let (mut lost, mut all) = (Vec::new(), 0);
    for m in many() {
        let (keys, beat) = (cam_plan(&m), m.clock.bar / 4.0);
        for (k, turn) in m.turns.iter().enumerate().filter(|&(k, _)| acts::of(&m, k).is_none()) {
            let last = turn.knocks.last().filter(|n| n.t >= turn.t_one);
            if let Some(n) = last.filter(|n| n.t + 1.5 * beat < turn.t_end) {
                all += 1;
                let far = out(cam_at(&keys, n.t + 1.5 * beat), [n.x, n.y, BALL_R]);
                if far > A_HAIR {
                    let slot = (n.t - turn.t_one) / beat * 2.0;
                    lost.push(format!(
                        "{}, turn {k}, knocked on the eighth {slot:.0}: {far:.0} px out",
                        name(&m)
                    ));
                }
            }
        }
    }
    assert!(
        all > 20 && lost.is_empty(),
        "{} of {all} are lost:\n{}",
        lost.len(),
        lost.join("\n")
    );
}

/// No blow lands where nobody sees it: every ball a hit lands on is whole in the free part of the screen as it lands and
/// for an eighth after it (or until the K.O.), whichever turn's shot it was and however late in its turn.
#[test]
fn no_blow_lands_out_of_sight() {
    let mut lost = Vec::new();
    let mut blows = 0;
    for m in many() {
        let keys = cam_plan(&m);
        for turn in &m.turns {
            for h in &turn.hits {
                blows += 1;
                let [x, y] = m.place(h.ball, h.t);
                let ball = [x, y, BALL_R];
                let until = m.t_ko.unwrap_or(f64::INFINITY);
                let far = [0.0, 0.5, 1.0].map(|k| out(cam_at(&keys, (h.t + k * m.clock.bar / 8.0).min(until)), ball));
                let far = far.into_iter().fold(0.0, f64::max);
                if far > A_HAIR {
                    let ko = m.t_ko.map_or(f64::INFINITY, |ko| (ko - h.t) / m.clock.bar * 8.0);
                    lost.push(format!(
                        "{} ({} a side, {} bars): turn {} ({:?}), the blow at {:.2} ({:?}, {:.1} eighths after its one, the K.O. {ko:.1} after it) is {far:.0} px out",
                        name(&m),
                        m.settings.balls,
                        m.clock.bars,
                        turn.n,
                        turn.play,
                        h.t,
                        h.kind,
                        (h.t - turn.t_one) / m.clock.bar * 8.0,
                    ));
                }
            }
        }
    }
    println!("{} of {blows} blows out of sight\n{}", lost.len(), lost.join("\n"));
    assert!(lost.is_empty(), "{} of {blows} blows land out of sight", lost.len());
}

/// How much of its time each row of [`acts::ACTS`] is seen in at the least, in their order: what the plan reaches today, less
/// a little. The camera leaves an eighth after the last blow and takes one to two and a half beats, so CATHEDRAL is there
/// for its end only in half its turns, and SLINGSHOT, whose second blow comes late, in hardly any. A better plan raises
/// these; nothing lowers them.
const SEEN: [f64; 5] = [0.95, 0.4, 0.75, 0.0, 0.7];

/// Every attack that wants more of the camera than its blow gets it: in real matches, one to four a side, what its row of
/// [`acts::ACTS`] names is in the picture over the beats it names, from the frame the camera can be there on ([`SEEN`]).
#[test]
fn every_second_act_is_seen() {
    let (mut told, mut good) = (Vec::new(), true);
    for (i, act) in acts::ACTS.iter().enumerate() {
        let me = KITS.iter().find(|kit| kit.fighter == act.fighter).expect("a fighter");
        let (mut turns, mut seen, mut all) = (0, 0, 0);
        for n in 0..40 {
            let foe = &KITS[(7 * n + 3 * i + 5) % KITS.len()];
            let setup = Setup {
                names: [me, foe].map(|kit| kit.fighter.to_string()),
                kits: [me, foe],
                bar: BarSettings {
                    balls: (n % 4) as u8 + 1,
                    ..BarSettings::DEFAULT
                },
                clock: clock_at([118.0, 96.0, 172.0, 140.0][n / 4 % 4]),
                handicap: [1.0, 1.0],
                dmg_scale: 1.0,
                seed: 500 + n as u64,
            };
            if foe.fighter == me.fighter || turns >= 12 {
                continue;
            }
            let m = run(&setup, true);
            let (keys, beat) = (cam_plan(&m), m.clock.bar / 4.0);
            for (k, turn) in m.turns.iter().enumerate() {
                if acts::of(&m, k) != Some(act) {
                    continue;
                }
                turns += 1;
                let [bx, by] = m.place(turn.ball.expect("a shooter"), turn.t_one);
                let blow = blows(turn).map(|h| h.t).fold(turn.t_one, f64::max);
                for (t, view) in frames(&keys, turn.t_one + act.from * beat, turn.t_one + act.to * beat) {
                    let there = match act.round([bx, by]) {
                        Some([x, y, r]) => {
                            let (x, y) = to_screen(view, x, y);
                            clear(x, y, r * view.2)
                        }
                        None => to_screen(view, bx, PAGE_H).1 <= FREE[3] + 14.0,
                    };
                    // (a blow in that time has the picture first, and the camera needs a beat to come)
                    let free = t < turn.t_one || act.from < 1.0 || t > blow + 1.5 * beat;
                    all += usize::from(free);
                    seen += usize::from(free && there);
                }
            }
        }
        good &= turns >= 3 && seen as f64 >= SEEN[i] * all as f64;
        told.push(format!("{act:?}: {turns} turns, {seen} of {all} frames"));
    }
    println!("{}", told.join("\n"));
    assert!(good, "a second act nobody sees:\n{}", told.join("\n"));
}
