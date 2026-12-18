//! Stage Dive's picture: a recorded [`Match`] drawn as the 61 s video, 360 x 640, a pure function of the frame
//! number (design section 6). The look ports the sketch kit `kit14.js`: the sunset festival stage ([`stage`]) drawn
//! with its [`pen`], the camera and the hit stop ([`camera`]), where every fighter stands ([`places`]), the fighters
//! moving ([`fighters`]), the floor's marks ([`floor`]), the powers striking in each fighter's own look ([`powers`],
//! drawn by [`shapes`] with [`fx`]) and each special form's picture ([`specials`]), the crowd's part ([`crowd`]),
//! the specials' LED wall and side banners ([`banner`]) and the art made outside the picture ([`sprites`]).
//!
//! A frame is laid in this order, the world through the camera first and the screen after: the static stage, the
//! LED wall's bars, its flashes and a special's takeover, the floor marks, the fighters with the walls among them, the
//! sticky charges and the strikes, the crowd, the crowd's hands, the fallen, the phones and the requester's sign, the
//! lights; then on the screen the LED wall's words, the special's side banner, the top bar with its beat dots
//! ([`hud`]), and the cards ([`cards`]: the round card, the team photo, the line-up card with the fighters flying off
//! it and back). The K.O.'s gold LED wall is drawn in the world, after the specials' takeovers; the wall's words (a
//! special's name, the K.O., the winners) stand on the screen over the world, in the part of the wall the frame shows
//! below the top bar, and are logged.

