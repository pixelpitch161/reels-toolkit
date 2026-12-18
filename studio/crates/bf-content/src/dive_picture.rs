//! From a Stage Dive fight to its picture: [`build_dive_picture`] gives `bf_picture::dive` what it draws a recorded
//! match with ([`DiveArt`]): each fighter's name, roster colour and ball pictures, each side's ring colour and the
//! request's texts, made from the fight file as boxing's picture makes them.
//!
//! A ball picture is the boxing VS card's close-up ball ([`draw_big_ball`]: the glass in the fighter's colour and
//! its look's glass, its instrument inside, the rim, the ink edge and the highlight) at every whole radius from
//! [`BallSprites::MIN_R`] to [`BallSprites::MAX_R`], the instrument being the look's own close-up or its model
//! ([`render_sprite`]) at its roster view, as the card draws it, then inked for the stage: an ink outline round it
//! and its colours a step stronger, so it reads at the stage's small sizes (the card's own balls are unchanged).
//! The request's texts are boxing's opening hooks ([`OpeningFx`]) of the file's `picture.opening`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use bf_core::fightfile::{FightFile, Game};
use bf_core::roster::FighterCfg;
use bf_picture::bold::opening::OpeningFx;
use bf_picture::dive::{BallSprites, DiveArt, DivePicture, RequestArt};
use bf_picture::img::{Img, RgbF};
use bf_picture::look::Look;
use bf_picture::ring::PictureError;
use bf_picture::sprite::{MAX_RADIUS, Mesh, render_sprite};
use bf_picture::title::panels::draw_big_ball;
use bf_stagedive::record::Match;
use bf_stagedive::time::Clock;

use crate::error::ContentError;
use crate::fighters::look_for;
use crate::picture::{mesh, panic_text, view};
use crate::registry::{name_status, roster};

/// Each side's ring colour, side 0 first: the sketch kit's two team colours (gold and violet), then four more for
/// a Free For All of up to six, each its own.
const RINGS: [[u8; 3]; 6] = [
    [255, 214, 60],
    [176, 98, 255],
    [80, 220, 120],
    [255, 90, 90],
    [90, 200, 255],
    [240, 240, 240],
];

/// The picture of the recorded Stage Dive match `m` under the fight file `ff` at `fps` frames a second (30 or 60):
/// every frame of its video, drawn on demand ([`DivePicture::frame`]), `Send + Sync`, each frame a pure function of
/// its number.
///
/// # Errors
/// - [`ContentError::FightFile`]: the file is not a Stage Dive, `FightFile::validate` refuses it (with this app's
///   fighter names), it names a colour design a fighter does not have, or a fighter has no look in this app.
/// - [`ContentError::Picture`]: the match was not played from this file (other fighters or another tempo), a
///   fighter's roster view cannot be read, `fps` is neither 30 nor 60, or the picture code panicked while it was
///   built (caught here).
pub fn build_dive_picture(m: Arc<Match>, ff: &FightFile, fps: u32) -> Result<DivePicture, ContentError> {
    if fps != 30 && fps != 60 {
        return Err(ContentError::Picture(PictureError::Recording(format!(
            "a Stage Dive is drawn at 30 or 60 frames a second, not {fps}"
        ))));
    }
    let art = DiveArt {
        fps,
        ..dive_art(&m, ff)?
    };
    let built = catch_unwind(AssertUnwindSafe(|| DivePicture::new(m, art)));
    built.map_err(|payload| {
        ContentError::Picture(PictureError::Recording(format!(
            "the picture could not be built: {}",
            panic_text(payload)
        )))
    })
}

