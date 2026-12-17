//! Stage Dive's picture: a recorded [`Match`] drawn as the 61 s video, 360 x 640, a pure function of the frame
//! number (design section 6). The look ports the sketch kit `kit14.js`: the sunset festival stage ([`stage`]) drawn
//! with its [`pen`], the camera and the hit stop ([`camera`]), where every fighter stands ([`places`]), the fighters
//! moving ([`fighters`]), the floor's marks ([`floor`]), the powers striking in each fighter's own look ([`powers`],
//! drawn by [`shapes`] with [`fx`]) and each special form's picture ([`specials`]), the crowd's part ([`crowd`]),
//! the specials' LED wall and side banners ([`banner`]) and the art made outside the picture ([`sprites`]).
//!
//! A frame is laid in this order, the world through the camera first and the screen after: the static stage, the
//! LED wall's bars, its flashes and a special's name, the floor marks, the fighters with the walls among them, the
//! sticky charges and the strikes, the crowd, the crowd's hands, the fallen, the phones and the requester's sign, the
//! lights; then on the screen the special's side banner (and, from Task 16, the top bar, the beat dots and the
//! cards).

pub mod banner;
pub mod camera;
pub mod crowd;
pub mod fighters;
pub mod floor;
pub mod fx;
pub mod pen;
pub mod places;
pub mod powers;
pub mod shapes;
pub mod specials;
pub mod sprites;
pub mod stage;

use std::sync::Arc;

use bf_stagedive::record::Match;
use bf_stagedive::time::VIDEO;

pub use self::camera::{CamKey, cam_at, cam_plan, picture_time};
pub use self::sprites::{BallSprites, RequestArt};

use self::banner::Banners;
use self::crowd::Crowd;
use self::fighters::Fighters;
use self::floor::FloorMarks;
use self::pen::{Pen, View};
use self::places::Places;
use self::powers::Powers;
use self::stage::{Geo, Layers};
use crate::camera::V3;
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::ui::DrawLog;

/// What the picture needs beside the match, made outside it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiveArt {
    /// Each fighter's name as the video writes it, in the match's fighter order.
    pub names: Vec<String>,
    /// Each fighter's colour.
    pub colors: Vec<[u8; 3]>,
    /// Each side's ring colour.
    pub rings: Vec<[u8; 3]>,
    /// Each fighter's ball pictures.
    pub sprites: Vec<BallSprites>,
    /// The request's texts, if the fight was asked for.
    pub request: Option<RequestArt>,
    /// Frames a second: 30 or 60.
    pub fps: u32,
}

/// One Stage Dive video: the match, its art, and what is worked out from them once.
#[derive(Clone, Debug)]
pub struct DivePicture {
    m: Arc<Match>,
    art: DiveArt,
    geo: Geo,
    layers: Layers,
    cam: Vec<CamKey>,
    places: Places,
    fighters: Fighters,
    floor: FloorMarks,
    powers: Powers,
    crowd: Crowd,
    banners: Banners,
    /// Each fighter's colour and its side's ring colour, by fighter.
    colors: Vec<V3>,
    rings: Vec<V3>,
}

/// A colour as the shapes take it.
fn v3(c: [u8; 3]) -> V3 {
    c.map(f64::from)
}

/// The grey of a fighter or side without a colour.
const GREY: [u8; 3] = [200, 200, 210];

/// Fighter `f`'s colour and its side's ring colour.
fn colours(m: &Match, art: &DiveArt, f: usize) -> (V3, V3) {
    let side = m.fighters.get(f).map_or(0, |i| usize::from(i.side));
    (
        v3(art.colors.get(f).copied().unwrap_or(GREY)),
        v3(art.rings.get(side).copied().unwrap_or(GREY)),
    )
}

impl DivePicture {
    /// The video of the recorded match `m` with `art`.
    pub fn new(m: Arc<Match>, art: DiveArt) -> DivePicture {
        let geo = Geo::new(m.stage);
        let (colors, rings) = (0..m.fighters.len()).map(|f| colours(&m, &art, f)).unzip();
        let cam = cam_plan(&m);
        DivePicture {
            layers: Layers::new(&geo),
            places: Places::new(&m),
            fighters: Fighters::new(&m, &geo),
            floor: FloorMarks::new(&m, &geo),
            powers: Powers::new(&m, &geo),
            crowd: Crowd::new(&m, &geo),
            banners: Banners::new(&m, &geo, &cam),
            cam,
            colors,
            rings,
            geo,
            m,
            art,
        }
    }

