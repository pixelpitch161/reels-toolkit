//! The picture of a Bar Fight from its fight file (the Bar Fight plan's Task 17): [`build_bar_picture`] draws the
//! balls of every fighter with Bar Fight moves as the app's portraits draw its ball, and a frame is the same bytes
//! however often and in whatever order it is drawn.

use std::collections::BTreeSet;
use std::sync::Arc;

use bf_barfight::Side;
use bf_content::{ball_art, bar_match, offered, roster, starter};
use bf_core::fightfile::{BarSettings, FightFile, Game};
use bf_core::roster::short_team_name;
use bf_picture::img::Img;
use bf_picture::title::INK;
use bf_picture::ui::Kind;
use bf_shows::{build_bar_picture, build_bar_picture_at};

/// The Bar Fight sample: TRUMPET against TUBA, three a side; its seed ends by K.O. on turn 12.
const SAMPLE: &str = include_str!("../../../fights/bar/trumpet_vs_tuba.toml");

/// The radius the page draws a ball at, at its own size.
const BALL_R: u32 = 22;

/// The Bar Fight of `a` against `b`, `balls` a side, at 118 bpm: the pair's starter, turned Bar Fight.
fn bar_fight(a: &str, b: &str, balls: u8) -> FightFile {
    let mut ff = starter(a, b).unwrap_or_else(|e| panic!("{a} vs {b}: {e}"));
    ff.game = Game::BarFight;
    ff.bar = BarSettings {
        balls,
        ..BarSettings::DEFAULT
    };
    ff.tempo_bpm = 118.0;
    ff
}

/// What is wrong with `s` as `name`'s ball at radius [`BALL_R`] in `color`, as the app's portraits draw a ball: clear
/// outside, an ink edge round a rim in the fighter's colour, and an instrument in the glass. The glass alone has six
/// colours at most (five dithered steps of its tint and the highlight); the thinnest instrument, the FLUTE's, brings
/// it to 12.
fn ball_faults(name: &str, s: &Img<u8>, color: [u8; 3]) -> Vec<String> {
    let mut faults = Vec::new();
    let side = 2 * BALL_R as usize + 7;
    if (s.w, s.h, s.c) != (side, side, 4) {
        return vec![format!("{name}: a sprite {} x {} x {}", s.w, s.h, s.c)];
    }
    let mid = BALL_R as usize + 3;
    let ink = INK.map(|v| v as u8);
    // the portraits' rim: the colour lit by their glow of 0.25
    let rim = color.map(|c| (f64::from(c) * 1.025 + 12.5).min(255.0).round() as u8);
    for (x, want, what) in [
        (0, [0, 0, 0, 0], "clear"),
        (1, [ink[0], ink[1], ink[2], 255], "ink"),
        (3, [rim[0], rim[1], rim[2], 255], "the rim"),
    ] {
        if s.px(x, mid) != want {
            faults.push(format!("{name}: ({x}, {mid}) is {:?}, not {what}", s.px(x, mid)));
        }
    }
    let inner = f64::from(BALL_R) - 4.0;
    let glass: BTreeSet<[u8; 4]> = (0..side)
        .flat_map(|y| (0..side).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let (dx, dy) = (x as f64 - mid as f64, y as f64 - mid as f64);
            dx * dx + dy * dy < inner * inner
        })
        .map(|(x, y)| <[u8; 4]>::try_from(s.px(x, y)).expect("RGBA"))
        .collect();
    if glass.len() < 9 {
        faults.push(format!("{name}: {} colours in the glass, no instrument", glass.len()));
    }
    faults
}