/// What the picture of `m` under `ff` is drawn with, at 30 frames a second.
fn dive_art(m: &Match, ff: &FightFile) -> Result<DiveArt, ContentError> {
    if ff.game != Game::StageDive {
        return Err(ContentError::field("game", "this is not a Stage Dive file"));
    }
    ff.validate(&name_status)?;
    crate::designs::check(ff)?;
    played_from(m, ff)?;
    let names: Vec<String> = m.fighters.iter().map(|f| f.name.clone()).collect();
    let mut colors = Vec::with_capacity(names.len());
    let mut sprites: Vec<BallSprites> = Vec::with_capacity(names.len());
    for (i, name) in names.iter().enumerate() {
        let cfg = roster()
            .iter()
            .find(|f| &f.name == name)
            .ok_or_else(|| no_look(i, name))?;
        colors.push(cfg.color);
        // a fighter met before (a squad's own instrument) has the same balls
        let same = names[..i].iter().position(|n| n == name);
        let balls = match same {
            Some(j) => sprites[j].clone(),
            None => balls_of(cfg, design_of(ff, name), i)?,
        };
        sprites.push(balls);
    }
    let sides = m.fighters.iter().map(|f| usize::from(f.side) + 1).max().unwrap_or(0);
    Ok(DiveArt {
        names: names.iter().map(|n| bf_picture::names::drawn(n).to_string()).collect(),
        rings: (0..sides).map(|s| RINGS[s % RINGS.len()]).collect(),
        colors,
        sprites,
        request: request(m, ff),
        fps: 30,
    })
}

/// Refuses a match that was not played from `ff`: its fighters side by side must be the file's sides, on the
/// clock of the file's tempo.
fn played_from(m: &Match, ff: &FightFile) -> Result<(), ContentError> {
    let file: Vec<(u8, &str)> = (ff.dive.sides.iter().enumerate())
        .flat_map(|(s, side)| side.iter().map(move |n| (s as u8, n.as_str())))
        .collect();
    let played: Vec<(u8, &str)> = m.fighters.iter().map(|f| (f.side, f.name.as_str())).collect();
    if file != played {
        return Err(not_this_file("its fighters differ"));
    }
    if m.clock.bar.to_bits() != Clock::of_tempo(ff.tempo_bpm).bar.to_bits() {
        return Err(not_this_file("its tempo differs"));
    }
    Ok(())
}

fn not_this_file(why: &str) -> ContentError {
    ContentError::Picture(PictureError::Recording(format!(
        "the match was not played from this fight file ({why})"
    )))
}

fn no_look(i: usize, name: &str) -> ContentError {
    ContentError::field(format!("stage_dive.fighters[{i}]"), format!("{name} has no look yet"))
}

/// The colour design fighter `name` wears: the one `picture.designs` gives the corner of its name, else none.
fn design_of(ff: &FightFile, name: &str) -> u32 {
    (ff.fighters.iter().zip(&ff.picture.designs))
        .find(|(n, _)| *n == name)
        .map_or(0, |(_, &d)| d)
}

/// Fighter `i`'s ball pictures, wearing colour design `design`.
fn balls_of(cfg: &FighterCfg, design: u32, i: usize) -> Result<BallSprites, ContentError> {
    let name = cfg.name.as_str();
    let model = crate::designs::painted(name, design)
        .or_else(|| mesh(name))
        .ok_or_else(|| no_look(i, name))?;
    let mut look = look_for(name);
    crate::designs::dress(look.as_mut(), name, design);
    let (yaw, roll) = view(cfg)?;
    let col = cfg.color.map(f64::from);
    let drawn = catch_unwind(AssertUnwindSafe(|| BallSprites {
        by_radius: (BallSprites::MIN_R..=BallSprites::MAX_R)
            .map(|r| ball(&*look, &model, yaw, roll, col, r))
            .collect(),
    }));
    drawn.map_err(|payload| {
        ContentError::Picture(PictureError::Recording(format!(
            "{name}'s balls could not be drawn: {}",
            panic_text(payload)
        )))
    })
}

/// One ball picture, `2 r` pixels a side and RGBA: the VS card's close-up ball with its ink edge reaching `r`.
fn ball(look: &dyn Look, model: &Mesh, yaw: f64, roll: f64, col: [f64; 3], r: u32) -> Img<u8> {
    // the card's ink edge reaches 2.5 px past the glass
    let rp = f64::from(r) - 2.5;
    let rs = ((rp * look.sprite_k()).round() as u32).clamp(1, MAX_RADIUS);
    let art = inked(
        &look
            .title_closeup(rs)
            .unwrap_or_else(|| render_sprite(model, rs, yaw, roll)),
    );
    glass_ball(look, &apart(look, art, col, r), col, r)
}