pub mod banner;
pub mod camera;
pub mod cards;
pub mod crowd;
pub mod fighters;
pub mod floor;
pub mod fx;
pub mod hud;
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
use self::cards::Cards;
use self::crowd::Crowd;
use self::fighters::Fighters;
use self::floor::FloorMarks;
use self::hud::{Paint, TopBar};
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
    top_bar: TopBar,
    cards: Cards,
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
        let (colors, rings): (Vec<V3>, Vec<V3>) = (0..m.fighters.len()).map(|f| colours(&m, &art, f)).unzip();
        let cam = cam_plan(&m);
        let mut cards = Cards::new(&m, &geo, &art.names, &colors, art.request.as_ref());
        let mut fighters = Fighters::new(&m, &geo);
        let (from, until) = cards.on_stage();
        fighters.show_between(from, until);
        let top_bar = TopBar::new(&m, &art.names);
        let places = Places::new(&m);
        cards.plan_flights(&cam, &fighters, &places);
        let banners = Banners::new(&m, &geo, &cam, &fighters);
        DivePicture {
            layers: Layers::new(&geo),
            places,
            top_bar,
            cards,
            fighters,
            floor: FloorMarks::new(&m, &geo),
            powers: Powers::new(&m, &geo),
            crowd: Crowd::new(&m, &geo),
            banners,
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
            self.cards.draw_ko_wall(&mut pen, t);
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
        // the screen: the LED wall's words over the world, the side banner, the bar, the cards
        self.banners.draw_led_words(&mut img, &mut log, &view, t);
        self.cards.draw_ko_words(&mut img, &mut log, &view, t);
        self.banners.draw_banner(&mut img, &mut log, t, rings);
        let paint = Paint { colors, rings, sprites };
        self.top_bar.draw(&mut img, &mut log, t, &self.places, &paint);
        self.cards
            .draw(&mut img, &mut log, t, &view, &self.fighters, &self.places, &paint);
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
        // as turn 1 starts the fighters have landed from the line-up card: a fighter's colour on its start square's ball
        let f = (m.clock.bar * 30.0).ceil() as usize + 1;
        let img = pic.frame(f);
        let start = m.fighters[0].start;
        let (cx, cy, z) = cam_at(&pic.cam, f as f64 / 30.0);
        let (x, y) = View::frame(cx, cy, z).at(pic.geo.ball_at(f64::from(start.c), f64::from(start.r)));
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
            // the fallen leave over the last bar (Ruling 43)
            let last_bar = pic.cards.on_stage().1;
            for c in &crowd.catches {
                let side = m.fighters[c.who].side;
                let right = if m.kind == Kind::FreeForAll {
                    c.spot.0 > 180.0
                } else {
                    side == 1
                };
                assert_eq!(
                    c.seat.0 > 180.0,
                    right,
                    "match {i}: fighter {} watches from its own stack",
                    c.who
                );
                // some seconds on (the long way round the front rows takes four) it sits there, watching
                let t = c.t + 6.0;
                if t < c.end && t < last_bar {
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
            // in the last frame, as in the first, nobody is in the crowd (crowd.rs checks that they are drawn at
            // their seats until then)
            let t = (pic.nf() - 1) as f64 / 30.0;
            assert!(
                crowd.catches.iter().all(|c| crowd.place(c, t).is_none()),
                "match {i}: the fallen have left by the last frame"
            );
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
                // the play's words (the specials' banners); the screen's bar and cards stand on their own plates
                for b in log.boxes.iter().filter(|b| b.kind == crate::ui::Kind::Caption) {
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

    /// The frame at `t` seconds of `pic` at 30 fps, with its log.
    fn at(pic: &DivePicture, t: f64) -> (Rgb8, DrawLog) {
        pic.frame_logged((t * 30.0).round() as usize)
    }

    fn infos(log: &DrawLog) -> Vec<&str> {
        log.boxes.iter().map(|b| b.info.as_str()).collect()
    }

    #[test]
    fn words_inside_safe_area() {
        let all: Vec<&Match> = matches().iter().chain([cracking()]).collect();
        let mut words = 0;
        for (i, m) in all.into_iter().enumerate() {
            let pic = DivePicture::new(Arc::new(m.clone()), full_art(m, 30));
            let mut t = 0.0;
            while t < VIDEO {
                let (_, log) = at(&pic, t);
                for b in &log.boxes {
                    words += 1;
                    assert_eq!(
                        crate::config::safe_overshoot(b.x0, b.y0, b.x1, b.y1),
                        0,
                        "match {i} at {t:.2}: {b:?} outside the safe zone"
                    );
                }
                t += 0.25;
            }
        }
        assert!(words > 10_000, "{words} words checked");
    }

    #[test]
    fn cover_frame_is_the_line_up() {
        for (i, m) in matches().iter().enumerate() {
            let pic = DivePicture::new(Arc::new(m.clone()), full_art(m, 30));
            let f = (m.clock.bar / 2.0 * 30.0).round() as usize;
            assert_eq!(pic.cover_frame(), pic.frame(f));
            let (img, log) = pic.frame_logged(f);
            let words = infos(&log);
            assert!(words.contains(&"STAGE DIVE"), "match {i}: {words:?}");
            assert!(
                words.contains(&"push them all off"),
                "match {i}: the pinned comment, {words:?}"
            );
            if m.kind == Kind::FreeForAll {
                for name in &pic.art.names {
                    assert!(
                        words.iter().any(|w| w.ends_with(name.as_str())),
                        "match {i}: {name} on the card"
                    );
                }
            } else {
                assert!(words.contains(&"VS"), "match {i}: {words:?}");
                for s in 0..2 {
                    let name = hud::side_name(m, &pic.art.names, s);
                    assert!(words.contains(&name.as_str()), "match {i}: {name} on the card");
                }
            }
            // everyone is on the card, nobody on the stage yet: the card's dark between the columns
            let p = img.px(40, 216);
            assert!(p.iter().all(|&v| v < 60), "match {i}: the card at (40, 216) is {p:?}");
        }
    }

    #[test]
    fn ffa_card_shows_the_order() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate().filter(|(_, m)| m.kind == Kind::FreeForAll) {
            let pic = DivePicture::new(Arc::new(m.clone()), full_art(m, 30));
            let (_, log) = pic.frame_logged(pic.nf() / 1000);
            let rows: Vec<&crate::ui::Noted> = log
                .boxes
                .iter()
                .filter(|b| f64::from(b.y0) > banner::TOP_BAR)
                .filter(|b| b.info.split_once(' ').is_some_and(|(n, _)| n.parse::<usize>().is_ok()))
                .collect();
            let want: Vec<String> = m
                .order
                .iter()
                .enumerate()
                .map(|(k, &s)| {
                    let f = m.fighters.iter().position(|f| f.side == s).unwrap();
                    format!("{} {}", k + 1, pic.art.names[f])
                })
                .collect();
            let got: Vec<String> = rows.iter().map(|b| b.info.clone()).collect();
            assert_eq!(got, want, "match {i}: the card lists the drawn turn order");
            assert!(rows.windows(2).all(|w| w[0].y0 < w[1].y0), "match {i}: top to bottom");
            let card_vs = log
                .boxes
                .iter()
                .any(|b| b.info == "VS" && f64::from(b.y0) > banner::TOP_BAR);
            assert!(!card_vs, "match {i}: no VS and coin on a Free For All's card");
            seen += 1;
        }
        assert_eq!(seen, 6);
    }

    #[test]
    fn ko_wall_is_gold() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let Some(k) = m.t_ko else { continue };
            let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
            // a moment after the landing's flash, and again once the winners are named
            let last = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
            // (until the last bar, when it fades under the line-up card)
            for t in [k + 0.4, cards_close(m) + 0.5].into_iter().filter(|&t| t < last) {
                let f = (t * 30.0).round() as usize;
                let (_, log) = pic.frame_logged(f);
                // the wall carries the K.O.; the bar has none of its own (N4, N5)
                assert!(
                    log.boxes
                        .iter()
                        .all(|b| b.info != "K.O." || f64::from(b.y0) >= banner::TOP_BAR),
                    "match {i}: a K.O. on the bar at {t:.2}"
                );
                // the wall as the camera sees it, on a black frame: its left end (clear of its words) is gold
                let (cx, cy, z) = cam_at(&pic.cam, f as f64 / 30.0);
                let v = View::frame(cx, cy, z);
                let mut img: Rgb8 = Img::new(W, H, 3);
                pic.cards.draw_ko_wall(&mut Pen::new(&mut img, v), f as f64 / 30.0);
                let (x0, y0) = v.at((50.0, stage::LED_TOP + 2.0));
                let (x1, y1) = v.at((88.0, pic.geo.led_bottom() - 2.0));
                let (x0, x1) = (x0.max(0.0) as usize, x1.min(359.0) as usize);
                let (y0, y1) = (y0.max(0.0) as usize, y1.min(639.0) as usize);
                let (mut gold, mut all) = (0, 0);
                for y in (y0..y1).step_by(2) {
                    for x in (x0..x1).step_by(2) {
                        let p = img.px(x, y);
                        all += 1;
                        // the gold (255, 214, 96), with the wall's rays and its beat on it
                        let near = |v: u8, c: u8| v.abs_diff(c) <= 40;
                        gold += usize::from(near(p[0], 240) && near(p[1], 205) && near(p[2], 110));
                    }
                }
                if all == 0 {
                    // the close-up leaves that end off the frame
                    continue;
                }
                assert!(gold * 10 >= all * 9, "match {i} at {t:.2}: {gold} of {all} gold");
                seen += 1;
            }
        }
        assert!(seen >= 10, "{seen} K.O. walls seen");
    }

    /// Ruling 47: no frame of a side banner covers the floor, a catch or a live fighter (the ribbon's whole box
    /// against the floor's box and every ball with its ring, through the frame's camera), on the fixtures and the
    /// three still files' matches.
    #[test]
    fn banners_keep_off_the_floor_catches_and_fighters() {
        let mut frames = 0;
        for (i, m) in matches().iter().chain([cracking()]).chain(&still_matches()).enumerate() {
            let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
            for f in 0..pic.nf() {
                let t = f as f64 / 30.0;
                let Some((x0, y0, x1, y1)) = pic.banners.ribbon_at(t) else {
                    continue;
                };
                frames += 1;
                let tp = picture_time(m, t);
                let (cx, cy, z) = cam_at(&pic.cam, t);
                let v = View::frame(cx, cy, z);
                let floor_top = v.at((pic.geo.x0, pic.geo.y0)).1;
                assert!(y1 <= floor_top, "match {i} at {t:.2}: the ribbon over the floor");
                let clear = |c: (f64, f64), r: f64| {
                    let (sx, sy) = v.at(c);
                    let ring = r * banner::BALL_OUT * z;
                    sx + ring <= x0 || sx - ring >= x1 || sy + ring <= y0 || sy - ring >= y1
                };
                for who in 0..m.fighters.len() {
                    if let Some((c, r)) = pic.fighters.ball(who, tp) {
                        assert!(
                            clear(c, r),
                            "match {i} at {t:.2}: the ribbon {:?} over fighter {who} at {:?} r {r:.1} (z {z:.2})",
                            (x0, y0, x1, y1),
                            v.at(c)
                        );
                    }
                }
                for c in &pic.crowd.catches {
                    if let Some((at, _)) = pic.crowd.place(c, tp) {
                        assert!(
                            clear(at, pic.geo.ball_r()),
                            "match {i} at {t:.2}: the ribbon over fighter {}'s catch",
                            c.who
                        );
                    }
                }
            }
        }
        eprintln!("banner frames checked: {frames}");
        assert!(frames > 1000, "{frames} banner frames");
    }

    /// Ruling 40 and 41 at the K.O.: the wall's K.O. and then the winners' whole name stand in the part of the wall
    /// the frame shows below the top bar, inside the safe zone, filed whenever at least 30 pixels of the wall show;
    /// the bar has no K.O. of its own; no side banner from the K.O. on.
    #[test]
    fn ko_words_stand_in_the_wall_below_the_bar() {
        let mut seen = 0;
        // the words' heights on the wall, K.O. and the winners' name apart
        let (mut ko_h, mut win_h): (Vec<i32>, Vec<i32>) = (Vec::new(), Vec::new());
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let (Some(k), Some(_)) = (m.t_ko, m.winner) else {
                continue;
            };
            let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
            let last = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
            let mut f = (k * 30.0).ceil() as usize;
            while (f as f64) / 30.0 < last {
                let t = f as f64 / 30.0;
                let (_, log) = pic.frame_logged(f);
                f += 3;
                assert!(
                    log.boxes.iter().all(|b| b.kind != crate::ui::Kind::Caption),
                    "match {i} at {t:.2}: a side banner after the K.O."
                );
                assert!(
                    log.boxes
                        .iter()
                        .all(|b| b.info != "K.O." || f64::from(b.y0) >= banner::TOP_BAR),
                    "match {i} at {t:.2}: a K.O. on the bar"
                );
                let text = pic.cards.wall_text(t).to_string();
                // the wall's words, drawn alone through the frame's camera
                let (cx, cy, z) = cam_at(&pic.cam, t);
                let v = View::frame(cx, cy, z);
                let mut wall_log = DrawLog::new();
                let mut img: Rgb8 = Img::new(W, H, 3);
                pic.cards.draw_ko_words(&mut img, &mut wall_log, &v, t);
                let wall: Vec<&crate::ui::Noted> = wall_log.boxes.iter().collect();
                assert!(
                    wall.iter().all(|b| b.info == text),
                    "match {i} at {t:.2}: {:?}",
                    infos(&wall_log)
                );
                for b in &wall {
                    assert!(log.boxes.contains(b), "match {i} at {t:.2}: the frame files {b:?}");
                }
                let (x0, y0, x1, y1) = banner::wall_window(&pic.geo, &v, banner::TOP_BAR);
                if y1 - y0 >= 30.0 && x1 - x0 >= 200.0 {
                    assert_eq!(
                        wall.len(),
                        1,
                        "match {i} at {t:.2}: {text} on the wall, {:?}",
                        infos(&log)
                    );
                }
                for b in &wall {
                    seen += 1;
                    if b.info == "K.O." {
                        ko_h.push(b.y1 - b.y0);
                    } else {
                        win_h.push(b.y1 - b.y0);
                    }
                    assert!(
                        f64::from(b.x0) >= x0
                            && f64::from(b.x1) <= x1
                            && f64::from(b.y0) >= y0
                            && f64::from(b.y1) <= y1,
                        "match {i} at {t:.2}: {b:?} in the wall {:?}",
                        (x0, y0, x1, y1)
                    );
                    assert_eq!(crate::config::safe_overshoot(b.x0, b.y0, b.x1, b.y1), 0);
                }
            }
        }
        for (what, hs) in [("K.O.", &mut ko_h), ("winners", &mut win_h)] {
            hs.sort_unstable();
            if let (Some(lo), Some(hi)) = (hs.first(), hs.last()) {
                eprintln!(
                    "the wall's {what}: {} frames, {lo}..{hi} px high (median {})",
                    hs.len(),
                    hs[hs.len() / 2]
                );
            }
        }
        assert!(seen > 200, "{seen} K.O. walls named");
    }

    /// Ruling 40 and 47 for the specials: each one's name shows once, filed: as its side banner just under the top
    /// bar where that shows, else in the part of the wall the frame shows below the top bar whenever it fits there.
    #[test]
    fn takeover_names_stand_in_the_wall_below_the_bar() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
            for turn in m.turns.iter().filter(|t| m.t_ko.is_none_or(|k| t.t_one + 0.5 < k)) {
                let TurnPlay::Special { name, .. } = &turn.play else {
                    continue;
                };
                for t in [turn.t_one - 0.5, turn.t_one + 0.3, turn.t_one + 1.0]
                    .into_iter()
                    .filter(|&t| m.t_ko.is_none_or(|k| t < k))
                {
                    let (_, log) = at(&pic, t);
                    let t = (t * 30.0).round() / 30.0;
                    let (cx, cy, z) = cam_at(&pic.cam, t);
                    let v = View::frame(cx, cy, z);
                    let (x0, y0, x1, y1) = banner::wall_window(&pic.geo, &v, banner::TOP_BAR);
                    let place = pic.banners.name_words_at(turn.t_one, &v);
                    let named: Vec<&crate::ui::Noted> = log.boxes.iter().filter(|b| &b.info == name).collect();
                    let wall: Vec<&crate::ui::Noted> = named
                        .iter()
                        .copied()
                        .filter(|b| b.kind == crate::ui::Kind::Label)
                        .collect();
                    if pic.banners.banner_at(turn.t_one) {
                        assert!(
                            wall.is_empty(),
                            "match {i} at {t:.2}: {name} on the wall and the banner"
                        );
                    }
                    assert!(named.len() <= 1, "match {i} at {t:.2}: {name} shown twice");
                    if place.is_some() {
                        assert_eq!(
                            named.len(),
                            1,
                            "match {i} at {t:.2} (one {:.2}): {name} on the wall {:?}, {:?}",
                            turn.t_one,
                            (x0, y0, x1, y1),
                            infos(&log)
                        );
                    }
                    seen += named.len();
                    for b in &wall {
                        assert!(
                            f64::from(b.x0) >= x0
                                && f64::from(b.x1) <= x1
                                && f64::from(b.y0) >= y0
                                && f64::from(b.y1) <= y1,
                            "match {i} at {t:.2}: {b:?} in the wall {:?}",
                            (x0, y0, x1, y1)
                        );
                    }
                }
            }
        }
        assert!(seen > 50, "{seen} takeover names seen");
    }

    /// A takeover by side A (the yellow ring of the fixtures' art) never turns the wall the K.O.'s gold, judged by
    /// hue and brightness ([`banner::reads_as_gold`]), not by distance in RGB (stills #17).
    #[test]
    fn side_a_takeover_is_not_ko_gold() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
            for turn in &m.turns {
                let (TurnPlay::Special { .. }, Some(who)) = (&turn.play, turn.mover) else {
                    continue;
                };
                if m.fighters[who].side != 0 || m.t_ko.is_some_and(|k| turn.t_one + 0.6 >= k) {
                    continue;
                }
                let t = ((turn.t_one + 0.6) * 30.0).round() / 30.0;
                let (cx, cy, z) = cam_at(&pic.cam, t);
                let v = View::frame(cx, cy, z);
                let mut img: Rgb8 = Img::new(W, H, 3);
                pic.banners
                    .draw_led(&mut Pen::new(&mut img, v), t, &pic.colors, &pic.rings, &pic.art.sprites);
                let (x0, y0) = v.at((50.0, stage::LED_TOP + 2.0));
                let (x1, y1) = v.at((60.0, pic.geo.led_bottom() - 2.0));
                let (x0, x1) = (x0.max(0.0) as usize, x1.min(359.0) as usize);
                let (y0, y1) = (y0.max(0.0) as usize, y1.min(639.0) as usize);
                let (mut gold, mut all) = (0, 0);
                for y in y0..y1 {
                    for x in x0..x1 {
                        let p = img.px(x, y);
                        all += 1;
                        gold += usize::from(banner::reads_as_gold([
                            f64::from(p[0]),
                            f64::from(p[1]),
                            f64::from(p[2]),
                        ]));
                    }
                }
                if all > 0 {
                    seen += 1;
                    assert!(gold * 10 < all, "match {i} at {t:.2}: {gold} of {all} gold");
                }
            }
        }
        assert!(seen > 5, "{seen} side A takeovers");
    }

    /// Stills #3 and TB2: a Free For All's bar has one row with every fighter's token, in the drawn turn order from
    /// left to right, evenly spaced, from frame 0 (the third in turn order too) through the play; no VS at frame 0 or
    /// at the last frame.
    #[test]
    fn ffa_bar_has_one_row_of_every_token() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate().filter(|(_, m)| m.kind == Kind::FreeForAll) {
            let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
            let row: Vec<f64> = m
                .order
                .iter()
                .map(|&s| {
                    pic.top_bar
                        .token_x(m.fighters.iter().position(|f| f.side == s).unwrap())
                })
                .collect();
            assert!(row.windows(2).all(|w| w[1] > w[0] + 40.0), "match {i}: {row:?}");
            let steps: Vec<f64> = row.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(
                steps.iter().all(|d| (d - steps[0]).abs() < 1e-9),
                "match {i}: even, {row:?}"
            );
            assert!(row[0] >= 30.0 && row[row.len() - 1] <= 330.0, "match {i}: {row:?}");
            for (t, f) in [
                (0.0, 0),
                (m.clock.bar + 0.2, (m.clock.bar + 0.2) as usize * 30),
                (60.98, pic.nf() - 1),
            ] {
                let f = if t == 0.0 { 0 } else { f.min(pic.nf() - 1) };
                let (img, log) = pic.frame_logged(f);
                if f == 0 || f == pic.nf() - 1 {
                    let bar_vs = log
                        .boxes
                        .iter()
                        .any(|b| b.info == "VS" && f64::from(b.y0) < banner::TOP_BAR);
                    assert!(!bar_vs, "match {i} frame {f}: VS on a Free For All's bar");
                }
                for (k, &s) in m.order.iter().enumerate() {
                    let who = m.fighters.iter().position(|x| x.side == s).unwrap();
                    if pic.places.at(who, f as f64 / 30.0).is_none() && f != 0 && f != pic.nf() - 1 {
                        continue;
                    }
                    // its ring's colour round its token
                    let want = pic.art.rings[usize::from(s)];
                    let near = (-12..=12).any(|dx: i32| {
                        (110..=142).any(|y: usize| {
                            let p = img.px((row[k] as i32 + dx) as usize, y);
                            (0..3).all(|c| p[c].abs_diff(want[c]) <= 30)
                        })
                    });
                    assert!(
                        near,
                        "match {i} frame {f}: the token of {} (turn {})",
                        m.fighters[who].name,
                        k + 1
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 40, "{seen} tokens seen");
    }

    /// Stills #13: the bar's and the cards' words are at least as big as boxing's smallest HUD words (scale 1 with
    /// an ink edge, 9 pixels high), the pills' as big as the bar's names (scale 2, 14), the answer's chip on its
    /// plate at least 7; and the pills keep apart.
    #[test]
    fn screen_words_are_readable() {
        let plated = ["LV2", "LV3", "LOW", "2", "3", "L"];
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let pic = DivePicture::new(Arc::new(m.clone()), full_art(m, 30));
            let paint = Paint {
                colors: &pic.colors,
                rings: &pic.rings,
                sprites: &pic.art.sprites,
            };
            let mut t = 0.0;
            while t < VIDEO {
                let mut img: Rgb8 = Img::new(W, H, 3);
                let mut log = DrawLog::new();
                let (cx, cy, z) = cam_at(&pic.cam, t);
                pic.top_bar.draw(&mut img, &mut log, t, &pic.places, &paint);
                pic.cards.draw(
                    &mut img,
                    &mut log,
                    t,
                    &View::frame(cx, cy, z),
                    &pic.fighters,
                    &pic.places,
                    &paint,
                );
                let pills: Vec<&crate::ui::Noted> =
                    log.boxes.iter().filter(|b| plated.contains(&b.info.as_str())).collect();
                for b in &log.boxes {
                    seen += 1;
                    let chip = b.info.starts_with("CALLED IT") || b.info.starts_with("NOT TODAY");
                    if plated.contains(&b.info.as_str()) {
                        assert!(
                            b.y1 - b.y0 >= 14,
                            "match {i} at {t:.2}: {b:?} as big as the bar's names"
                        );
                    } else if chip {
                        assert!(b.y1 - b.y0 >= 7, "match {i} at {t:.2}: {b:?}");
                    } else {
                        assert!(b.y1 - b.y0 >= 9, "match {i} at {t:.2}: {b:?} too small to read");
                    }
                }
                for (a, p) in pills.iter().enumerate() {
                    for q in &pills[a + 1..] {
                        let apart = p.x1 + 3 <= q.x0 || q.x1 + 3 <= p.x0 || p.y1 <= q.y0 || q.y1 <= p.y0;
                        assert!(apart, "match {i} at {t:.2}: pills {p:?} and {q:?} run together");
                    }
                }
                t += 0.5;
            }
        }
        assert!(seen > 5000, "{seen} words");
    }

    /// When the camera has closed in on the winners in `m`.
    fn cards_close(m: &Match) -> f64 {
        let bar = m.clock.bar;
        ((m.t_ko.unwrap() / bar + 1e-9).floor() + 1.0) * bar
    }

    #[test]
    fn team_photo_has_every_winner() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let (Some(_), Some(w)) = (m.t_ko, m.winner) else {
                continue;
            };
            // a K.O. so late (outside the window) that the card is back before the photo is up
            if cards_close(m) + 0.6 >= (f64::from(m.clock.bars) - 1.0) * m.clock.bar {
                continue;
            }
            let pic = DivePicture::new(Arc::new(m.clone()), full_art(m, 30));
            let (_, log) = at(&pic, cards_close(m) + 0.6);
            let words = infos(&log);
            let side: Vec<usize> = (0..m.fighters.len()).filter(|&f| m.fighters[f].side == w).collect();
            assert_eq!(pic.cards.winners().len(), side.len(), "match {i}");
            for &f in &side {
                // counted again from the record: the pushes it landed, the enemies it put out
                let pushes = m
                    .turns
                    .iter()
                    .filter(|t| t.mover == Some(f))
                    .flat_map(|t| &t.events)
                    .filter(|e| matches!(&e.what, What::Moved(mv) | What::Thrown(mv) if mv.who != f))
                    .count();
                let outs = m
                    .turns
                    .iter()
                    .flat_map(|t| &t.outs)
                    .filter(|o| o.by == Some(f) && m.fighters[o.who].side != w)
                    .count();
                let line = format!("{}: PUSHES {pushes}, PUT OUT {outs}", pic.art.names[f]);
                assert!(words.contains(&line.as_str()), "match {i}: {line} in {words:?}");
            }
            let won = m.fighters[0].side == w;
            let answer = if won {
                "CALLED IT, @STAGEDIVER_99"
            } else {
                "NOT TODAY, @STAGEDIVER_99"
            };
            assert!(words.contains(&answer), "match {i}: {answer} in {words:?}");
            assert!(words.contains(&cards::END_ASK), "match {i}: the end ask");
            seen += 1;
        }
        assert!(seen >= 10, "{seen} team photos");
    }

    /// The matches of the three still files (stills-check: squads seed 65, Free For All seed 179, one on one seed 3),
    /// as their fight files set them up.
    pub(crate) fn still_matches() -> Vec<Match> {
        let set = |kind: Kind, sides: &[&[&str]], start: Formation, bpm: f64, seed: u64| {
            let names: Vec<Vec<String>> = sides
                .iter()
                .map(|s| s.iter().map(|n| n.to_string()).collect())
                .collect();
            run(
                &Setup::new(kind, &names, None, None, start, Clock::of_tempo(bpm), seed).unwrap(),
                true,
            )
        };
        vec![
            set(
                Kind::Squads,
                &[&["FLUTE"; 3], &["TROMBONE"; 3]],
                Formation::Line,
                132.0,
                65,
            ),
            set(
                Kind::FreeForAll,
                &[&["FLUTE"], &["TROMBONE"], &["TRUMPET"], &["CLARINET"], &["TUBA"]],
                Formation::Ring,
                132.0,
                179,
            ),
            set(Kind::Duel, &[&["EUPHONIUM"], &["TROMBONE"]], Formation::Line, 122.0, 3),
        ]
    }

    #[test]
    fn last_frame_meets_first() {
        for (i, m) in matches().iter().chain([cracking()]).chain(&still_matches()).enumerate() {
            for fps in [30, 60] {
                let pic = DivePicture::new(Arc::new(m.clone()), full_art(m, fps));
                let (a, b) = (pic.frame(0), pic.frame(pic.nf() - 1));
                let diff: f64 = a
                    .data
                    .iter()
                    .zip(&b.data)
                    .map(|(x, y)| f64::from(x.abs_diff(*y)))
                    .sum::<f64>()
                    / a.data.len() as f64;
                assert!(diff < 6.0, "match {i} at {fps} fps: mean difference {diff:.2}");
            }
        }
    }
}