    /// The number of frames: 61 s at the art's frame rate.
    pub fn nf(&self) -> usize {
        (VIDEO * f64::from(self.fps())).round() as usize
    }

    fn fps(&self) -> u32 {
        self.art.fps.max(1)
    }

    /// Frame `f`, 360 x 640; a number at or past [`DivePicture::nf`] gives the last frame.
    pub fn frame(&self, f: usize) -> Rgb8 {
        self.frame_logged(f).0
    }

    /// Frame `f` with its draw log: every label and panel box drawn on the screen, for the safe-zone check.
    pub fn frame_logged(&self, f: usize) -> (Rgb8, DrawLog) {
        let f = f.min(self.nf() - 1);
        let t = f as f64 / f64::from(self.fps());
        let tp = picture_time(&self.m, t);
        let (cx, cy, z) = cam_at(&self.cam, t);
        let view = View::frame(cx, cy, z);
        let beat = self.m.clock.bar / 4.0;
        let mut img: Rgb8 = Img::new(W, H, 3);
        let mut log = DrawLog::new();
        let (colors, rings, sprites) = (&self.colors, &self.rings, &self.art.sprites);
        // the world, through the camera
        stage::lay(&mut img, &self.layers.back, &view, 0.0);
        stage::led_bars(&mut Pen::light(&mut img, view), &self.geo, t, beat);
        {
            let mut pen = Pen::new(&mut img, view);
            self.floor.draw_bumps(&mut pen, t);
            self.banners.draw_led(&mut pen, t, colors, rings, sprites);
            self.floor.draw(&mut pen, tp, &self.fighters, colors, rings);
            let walls = self.floor.walls_at(tp);
            let heights: Vec<f64> = walls.iter().map(|w| w.0).collect();
            let draw_wall = |pen: &mut Pen, i: usize| self.floor.draw_wall(pen, walls[i].1, tp);
            self.fighters
                .draw(&mut pen, tp, colors, rings, sprites, &heights, &draw_wall);
            self.floor.draw_stickies(&mut pen, tp, &self.fighters, rings);
            self.powers.draw(&mut pen, tp, &self.fighters, colors, rings);
        }
        let lift = self.crowd.jump(tp);
        stage::lay(&mut img, &self.layers.crowd, &view, lift);
        {
            let mut pen = Pen::new(&mut img, view);
            self.crowd.draw(&mut pen, tp, colors, rings, sprites);
            self.crowd.draw_phones(&mut pen, tp, lift);
            if let Some(request) = &self.art.request {
                self.crowd.draw_sign(&mut pen, request, self.backs_right(request), lift);
            }
        }
        stage::lights(&mut Pen::light(&mut img, view), t, self.spot(t, tp));
        // the screen
        self.banners.draw_banner(&mut img, &mut log, t, rings);
        // (Task 16 draws the rest of the screen here: the top bar, the beat dots and the cards, into the log.)
        (img, log)
    }

    /// The cover: the line-up card, in the middle of bar 1.
    pub fn cover_frame(&self) -> Rgb8 {
        let f = (self.m.clock.bar / 2.0 * f64::from(self.fps())).round() as usize;
        self.frame(f)
    }

    /// Whether the request's sign is held up on the right: the fighter it backs stands on the right half.
    fn backs_right(&self, request: &RequestArt) -> bool {
        request
            .pick
            .and_then(|f| self.m.fighters.get(f))
            .is_some_and(|f| 2 * i32::from(f.start.c) >= i32::from(self.m.stage))
    }

    /// The follow spot: on the mover from its wind-up until the next one's, brighter until the one.
    fn spot(&self, t: f64, tp: f64) -> Option<((f64, f64), V3, f64)> {
        let beat = self.m.clock.bar / 4.0;
        let turn = self
            .m
            .turns
            .iter()
            .find(|turn| t >= turn.t_start - 2.0 * beat && t < turn.t_end - 2.0 * beat)?;
        let mover = turn.mover?;
        let s = self.places.at(mover, tp)?;
        let at = self.geo.ball_at(f64::from(s.c), f64::from(s.r));
        Some((at, self.rings[mover], if t < turn.t_one { 0.9 } else { 0.5 }))
    }
}