/// The ball of radius `r` in colour `col` with the instrument picture `inside` (RGBA) in it, as [`ball`] draws it.
fn glass_ball(look: &dyn Look, inside: &Img<u8>, col: [f64; 3], r: u32) -> Img<u8> {
    let side = 2 * r as usize;
    // the card's ink edge reaches 2.5 px past the glass
    let rp = f64::from(r) - 2.5;
    let mut layer: RgbF = Img::new(side, side, 3);
    let mut alpha: Img<f64> = Img::new(side, side, 1);
    let c = f64::from(r);
    draw_big_ball(&mut layer, &mut alpha, inside, look.glass(), c, c, rp, 0.0, col);
    let mut out: Img<u8> = Img::new(side, side, 4);
    for ((px, rgb), &a) in out.data.chunks_mut(4).zip(layer.data.chunks(3)).zip(&alpha.data) {
        if a > 0.0 {
            for (o, &v) in px.iter_mut().zip(rgb) {
                *o = v.round().clamp(0.0, 255.0) as u8;
            }
            px[3] = 255;
        }
    }
    out
}

/// The ink drawn round the instrument inside a ball.
const INK: [u8; 3] = [22, 18, 32];

/// The instrument `spr` (RGBA) as a Stage Dive ball shows it, so it reads at the stage's small sizes: one pixel
/// wider each way, with a one-pixel ink outline round its shape and its own colours a step stronger. The picture
/// stays centred where `spr` was.
fn inked(spr: &Img<u8>) -> Img<u8> {
    let (w, h) = (spr.w + 2, spr.h + 2);
    let solid =
        |x: usize, y: usize| (1..=spr.w).contains(&x) && (1..=spr.h).contains(&y) && spr.px(x - 1, y - 1)[3] > 0;
    let mut out: Img<u8> = Img::new(w, h, 4);
    for y in 0..h {
        for x in 0..w {
            let px = out.px_mut(x, y);
            if solid(x, y) {
                let s = spr.px(x - 1, y - 1);
                for (o, &v) in px.iter_mut().zip(&s[..3]) {
                    *o = ((f64::from(v) - 128.0) * CONTRAST + 128.0).round().clamp(0.0, 255.0) as u8;
                }
                px[3] = 255;
            } else if (x.saturating_sub(1)..=x + 1).any(|i| (y.saturating_sub(1)..=y + 1).any(|j| solid(i, j))) {
                px[..3].copy_from_slice(&INK);
                px[3] = 255;
            }
        }
    }
    out
}

/// How much stronger the instrument's own colours are drawn, about mid grey.
const CONTRAST: f64 = 1.2;

/// How much darker than the glass under it (on a light ball; lighter, on a dark one) a pixel of the instrument must
/// be, in brightness from 0 to 255, not to be lost in it.
const CLOSE: f64 = 60.0;

/// The share of the instrument's own pixels that may be lost in its glass, at most (stills #19: the Flute, pale grey
/// on its white ball, was lost nearly whole).
const LOST: f64 = 0.25;

/// How bright a pixel's colour is (0 to 255).
fn luma(c: [f64; 3]) -> f64 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