/// The balls of every fighter with Bar Fight moves are drawn (each against the next in the list, one to four a side):
/// the picture builds; frame 900 is 360 x 640; the art has each side's name as the video writes it, its roster colours
/// and the fight file's number size; and each side's ball at the page's radius is a portrait ball. The Boxing look
/// kit's ball art builds for every roster fighter (the page's glass balls are the kit's), and the picture built at
/// 60 fps has twice the frames.
#[test]
fn builds_for_every_fighter() {
    let mut faults = Vec::new();
    for cfg in roster() {
        if let Err(e) = ball_art(&cfg.name, 0) {
            faults.push(format!("{}: no ball art: {e}", cfg.name));
        }
    }
    let fighters = offered(Game::BarFight);
    let ff = bar_fight(fighters[0], fighters[1], 2);
    let m = bar_match(&ff, 1).unwrap_or_else(|e| panic!("{} vs {}: {e}", fighters[0], fighters[1]));
    match build_bar_picture_at(Arc::new(m), &ff, 60) {
        Ok(pic) if pic.nf() == 3660 && pic.fps() == 60 => {}
        Ok(pic) => faults.push(format!("at 60 fps: {} frames at {} fps", pic.nf(), pic.fps())),
        Err(e) => faults.push(format!("at 60 fps: {e}")),
    }
    for (i, &a) in fighters.iter().enumerate() {
        let b = fighters[(i + 1) % fighters.len()];
        let balls = u8::try_from(i % 4).unwrap_or(0) + 1;
        let ff = bar_fight(a, b, balls);
        let m = bar_match(&ff, 1).unwrap_or_else(|e| panic!("{a} vs {b}: {e}"));
        let pic = match build_bar_picture(Arc::new(m), &ff) {
            Ok(pic) => pic,
            Err(e) => {
                faults.push(format!("{a} vs {b}: {e}"));
                continue;
            }
        };
        let f = pic.frame(900);
        if (f.w, f.h) != (360, 640) {
            faults.push(format!("{a} vs {b}: frame 900 is {} x {}", f.w, f.h));
        }
        let art = pic.art();
        if art.number_size != ff.picture.number_size {
            faults.push(format!("{a} vs {b}: number size {}", art.number_size));
        }
        for (k, name) in [a, b].into_iter().enumerate() {
            let cfg = roster().iter().find(|c| c.name == name).expect("a roster fighter");
            if art.names[k] != bf_picture::names::drawn(name) || art.colors[k] != cfg.color || art.darks[k] != cfg.dark
            {
                faults.push(format!(
                    "{name}: drawn as {:?} in {:?} and {:?}",
                    art.names[k], art.colors[k], art.darks[k]
                ));
            }
            faults.extend(ball_faults(name, art.sprites[k].at(BALL_R), cfg.color));
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// The picture writes a fighter's name as every video shows it, never its roster name: the VOICE is the MIC and the
/// HORN the FRENCH HORN on the line-up card, in the top bar while they play (there in its short form, FR. HORN, where the
/// whole name has no room), and on the photo of the one that wins.
#[test]
fn names_are_written_as_shown() {
    for (k, winner, shown) in [(0, Side::A, "MIC"), (1, Side::B, "FRENCH HORN")] {
        // the one that is to win hits half as hard again, so that a K.O. of its comes in one of the first seeds; early
        // enough for a photo of the winner
        let mut ff = bar_fight("VOICE", "HORN", 1);
        ff.handicap[k] = 1.5;
        let m = (1..=60)
            .map(|seed| bar_match(&ff, seed).expect("the match"))
            .find(|m| m.winner == Some(winner) && m.t_ko.is_some_and(|t| t < bf_barfight::time::KO_WINDOW.1))
            .unwrap_or_else(|| panic!("{shown} wins none of 60 matches in time"));
        let frame_at = |t: f64| (t * 30.0).ceil() as usize;
        let (turn, ko) = (frame_at(m.turns[1].t_one), frame_at(m.t_ko.expect("a K.O.")));
        let pic = build_bar_picture(Arc::new(m), &ff).expect("the picture");
        // what a frame writes, and never a roster name in it
        let words = |f: usize| -> Vec<String> {
            let (_, log) = pic.frame_logged(f);
            let labels = log.boxes.into_iter().filter(|b| b.kind == Kind::Label);
            let words: Vec<String> = labels.map(|b| b.info).collect();
            let key = words.iter().find(|w| ["VOICE", "HORN"].contains(&w.as_str()));
            assert_eq!(key, None, "frame {f}: {words:?}");
            words
        };
        // (the top bar has room for eight letters: the shown name's short form where it is longer)
        let balls = usize::from(ff.bar.balls);
        for (f, what, room) in [(0, "the line-up card", false), (turn, "the top bar", true)] {
            let words = words(f);
            for name in ["MIC", "FRENCH HORN"] {
                let short = short_team_name(name, balls);
                let written = |w: &String| w == name || (room && *w == short);
                assert!(words.iter().any(written), "{what} says no {name}: {words:?}");
            }
        }
        let photo = (ko..pic.nf())
            .step_by(10)
            .map(words)
            .find(|words| words.iter().any(|w| w.ends_with("WINS")))
            .expect("the winner photo");
        // (in one line, or in two where the name is long)
        let whole = format!("{shown} WINS");
        let written = |w: &String| w == shown || *w == whole;
        assert!(photo.iter().any(written), "the photo says no {shown}: {photo:?}");
    }
}

/// The sample's picture built twice draws the same bytes, in any order and on every call: the line-up card, a turn,
/// the K.O. and the last frame.
#[test]
fn frames_repeat() {
    let ff = FightFile::parse(SAMPLE).expect("the sample");
    let seed = ff.seed.expect("the sample's seed");
    let build = || {
        let m = bar_match(&ff, seed).expect("the sample's match");
        build_bar_picture(Arc::new(m), &ff).expect("the sample's picture")
    };
    let (a, b) = (build(), build());
    assert!(a.art() == b.art(), "the art differs between two builds");
    let frames = [0, 450, 900, 1500, 1586, 1829];
    let first: Vec<Vec<u8>> = frames.iter().map(|&f| a.frame(f).data).collect();
    for (&f, bytes) in frames.iter().zip(&first).rev() {
        assert!(b.frame(f).data == *bytes, "frame {f} differs between two builds");
        assert!(a.frame(f).data == *bytes, "frame {f} differs when drawn again");
    }
}

/// A file that is not this match's, or not a Bar Fight, is refused in words.
#[test]
fn refuses_what_does_not_belong() {
    let ff = FightFile::parse(SAMPLE).expect("the sample");
    let m = Arc::new(bar_match(&ff, ff.seed.expect("a seed")).expect("the sample's match"));
    let mut boxing = ff.clone();
    boxing.game = Game::Boxing;
    let e = build_bar_picture(Arc::clone(&m), &boxing)
        .err()
        .expect("a boxing file is refused");
    assert_eq!(e.to_string(), "game: this is a boxing fight, not a Bar Fight");
    let mut swapped = ff.clone();
    swapped.fighters.reverse();
    let e = build_bar_picture(Arc::clone(&m), &swapped)
        .err()
        .expect("the corners swapped are refused");
    assert_eq!(
        e.to_string(),
        "the match is TRUMPET vs TUBA with 3 a side, cover 0.5 and mix 0.5, but the fight file is TUBA vs TRUMPET \
         with 3 a side, cover 0.5 and mix 0.5, so they do not belong together"
    );
    let mut more = ff;
    more.bar.balls = 4;
    let e = build_bar_picture(m, &more).err().expect("another team size is refused");
    assert!(e.to_string().contains("3 a side"), "{e}");
}