#[cfg(test)]
pub(super) mod tests {
    use self::super::pen::View;
    use super::*;
    use bf_stagedive::kit::Size;
    use bf_stagedive::lineup::{Formation, Kind};
    use bf_stagedive::play::{Setup, run};
    use bf_stagedive::power::What;
    use bf_stagedive::record::{FighterInfo, Floor, Out, TimedEvent, Turn, TurnPlay};
    use bf_stagedive::stage::Sq;
    use bf_stagedive::time::Clock;
    use bf_stagedive::world::MoveEnd;
    use std::sync::OnceLock;

    /// Recorded matches of every kind, head count and several bar counts, for the picture's tests.
    pub(crate) fn matches() -> &'static [Match] {
        static MATCHES: OnceLock<Vec<Match>> = OnceLock::new();
        MATCHES.get_or_init(|| {
            let line = |kind: Kind, sides: &[&[&str]], bars: u32, seed: u64| {
                let names: Vec<Vec<String>> = sides
                    .iter()
                    .map(|s| s.iter().map(|n| n.to_string()).collect())
                    .collect();
                let clock = Clock::of_tempo(f64::from(bars) * 240.0 / VIDEO);
                let setup = Setup::new(kind, &names, None, None, Formation::Line, clock, seed).unwrap();
                run(&setup, true)
            };
            let mut all = Vec::new();
            for seed in 0..3 {
                all.push(line(Kind::Duel, &[&["BASS TRUMPET"], &["TRUMPET"]], 24, seed));
                all.push(line(Kind::Squads, &[&["FLUTE"; 3], &["EUPHONIUM"; 3]], 30, seed));
                all.push(line(
                    Kind::Pairs,
                    &[&["FLUTE", "CLARINET"], &["TUBA", "TRUMPET"]],
                    37,
                    seed,
                ));
                all.push(line(Kind::FreeForAll, &[&["FLUTE"], &["TUBA"], &["TRUMPET"]], 44, seed));
                all.push(line(
                    Kind::FreeForAll,
                    &[&["FLUTE"], &["TUBA"], &["TRUMPET"], &["CELLO"], &["HARP"], &["VIOLA"]],
                    42,
                    seed,
                ));
            }
            all
        })
    }

    /// A recorded Free For All whose floor cracks and gives way, with fighters falling in.
    pub(crate) fn cracking() -> &'static Match {
        static MATCH: OnceLock<Match> = OnceLock::new();
        MATCH.get_or_init(|| {
            let names: Vec<Vec<String>> = ["TIMPANI", "MARIMBA", "SOUSAPHONE", "UKULELE"]
                .iter()
                .map(|n| vec![n.to_string()])
                .collect();
            let clock = Clock::of_tempo(42.0 * 240.0 / VIDEO);
            (0..200)
                .map(|seed| {
                    let setup = Setup::new(Kind::FreeForAll, &names, None, None, Formation::Line, clock, seed).unwrap();
                    run(&setup, true)
                })
                .find(|m| m.turns.iter().any(|t| t.outs.iter().any(|o| o.hole)))
                .expect("a seed where someone falls into a hole")
        })
    }

    /// Each of the 49 kits as a squad of 2 against two TUBAs (30 bars, the first seed where the kit's side plays its
    /// own power), in the kits' order.
    pub(crate) fn every_kit() -> &'static [Match] {
        static MATCHES: OnceLock<Vec<Match>> = OnceLock::new();
        MATCHES.get_or_init(|| {
            let clock = Clock::of_tempo(30.0 * 240.0 / VIDEO);
            bf_stagedive::kit::KITS
                .iter()
                .map(|k| {
                    let names = vec![vec![k.fighter.to_string(); 2], vec!["TUBA".to_string(); 2]];
                    // the first seed where the kit's side plays its own power at least once
                    (0..50)
                        .map(|seed| {
                            let setup =
                                Setup::new(Kind::Squads, &names, None, None, Formation::Line, clock, seed).unwrap();
                            run(&setup, true)
                        })
                        .find(|m| {
                            m.turns
                                .iter()
                                .any(|t| t.mover.is_some_and(|f| m.fighters[f].side == 0) && t.play == TurnPlay::Move)
                        })
                        .unwrap_or_else(|| panic!("{}: a seed where it plays its own power", k.fighter))
                })
                .collect()
        })
    }

    /// The clock of the hand-made matches: 30 bars.
    pub(crate) fn hand_clock() -> Clock {
        Clock::of_tempo(30.0 * 240.0 / VIDEO)
    }

    /// A hand-made turn `n` of side `side`, played by `mover` with its own power: `events` land on the one (an event
    /// that puts someone out is struck a beat before), and `outs` (who, by, over) dive in on it.
    pub(crate) fn hand_turn(
        n: u32,
        side: u8,
        mover: usize,
        events: Vec<What>,
        outs: &[(usize, usize, (i8, i8))],
    ) -> Turn {
        let clock = hand_clock();
        let (t_one, beat) = (clock.t_one(n), clock.bar / 4.0);
        let events = events
            .into_iter()
            .map(|what| {
                let out = matches!(&what, What::Moved(mv) | What::Thrown(mv) if matches!(mv.end, MoveEnd::Out { .. }));
                TimedEvent {
                    t: t_one,
                    t_strike: if out { t_one - beat } else { t_one },
                    what,
                }
            })
            .collect();
        Turn {
            n,
            round: 1,
            side,
            mover: Some(mover),
            t_start: clock.t_aim(n),
            t_one,
            t_end: clock.t_end(n),
            play: TurnPlay::Move,
            pops: Vec::new(),
            steps: Vec::new(),
            events,
            falls: Vec::new(),
            outs: outs
                .iter()
                .map(|&(who, by, (c, r))| Out {
                    t: t_one,
                    who,
                    by: Some(by),
                    over: Sq::new(c, r),
                    hole: false,
                    friendly: false,
                })
                .collect(),
            on_stage: Vec::new(),
            teetering: Vec::new(),
            floor: Floor::default(),
        }
    }

    /// A hand-made match of `kind` on a 5 x 5 stage: the `fighters` (name, side, start square) and the `turns`.
    pub(crate) fn hand_made(kind: Kind, fighters: &[(&str, u8, (i8, i8))], turns: Vec<Turn>) -> Match {
        Match {
            kind,
            stage: 5,
            seed: 0,
            clock: hand_clock(),
            fighters: fighters
                .iter()
                .map(|&(name, side, (c, r))| FighterInfo {
                    side,
                    name: name.to_string(),
                    size: Size::Medium,
                    start: Sq::new(c, r),
                })
                .collect(),
            order: (0..fighters.iter().map(|f| f.1 + 1).max().unwrap_or(0)).collect(),
            turns,
            unlocks: Vec::new(),
            rounds: Vec::new(),
            winner: None,
            ko_turn: None,
            t_ko: None,
        }
    }

    /// Ball pictures in colour `col` at every radius.
    fn sprites(col: [u8; 3]) -> BallSprites {
        BallSprites {
            by_radius: (BallSprites::MIN_R..=BallSprites::MAX_R)
                .map(|r| {
                    let n = 2 * r as usize;
                    let mut img = Img::new(n, n, 4);
                    for y in 0..n {
                        for x in 0..n {
                            let (dx, dy) = (x as f64 + 0.5 - r as f64, y as f64 + 0.5 - r as f64);
                            if dx * dx + dy * dy <= f64::from(r * r) {
                                // a darker left half, so a turn shows
                                let k = if dx < 0.0 { 0.7 } else { 1.0 };
                                let c = col.map(|v| (f64::from(v) * k) as u8);
                                img.px_mut(x, y).copy_from_slice(&[c[0], c[1], c[2], 255]);
                            }
                        }
                    }
                    img
                })
                .collect(),
        }
    }

    /// The art with ball pictures and a request.
    fn full_art(m: &Match, fps: u32) -> DiveArt {
        let mut a = art(m, fps);
        a.sprites = a.colors.iter().map(|&c| sprites(c)).collect();
        a.request = Some(RequestArt {
            handles: vec!["@stagediver_99".to_string()],
            comment: "push them all off".to_string(),
            pick: Some(0),
        });
        a
    }

    /// The frames worth looking at in `m` at 30 fps: around every turn's wind-up, strike, one and end, and
    /// every dive and catch.
    fn key_frames(m: &Match) -> Vec<usize> {
        let beat = m.clock.bar / 4.0;
        let mut ts: Vec<f64> = vec![0.0, 60.98];
        for turn in &m.turns {
            ts.extend([turn.t_start - beat, turn.t_start + 1.5 * beat, turn.t_one - beat / 2.0]);
            ts.extend([turn.t_one + 0.05, turn.t_one + beat / 2.0, turn.t_end - 0.05]);
            for o in &turn.outs {
                ts.extend([o.t - 0.2, o.t + 0.1, o.t + 0.8, o.t + 3.0, o.t + 6.0]);
            }
        }
        let mut fs: Vec<usize> = ts
            .iter()
            .filter(|t| (0.0..61.0).contains(*t))
            .map(|t| (t * 30.0) as usize)
            .collect();
        fs.sort();
        fs.dedup();
        fs
    }

    fn art(m: &Match, fps: u32) -> DiveArt {
        let n = m.fighters.len();
        DiveArt {
            names: m.fighters.iter().map(|f| f.name.clone()).collect(),
            colors: (0..n).map(|i| [60 + 30 * i as u8, 120, 200 - 20 * i as u8]).collect(),
            rings: vec![
                [255, 214, 60],
                [176, 98, 255],
                [80, 220, 120],
                [255, 90, 90],
                [90, 200, 255],
                [240, 240, 240],
            ],
            sprites: vec![BallSprites::default(); n],
            request: None,
            fps,
        }
    }

    #[test]
    fn frames_are_the_frame_number_alone() {
        fn send_sync<T: Send + Sync>() {}
        send_sync::<DivePicture>();
        let m = &matches()[1];
        let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
        assert_eq!(pic.nf(), 1830);
        let f = (m.turns[2].t_one * 30.0) as usize + 3;
        let a = pic.frame(f);
        assert_eq!((a.w, a.h, a.c), (360, 640, 3));
        assert_eq!(a, pic.frame(f), "the same frame twice");
        assert_eq!(pic.frame(5000), pic.frame(1829), "past the end: the last frame");
        assert_eq!(DivePicture::new(Arc::new(m.clone()), art(m, 60)).nf(), 3660);
        assert_eq!(pic.cover_frame(), pic.frame((m.clock.bar * 15.0).round() as usize));
    }

    #[test]
    fn the_stage_shows_and_the_balls_stand_on_it() {
        let m = &matches()[1];
        let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
        // at the line-up the camera shows the whole stage: a fighter's colour on its start square's ball
        let img = pic.frame(0);
        let start = m.fighters[0].start;
        let (x, y) = pic.geo.ball_at(f64::from(start.c), f64::from(start.r));
        let (got, want) = (img.px(x as usize, y as usize), art(m, 30).colors[0]);
        // only light falls on it
        assert!(
            (0..3).all(|k| got[k] >= want[k] && got[k] <= want[k].saturating_add(80)),
            "{got:?} for {want:?}"
        );
        // the sky is dark at the top and warm by the floor's side
        let top = img.px(180, 2);
        assert!(top[2] > top[0], "{top:?}");
    }

    #[test]
    fn every_fixture_draws_the_same_twice() {
        let all: Vec<&Match> = matches().iter().chain([cracking()]).collect();
        for (i, m) in all.into_iter().enumerate() {
            let a = DivePicture::new(Arc::new(m.clone()), full_art(m, 30));
            let b = DivePicture::new(Arc::new(m.clone()), full_art(m, 30));
            let plain = DivePicture::new(Arc::new(m.clone()), art(m, 30));
            for f in key_frames(m) {
                let (x, lx) = a.frame_logged(f);
                let (y, ly) = b.frame_logged(f);
                assert!(x == y && lx == ly, "match {i} frame {f}: the same frame twice");
                let _ = plain.frame(f);
            }
        }
    }

    #[test]
    fn every_fighter_draws() {
        let beat = |m: &Match| m.clock.bar / 4.0;
        for (k, m) in bf_stagedive::kit::KITS.iter().zip(every_kit()) {
            let name = k.fighter;
            // the kit's own side's first turns: its first move with its own power, its first special
            let own = |play: fn(&TurnPlay) -> bool| {
                m.turns
                    .iter()
                    .find(|t| t.mover.is_some_and(|f| m.fighters[f].side == 0) && play(&t.play))
            };
            let first = own(|p| matches!(p, TurnPlay::Move)).unwrap_or_else(|| panic!("{name}: no own move"));
            let mut ts = vec![first.t_start + 1.5 * beat(m)];
            ts.extend(first.steps.first().map(|s| s.0 - 0.05));
            for e in &first.events {
                ts.extend([e.t_strike - 0.2, e.t_strike + 0.05, e.t + 0.2]);
            }
            if let Some(sp) = own(|p| matches!(p, TurnPlay::Special { .. })) {
                ts.extend([sp.t_one - 0.4, sp.t_one + 0.05, sp.t_one + 0.3]);
            }
            let out = m.turns.iter().flat_map(|t| &t.outs).next();
            if let Some(o) = out {
                ts.extend([o.t - 0.2, o.t + 0.1, o.t + 1.5]);
            }
            let pic = DivePicture::new(Arc::new(m.clone()), full_art(m, 30));
            for t in ts.into_iter().filter(|t| (0.0..VIDEO).contains(t)) {
                let f = (t * 30.0) as usize;
                let (a, la) = pic.frame_logged(f);
                let (b, lb) = pic.frame_logged(f);
                assert!(a == b && la == lb, "{name} frame {f}: the same frame twice");
            }
        }
    }

    #[test]
    fn fallen_watch_from_their_stack() {
        let all: Vec<&Match> = matches().iter().chain([cracking()]).collect();
        let mut seen = 0;
        for (i, m) in all.into_iter().enumerate() {
            let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
            let crowd = &pic.crowd;
            assert_eq!(
                crowd.catches.len(),
                m.turns.iter().map(|t| t.outs.len()).sum::<usize>(),
                "match {i}: every out is caught"
            );
            for c in &crowd.catches {
                let side = m.fighters[c.who].side;
                let right = if m.kind == Kind::FreeForAll {
                    c.spot.0 > 180.0
                } else {
                    side == 1
                };
                let x = if right { 338.0 } else { 22.0 };
                assert_eq!(c.seat.0, x, "match {i}: fighter {} watches from its own stack", c.who);
                // some seconds on (the long way round the front rows takes four) it sits there, watching
                let t = c.t + 6.0;
                if t < c.end && t < VIDEO {
                    assert_eq!(crowd.place(c, t), Some((c.seat, false)), "match {i}: fighter {}", c.who);
                    // nobody shares its seat
                    let others = crowd
                        .catches
                        .iter()
                        .filter(|o| o.who != c.who && crowd.place(o, t).is_some_and(|p| p.0 == c.seat));
                    assert_eq!(others.count(), 0, "match {i}: seat {:?} at {t:.2}", c.seat);
                    seen += 1;
                }
            }
            // in the last frame (the whole stage, as the first) the fallen of the last round are on their seats
            let last = pic.nf() - 1;
            let img = pic.frame(last);
            let t = last as f64 / 30.0;
            for c in crowd.catches.iter().filter(|c| t >= c.t + 6.0 && t < c.end) {
                let got = img.px(c.seat.0 as usize, c.seat.1 as usize);
                let want = pic.art.colors[c.who];
                assert!(
                    (0..3).all(|k| got[k] >= want[k].saturating_sub(2) && got[k] <= want[k].saturating_add(90)),
                    "match {i}: fighter {} at its seat {:?}: {got:?} for {want:?}",
                    c.who,
                    c.seat
                );
            }
        }
        assert!(seen > 20, "{seen} fallen watched");
    }

    #[test]
    fn no_words_over_the_stage() {
        let mut words = 0;
        let all: Vec<&Match> = matches().iter().chain([cracking()]).collect();
        for (i, m) in all.into_iter().enumerate() {
            let pic = DivePicture::new(Arc::new(m.clone()), full_art(m, 30));
            for f in (0..pic.nf()).step_by(6) {
                let (_, log) = pic.frame_logged(f);
                let (cx, cy, z) = cam_at(&pic.cam, f as f64 / 30.0);
                let v = View::frame(cx, cy, z);
                let (x0, y0) = v.at((pic.geo.x0, pic.geo.y0));
                let (x1, y1) = v.at((pic.geo.x1(), pic.geo.front()));
                for b in &log.boxes {
                    words += 1;
                    let over =
                        f64::from(b.x1) > x0 && f64::from(b.x0) < x1 && f64::from(b.y1) > y0 && f64::from(b.y0) < y1;
                    assert!(
                        !over,
                        "match {i} frame {f}: {:?} over the floor {:?}",
                        b,
                        (x0, y0, x1, y1)
                    );
                }
            }
            // the requester's sign stands in the front rows, off the floor
            let (sx, sy) = pic.crowd.sign_spot("@stagediver_99", false);
            assert!(
                sy > pic.geo.front() && sx >= 0.0,
                "match {i}: the sign at {:?}",
                (sx, sy)
            );
        }
        assert!(words > 100, "{words} words drawn: the specials named their names");
    }
}