/// The instrument `art`'s own pixels (not its ink outline) that show inside the rim, with the brightness of the glass
/// under each: the ball of radius `r` in colour `col` drawn empty, read where `draw_big_ball` puts the picture.
fn under(look: &dyn Look, art: &Img<u8>, col: [f64; 3], r: u32) -> Vec<(usize, f64)> {
    let empty: Img<u8> = Img::new(art.w, art.h, 4);
    let ball = glass_ball(look, &empty, col, r);
    let side = ball.w as i64;
    // the picture's corner: the middle less half its size; the rim covers it from (1 - 3 / rp) of the radius out
    let corner = i64::from(r) - art.h as i64 / 2;
    let (c, rp) = (f64::from(r), f64::from(r) - 2.5);
    let glass = |x: i64, y: i64| {
        let (dx, dy) = ((x as f64 + 0.5 - c) / rp, (y as f64 + 0.5 - c) / rp);
        dx * dx + dy * dy <= (1.0 - 3.0 / rp) * (1.0 - 3.0 / rp)
    };
    (0..art.h)
        .flat_map(|y| (0..art.w).map(move |x| (x, y)))
        .filter_map(|(x, y)| {
            let p = art.px(x, y);
            let (bx, by) = (corner + x as i64, corner + y as i64);
            let seen = (0..side).contains(&bx) && (0..side).contains(&by) && glass(bx, by);
            (p[3] > 0 && p[..3] != INK && seen).then(|| {
                let q = ball.px(bx as usize, by as usize);
                (y * art.w + x, luma([0, 1, 2].map(|c| f64::from(q[c]))))
            })
        })
        .collect()
}

/// The inked instrument `art` with its own colours (not its ink outline) moved away from the glass of the ball of
/// radius `r` in colour `col`, as little as leaves at most [`LOST`] of them lost in it ([`CLOSE`]): darker on a light
/// ball, lighter on a dark one, keeping their hues and shading (stills #19). Art that reads already is left as it is;
/// art no move can bring to that is moved as far as loses the least.
fn apart(look: &dyn Look, mut art: Img<u8>, col: [f64; 3], r: u32) -> Img<u8> {
    let under = under(look, &art, col, r);
    if under.is_empty() {
        return art;
    }
    let light_ball = under.iter().map(|u| u.1).sum::<f64>() / under.len() as f64 >= 128.0;
    let moved = |v: u8, k: f64| {
        let x = f64::from(v);
        (if light_ball { x * k } else { 255.0 - (255.0 - x) * k })
            .round()
            .clamp(0.0, 255.0)
    };
    // the share of the art moved by `k` that is lost in the glass ([`CLOSE`]), as draw_big_ball lights it
    let lost = |k: f64| {
        let near = under
            .iter()
            .filter(|&&(i, g)| {
                let p = &art.data[i * 4..i * 4 + 3];
                let lit = [0, 1, 2].map(|c| (moved(p[c], k) * 1.06).min(255.0));
                // on a light ball, art not well below its glass; on a dark one, not well above
                if light_ball {
                    luma(lit) > g - CLOSE
                } else {
                    luma(lit) < g + CLOSE
                }
            })
            .count();
        near as f64 / under.len() as f64
    };
    // the least move (in steps of a hundredth) that is enough, else the one that loses least
    let steps = || (0..=100).map(|i| 1.0 - f64::from(i) / 100.0);
    let k = steps().find(|&k| lost(k) <= LOST).unwrap_or_else(|| {
        steps()
            .fold((1.0, lost(1.0)), |best, k| {
                if lost(k) < best.1 - 1e-12 { (k, lost(k)) } else { best }
            })
            .0
    });
    if k == 1.0 {
        return art;
    }
    for &(i, _) in &under {
        for v in &mut art.data[i * 4..i * 4 + 3] {
            *v = moved(*v, k) as u8;
        }
    }
    art
}

/// The request's texts: boxing's opening hooks of the file's `picture.opening` (the effects setting is boxing's
/// alone, so it is not asked), the pick being the first fighter of the side whose lead the requester backs.
fn request(m: &Match, ff: &FightFile) -> Option<RequestArt> {
    let o = ff.picture.opening.as_ref()?;
    let names = [ff.fighters[0].clone(), ff.fighters[1].clone()];
    let fx = OpeningFx::new(o, &names, [[0.0; 3]; 2]);
    if fx.handles().is_empty() {
        return None;
    }
    let pick = fx
        .pick()
        .and_then(|side| m.fighters.iter().position(|f| usize::from(f.side) == side));
    Some(RequestArt {
        handles: fx.handles().to_vec(),
        comment: fx.comment().to_string(),
        pick,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_core::fightfile::{DiveSettings, Opening};
    use bf_stagedive::play::{Setup, run};

    /// The example episode as a Stage Dive of `kind` between `sides`, its music and pair rules cleared (they name
    /// the example's fighters).
    fn dive_file(kind: &str, sides: &[&[&str]]) -> FightFile {
        let mut ff = FightFile::parse(include_str!("../../../fights/flute_vs_trombone.toml")).expect("the example");
        ff.game = Game::StageDive;
        ff.fighters = vec![sides[0][0].to_string(), sides[1][0].to_string()];
        ff.music.roles.clear();
        ff.music.lines.clear();
        ff.music.solos.clear();
        ff.music.title_hits.clear();
        ff.pair_rules.clear();
        ff.picture.designs = [0, 0];
        ff.dive = DiveSettings {
            kind: kind.to_string(),
            sides: sides
                .iter()
                .map(|s| s.iter().map(|n| n.to_string()).collect())
                .collect(),
            start: if kind == "free_for_all" { "ring" } else { "line" }.to_string(),
            ..DiveSettings::default()
        };
        ff
    }

    fn played(ff: &FightFile, seed: u64) -> Arc<Match> {
        Arc::new(run(&Setup::from_fight_file(ff, seed).expect("the set-up"), true))
    }

    #[test]
    fn builds_for_every_fighter() {
        for name in crate::PORTED {
            let other = if name == "FLUTE" { "TROMBONE" } else { "FLUTE" };
            let ff = dive_file("duel", &[&[name], &[other]]);
            let m = played(&ff, 1);
            let art = dive_art(&m, &ff).unwrap_or_else(|e| panic!("{name}: {e}"));
            let cfg = roster().iter().find(|f| f.name == name).expect("in the roster");
            assert_eq!(art.colors[0], cfg.color, "{name}");
            assert_eq!(art.rings, RINGS[..2].to_vec(), "{name}");
            let balls = &art.sprites[0].by_radius;
            assert_eq!(balls.len(), 41, "{name}");
            for (img, r) in balls.iter().zip(BallSprites::MIN_R..) {
                assert_eq!(
                    (img.w, img.h, img.c),
                    (2 * r as usize, 2 * r as usize, 4),
                    "{name} r {r}"
                );
                // the middle is solid, the corners clear
                assert_eq!(img.px(r as usize, r as usize)[3], 255, "{name} r {r}");
                assert_eq!(img.px(0, 0)[3], 0, "{name} r {r}");
            }
            let pic = build_dive_picture(m, &ff, 30).unwrap_or_else(|e| panic!("{name}: {e}"));
            let f = pic.frame(900);
            assert_eq!((f.w, f.h, f.c), (360, 640, 3), "{name}");
            assert!(f.data.iter().any(|&v| v != f.data[0]), "{name}: one colour");
        }
    }

    #[test]
    fn frames_repeat() {
        let ff = dive_file("squads", &[&["CELLO"; 3], &["TUBA"; 3]]);
        let m = played(&ff, 3);
        let a = build_dive_picture(m.clone(), &ff, 30).expect("the picture");
        let b = build_dive_picture(m, &ff, 30).expect("the picture again");
        for f in [0, 450, 900, 1500, 1829] {
            let fa = a.frame(f);
            assert!(fa.data == a.frame(f).data, "frame {f} twice");
            assert!(fa.data == b.frame(f).data, "frame {f} of two pictures");
        }
    }

    #[test]
    fn the_request_backs_a_side() {
        let mut ff = dive_file("squads", &[&["OBOE"; 2], &["HORN"; 2]]);
        ff.picture.opening = Some(Opening {
            requested_by: vec!["@diver".to_string(), "@crowd".to_string()],
            comment: "send them flying".to_string(),
            pick: Some("HORN".to_string()),
            ..Opening::default()
        });
        let m = played(&ff, 0);
        let art = dive_art(&m, &ff).expect("the art");
        let want = RequestArt {
            // cleaned as boxing's card cleans them
            handles: vec!["@DIVER".to_string(), "@CROWD".to_string()],
            comment: "SEND THEM FLYING".to_string(),
            pick: Some(2),
        };
        assert_eq!(art.request, Some(want));
        // squads of one instrument share their balls
        assert_eq!(art.sprites[0], art.sprites[1]);
        assert_ne!(art.sprites[1], art.sprites[2]);
        ff.picture.opening = None;
        assert_eq!(dive_art(&m, &ff).expect("the art").request, None);
    }

    #[test]
    fn refuses_what_does_not_belong() {
        let ff = dive_file("duel", &[&["OBOE"], &["HORN"]]);
        let m = played(&ff, 0);
        let mut boxing = ff.clone();
        boxing.game = Game::Boxing;
        let words = |ff: &FightFile| dive_art(&m, ff).expect_err("refused").to_string();
        assert!(words(&boxing).contains("not a Stage Dive file"), "{}", words(&boxing));
        let other = dive_file("duel", &[&["OBOE"], &["TUBA"]]);
        assert!(words(&other).contains("its fighters differ"), "{}", words(&other));
        let mut faster = ff.clone();
        faster.tempo_bpm += 4.0;
        assert!(words(&faster).contains("its tempo differs"), "{}", words(&faster));
        let mut dummy = dive_file("duel", &[&["OBOE"], &["TARGET DUMMY"]]);
        dummy.fighters[1] = "TARGET DUMMY".to_string();
        assert!(dive_art(&m, &dummy).is_err());
    }

    #[test]
    fn draws_at_30_or_60_frames_a_second() {
        let ff = dive_file("duel", &[&["OBOE"], &["HORN"]]);
        let m = played(&ff, 0);
        let at30 = build_dive_picture(m.clone(), &ff, 30).expect("30 fps");
        let at60 = build_dive_picture(m.clone(), &ff, 60).expect("60 fps");
        assert_eq!(at30.nf(), 1830);
        assert_eq!(at60.nf(), 3660);
        // the same moment at either rate
        for f in [0, 450, 900] {
            assert!(
                at30.frame(f).data == at60.frame(2 * f).data,
                "frame {f} at 30 is frame {} at 60",
                2 * f
            );
        }
        for fps in [0, 24, 25, 50, 120] {
            let e = build_dive_picture(m.clone(), &ff, fps)
                .expect_err("refused")
                .to_string();
            assert!(e.contains("30 or 60 frames a second"), "{fps}: {e}");
        }
    }

    #[test]
    fn the_instrument_is_inked() {
        // one bright pixel in the middle of a 3 x 3 sprite
        let mut spr: Img<u8> = Img::new(3, 3, 4);
        spr.px_mut(1, 1).copy_from_slice(&[228, 128, 28, 255]);
        let out = inked(&spr);
        assert_eq!((out.w, out.h, out.c), (5, 5, 4));
        // its colours a step stronger, about mid grey
        assert_eq!(out.px(2, 2), &[248, 128, 8, 255]);
        for y in 0..5 {
            for x in 0..5 {
                let ring = (1..=3).contains(&x) && (1..=3).contains(&y) && (x, y) != (2, 2);
                let want: &[u8] = if ring {
                    &[22, 18, 32, 255]
                } else if (x, y) == (2, 2) {
                    out.px(2, 2)
                } else {
                    &[0; 4]
                };
                assert_eq!(out.px(x, y), want, "({x}, {y})");
            }
        }
    }

    #[test]
    fn every_balls_instrument_stands_apart_from_its_glass() {
        // stills #19 (the Flute, pale grey on its white ball): for every fighter at the stage's sizes, in the ball as
        // drawn, at most about a quarter of the instrument's own pixels (not its ink) are lost in the glass: on a
        // light ball, not CLOSE darker than the glass under them; on a dark one, not CLOSE lighter
        let mut worst = (0.0, "");
        for name in crate::PORTED {
            let cfg = roster().iter().find(|f| f.name == name).expect("in the roster");
            let model = mesh(name).expect("a model");
            let look = look_for(name);
            let (yaw, roll) = view(cfg).expect("its view");
            let col = cfg.color.map(f64::from);
            for r in [14u32, 20] {
                let rs = (((f64::from(r) - 2.5) * look.sprite_k()).round() as u32).clamp(1, MAX_RADIUS);
                let art = inked(
                    &look
                        .title_closeup(rs)
                        .unwrap_or_else(|| render_sprite(&model, rs, yaw, roll)),
                );
                let inside = apart(&*look, art, col, r);
                let blank: Img<u8> = Img::new(inside.w, inside.h, 4);
                let (with, without) = (glass_ball(&*look, &inside, col, r), glass_ball(&*look, &blank, col, r));
                // where draw_big_ball pastes it: centred on the ball (its corner the middle less half its size, a
                // padded close-up larger than the ball reaching past it on every side), so signed
                let corner = i64::from(r) - inside.h as i64 / 2;
                let (c, rp) = (f64::from(r), f64::from(r) - 2.5);
                // the glass the instrument shows through: inside the rim, off the highlight (both drawn over it)
                let shows = |x: i64, y: i64| {
                    let (dx, dy) = ((x as f64 + 0.5 - c) / rp, (y as f64 + 0.5 - c) / rp);
                    let (ex, ey) = (dx + 0.38, dy + 0.5);
                    dx * dx + dy * dy <= (1.0 - 3.0 / rp) * (1.0 - 3.0 / rp) && ex * ex + ey * ey >= 0.012
                };
                let side = with.w as i64;
                let l = |p: &[u8]| luma([0, 1, 2].map(|c| f64::from(p[c])));
                // the instrument's own pixels (not its ink) that show, against the glass the empty ball has there;
                // one drawn exactly the glass's colour is the most lost, so it is counted, not left out
                let pairs: Vec<(f64, f64)> = (0..inside.h)
                    .flat_map(|y| (0..inside.w).map(move |x| (x, y)))
                    .filter(|&(x, y)| inside.px(x, y)[3] > 0 && inside.px(x, y)[..3] != INK)
                    .map(|(x, y)| (corner + x as i64, corner + y as i64))
                    .filter(|&(bx, by)| (0..side).contains(&bx) && (0..side).contains(&by) && shows(bx, by))
                    .map(|(bx, by)| (bx as usize, by as usize))
                    .map(|(bx, by)| (l(with.px(bx, by)), l(without.px(bx, by))))
                    .collect();
                let n = pairs.len();
                assert!(n > 0, "{name} r {r}: none of its instrument measured");
                let light = pairs.iter().map(|p| p.1).sum::<f64>() / n as f64 >= 128.0;
                // on a light ball, art not well below its glass; on a dark one, not well above
                let lost = pairs
                    .iter()
                    .filter(|&&(a, g)| if light { a > g - CLOSE } else { a < g + CLOSE })
                    .count();
                let share = lost as f64 / n as f64;
                if share > worst.0 {
                    worst = (share, name);
                }
                // (a little more than LOST for the rounding to whole colours)
                assert!(
                    share <= LOST + 0.03,
                    "{name} r {r}: {:.0} % of it lost in its glass",
                    share * 100.0
                );
            }
        }
        eprintln!("the most lost: {} at {:.0} %", worst.1, worst.0 * 100.0);
    }

    #[test]
    fn the_balls_instrument_stands_out() {
        // the trombone, a thin line on a pale green ball (stills #19): at the stage's sizes, its ball has dark ink
        let cfg = roster().iter().find(|f| f.name == "TROMBONE").expect("in the roster");
        let balls = balls_of(cfg, 0, 0).expect("the balls");
        for r in [14u32, 20] {
            let img = &balls.by_radius[(r - BallSprites::MIN_R) as usize];
            let c = f64::from(r);
            // pixels well inside the glass (clear of the rim and the ink edge) that are near-black
            let dark = (0..img.h)
                .flat_map(|y| (0..img.w).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    let (dx, dy) = (x as f64 + 0.5 - c, y as f64 + 0.5 - c);
                    dx * dx + dy * dy < (c - 5.0) * (c - 5.0)
                })
                .filter(|&(x, y)| img.px(x, y)[..3].iter().all(|&v| v < 60))
                .count();
            assert!(dark >= r as usize, "r {r}: {dark} dark pixels inside the glass");
        }
    }
}
