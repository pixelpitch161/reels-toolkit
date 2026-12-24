//! From a fight to its picture: the kit's `kit.picture` module for one episode, with the content of this app.
//!
//! [`build_picture`] is what the app's preview and the render job call: it checks the fight file against what
//! this app has ([`validate`]), derives the show from the recording, gathers the two fighters' roster entries,
//! models and looks ([`look_for`]) and builds the [`Picture`]. Everything a fight file or a recording can do
//! wrong comes back as a [`ContentError`]; so does a panic while the picture is built (the looks' `setup` and
//! the effects build run there), which is caught here as [`crate::build_soundtrack`] catches the sound code's.
//!
//! [`title_preview`] draws the VS title card of a fight file alone, before any fight exists.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_core::roster::FighterCfg;
use bf_core::show::Show;
use bf_picture::Rgb8;
use bf_picture::boxlook::BallArt;
use bf_picture::config::{H, W};
use bf_picture::look::Look;
use bf_picture::ring::venue::Kind;
use bf_picture::ring::{Picture, PictureError, own_cover};
use bf_picture::sprite::Mesh;
use bf_picture::title::layout::Layout;
use bf_picture::title::walk::big_balls;
use bf_picture::title::{CardLook, TitleCard};

use crate::error::ContentError;
use crate::fighters::look_for;
use crate::registry::{name_status, roster};
use crate::soundtrack::validate;

/// The model file of the fighter `name`, as the export tool's `models` wrote it (`data/models/<NAME>.json`), for
/// the fighters whose look is ported: its folder's `MESH`.
fn model_json(name: &str) -> Option<&'static str> {
    crate::fighters::mesh_json(name)
}

/// The roster entry and the model of the fighter `name` on side `k` wearing its colour design `design` (0: none;
/// the painted model then, [`crate::designs`]), or the error that this app has none.
pub(crate) fn fighter(name: &str, k: usize, design: u32) -> Result<(&'static FighterCfg, Mesh), ContentError> {
    let missing = || ContentError::field(format!("fighters[{k}]"), format!("{name} has no look yet"));
    let cfg = roster().iter().find(|f| f.name == name).ok_or_else(missing)?;
    let json = model_json(&cfg.name).ok_or_else(missing)?;
    if let Some(painted) = crate::designs::painted(&cfg.name, design) {
        return Ok((cfg, painted));
    }
    let mesh = Mesh::from_json(json)
        .map_err(|e| ContentError::Picture(PictureError::Mesh(format!("{name}'s model cannot be read: {e}"))))?;
    Ok((cfg, mesh))
}

/// The two fighters of `show` as `ff` has them drawn: each one's roster entry, its model and its look, wearing
/// the colour design `picture.designs` names for its corner.
#[allow(clippy::type_complexity)]
fn cast(
    show: &Show,
    ff: &FightFile,
) -> Result<([&'static FighterCfg; 2], [Mesh; 2], [Box<dyn Look>; 2]), ContentError> {
    let d = ff.picture.designs;
    let [(cfg0, mesh0), (cfg1, mesh1)] = [fighter(&show.names[0], 0, d[0])?, fighter(&show.names[1], 1, d[1])?];
    let mut looks = [look_for(&show.names[0]), look_for(&show.names[1])];
    for (k, look) in looks.iter_mut().enumerate() {
        crate::designs::dress(look.as_mut(), &show.names[k], d[k]);
        look.form(ff.form(k));
    }
    Ok(([cfg0, cfg1], [mesh0, mesh1], looks))
}

/// The model the app shows the roster fighter `name` with: its newest colour design's
/// ([`crate::designs::latest_design`]), else its own ([`mesh`]).
fn worn_mesh(name: &str) -> Option<Mesh> {
    crate::designs::painted(name, crate::designs::latest_design(name)).or_else(|| mesh(name))
}

/// The model of the roster fighter `name` (the mesh its sprites are drawn from), or `None` for a fighter whose
/// model is not in this app or a name that is not in the roster.
pub fn mesh(name: &str) -> Option<Mesh> {
    let cfg = roster().iter().find(|f| f.name == name)?;
    Mesh::from_json(model_json(&cfg.name)?).ok()
}

/// A roster fighter's ball art for the Boxing look kit ([`bf_picture::boxlook`]), wearing colour design `design`
/// (0: none): its model, roster colours and view (yaw centre, yaw swing, roll), and its look dressed in the
/// design, with the same steps as [`build_picture`] casts a fighter ([`fighter`], the roster's `view`,
/// [`look_for`], `designs::dress`). The look's `setup` is not called: the kit reads only its fixed answers.
///
/// # Errors
/// [`ContentError::FightFile`] for a fighter this app has no look for, or a design it does not have;
/// [`ContentError::Picture`] for a model that cannot be read or a roster entry without a view.
pub fn ball_art(name: &str, design: u32) -> Result<BallArt, ContentError> {
    if design > 0 && crate::designs::painted(name, design).is_none() {
        return Err(ContentError::field(
            "picture.designs",
            format!("{name} has no colour design {design}"),
        ));
    }
    let (cfg, mesh) = fighter(name, 0, design)?;
    let v: Vec<f64> = cfg
        .raw
        .get("view")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
        .unwrap_or_default();
    let [yaw, swing, roll] = v[..] else {
        return Err(ContentError::Picture(PictureError::Roster(format!(
            "{} has no view (yaw, swing, roll) in the roster",
            cfg.name
        ))));
    };
    let mut look = look_for(name);
    crate::designs::dress(look.as_mut(), name, design);
    Ok(BallArt {
        look,
        mesh,
        color: cfg.color,
        dark: cfg.dark,
        view: (yaw, swing, roll),
    })
}

/// What a caught panic said.
pub(crate) fn panic_text(payload: Box<dyn Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(text) => *text,
        Err(payload) => match payload.downcast::<&'static str>() {
            Ok(text) => (*text).to_string(),
            Err(_) => "the picture code stopped without a message".to_string(),
        },
    }
}

/// The picture of the fight `rec` under the fight file `ff`: every frame of its video, drawn on demand
/// ([`Picture::frame`], [`Picture::frame_reported`]). The picture is `Send + Sync` and a frame is a pure function
/// of its number, so the preview and the render job draw frames in any order on any number of threads and get
/// the same bytes on every PC.
///
/// # Errors
/// - [`ContentError::FightFile`]: what [`validate`] refuses, or a fighter whose look is not in this app.
/// - [`ContentError::Show`]: the fight has no K.O., or the recording is not this fight file's fight.
/// - [`ContentError::Picture`]: the recording lacks something the picture reads, or holds values the picture
///   code cannot use (a panic while the picture is built is caught and reported here too).
pub fn build_picture(rec: Arc<Recording>, ff: &FightFile) -> Result<Picture, ContentError> {
    validate(ff)?;
    let show = Show::new(&rec, ff)?;
    crate::designs::check(ff)?;
    let (cfg, meshes, looks) = cast(&show, ff)?;
    let built = catch_unwind(AssertUnwindSafe(|| Picture::new(rec, ff, show, cfg, meshes, looks)));
    match built {
        Ok(result) => result.map_err(ContentError::Picture),
        Err(payload) => Err(ContentError::Picture(PictureError::Recording(format!(
            "the picture could not be built: {}",
            panic_text(payload)
        )))),
    }
}

/// The model of the fighter whose name the VS card shows, in its newest colour design, and the yaw and roll it is seen
/// at; `None` if there is no such fighter in the roster.
pub(crate) fn portrait(name: &str) -> Option<(Mesh, f64, f64)> {
    let cfg = roster().iter().find(|f| f.name == name)?;
    let (yaw, roll) = view(cfg).ok()?;
    let worn = crate::designs::painted(name, crate::designs::latest_design(name)).or_else(|| mesh(name))?;
    Some((worn, yaw, roll))
}

/// The yaw and the roll of the fighter's view (`view[0]` and `view[2]` of its roster entry), as the picture reads
/// them.
pub(crate) fn view(cfg: &FighterCfg) -> Result<(f64, f64), ContentError> {
    let v: Vec<f64> = cfg
        .raw
        .get("view")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
        .unwrap_or_default();
    match v[..] {
        [yaw, _, roll] => Ok((yaw, roll)),
        _ => Err(ContentError::Picture(PictureError::Roster(format!(
            "{} has no view (yaw, swing, roll) in the roster",
            cfg.name
        )))),
    }
}

/// The VS title card of the fight file `ff` before any fight exists: the card on its cover frame
/// ([`TitleCard::cover_frame`]) over a black 360 x 640 picture, built from [`Show::placeholder`] with the fighters'
/// roster colours, models and looks ([`look_for`], whose title hooks need nothing from a fight), the file's
/// series tag and its title opt-ins (`picture.title_lines`, `title_balls`, `middle`). The card reads only the grid, the names and the tag, so this is the card the picture of any fight
/// of this file draws on that frame (there over the dimmed arena instead of over black).
///
/// A pure function of the fight file: the same file gives the same bytes on every call and every PC, on any
/// thread. Each call builds the card anew (both panels, both close-up sprites) and draws one frame; nothing is
/// kept between calls.
///
/// # Errors
/// - [`ContentError::FightFile`]: what `FightFile::validate` refuses (with this app's fighter names), or a fighter
///   whose look is not in this app. The theme and the music are not read: [`validate`] checks those.
/// - [`ContentError::Picture`]: a fighter's model or roster view cannot be read, the card's panel pattern for a
///   fighter is not ported, the middle word does not fit or a ball is too big for its close-up
///   ([`PictureError::Title`]), or the card code panicked (caught here).
pub fn title_preview(ff: &FightFile) -> Result<Rgb8, ContentError> {
    ff.validate(&name_status)?;
    let show = Show::placeholder(ff);
    crate::designs::check(ff)?;
    let (cfg, meshes, looks) = cast(&show, ff)?;
    let views = [view(cfg[0])?, view(cfg[1])?];
    let drawn = catch_unwind(AssertUnwindSafe(|| {
        // the fight file's title opt-ins (two-line names, moved balls, a middle word), as the picture's card has
        let layout = Layout::new(&show.names[0], &show.names[1], &ff.picture)?;
        // the Main Event and its remaster have cards of their own, with bigger balls
        let own = matches!(Kind::from_word(&ff.picture.venue), Some(Kind::Main | Kind::Remaster));
        let layout = if own { big_balls(layout) } else { layout };
        let card = TitleCard::with_layout(
            &show,
            cfg.map(|c| c.color.map(f64::from)),
            cfg.map(|c| c.dark.map(f64::from)),
            [0, 1].map(|k| CardLook {
                look: &*looks[k],
                mesh: &meshes[k],
                yaw: views[k].0,
                roll: views[k].1,
            }),
            ff.series_tag.as_deref(),
            layout,
        )?;
        // the opening's hooks, as the picture's card has them
        let card = match ff.opening() {
            Some(o) => {
                let col = cfg.map(|c| c.color.map(f64::from));
                let names = [show.names[0].clone(), show.names[1].clone()];
                card.with_opening(bf_picture::bold::opening::OpeningFx::new(o, &names, col))
            }
            None => card,
        };
        if own {
            let col = cfg.map(|c| c.color.map(f64::from));
            let names = [show.names[0].clone(), show.names[1].clone()];
            let cover = own_cover(&ff.picture.venue, &ff.picture.venue_mood, card, &names, col);
            return Ok(cover.expect("an arena with its own card"));
        }
        // a fight with the bold effects has the bold card (no ring under a preview: no landing)
        let card = if ff.bold() {
            card.into_bold(ff.picture.shard_seed, None)
        } else {
            card
        };
        let mut img = Rgb8::new(W, H, 3);
        card.draw(&mut img, card.cover_frame() as f64 / f64::from(show.grid.fps));
        Ok(img)
    }));
    match drawn {
        Ok(result) => result.map_err(|e| ContentError::Picture(PictureError::Title(e))),
        Err(payload) => Err(ContentError::Picture(PictureError::Recording(format!(
            "the title card could not be drawn: {}",
            panic_text(payload)
        )))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::starter;

    fn black_share(img: &Rgb8) -> f64 {
        let black = img.data.chunks(3).filter(|p| p.iter().all(|&v| v == 0)).count();
        black as f64 / (img.w * img.h) as f64
    }

    #[test]
    fn the_title_preview_is_the_card() {
        let ff = starter("FLUTE", "TROMBONE").expect("the starter");
        let a = title_preview(&ff).expect("the preview");
        assert_eq!((a.w, a.h, a.c), (360, 640, 3));
        assert_eq!(
            title_preview(&ff).expect("the preview again").data,
            a.data,
            "two calls, the same bytes"
        );
        let swapped = starter("TROMBONE", "FLUTE").expect("the swapped starter");
        let b = title_preview(&swapped).expect("the swapped preview");
        assert_eq!((b.w, b.h, b.c), (360, 640, 3));
        assert_ne!(a.data, b.data, "the swapped order is another card");
        for img in [&a, &b] {
            assert!(black_share(img) < 0.10, "{:.1} % black", black_share(img) * 100.0);
        }
    }

    #[test]
    fn the_title_preview_is_the_pictures_card() {
        // the episode's own picture draws the same card on its cover frame
        let ff = FightFile::parse(include_str!("../../../fights/flute_vs_trombone.toml")).expect("the episode");
        let rec = Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec")).expect("ep392");
        let pic = build_picture(Arc::new(rec), &ff).expect("the picture");
        let mut want = Rgb8::new(360, 640, 3);
        let card = pic.card();
        card.draw(&mut want, card.cover_frame() as f64 / 30.0);
        assert_eq!(title_preview(&ff).expect("the preview").data, want.data);
    }

    #[test]
    fn the_preview_of_an_arena_with_a_card_of_its_own_is_its_cover_frame() {
        for venue in ["main_event", "remaster"] {
            preview_is_cover(venue);
        }
    }

    /// With a requester's card, and as it is without one; in two moods.
    fn preview_is_cover(venue: &str) {
        let mut ff = FightFile::parse(include_str!("../../../fights/flute_vs_trombone.toml")).expect("the episode");
        ff.picture.venue = venue.into();
        let rec =
            Arc::new(Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec")).expect("ep392"));
        let mut seen = Vec::new();
        for (mood, asked) in [("purple", false), ("ice_blue", true)] {
            ff.picture.venue_mood = mood.into();
            if asked {
                ff.picture.opening = Some(bf_core::fightfile::Opening {
                    together: true,
                    question: true,
                    requested_by: vec!["maya.plays".into()],
                    comment: "flute wins".into(),
                    ..Default::default()
                });
            }
            let pic = build_picture(rec.clone(), &ff).expect("the picture");
            let want = pic.frame(pic.card().cover_frame());
            let have = title_preview(&ff).expect("the preview");
            assert_eq!(have.data, want.data, "{venue} {mood}");
            seen.push(have.data);
        }
        assert_ne!(seen[0], seen[1]);
    }

    /// A fight in `venue`: a trombone, whose moustache is painted on the other ball on the card.
    fn fight_in(venue: &str) -> (Arc<Recording>, FightFile) {
        let mut ff = FightFile::parse(include_str!("../../../fights/flute_vs_trombone.toml")).expect("the episode");
        ff.picture.venue = venue.into();
        ff.picture.effects = "bold".into();
        let rec = Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec")).expect("ep392");
        (Arc::new(rec), ff)
    }

    #[test]
    fn the_last_frame_leads_to_the_first() {
        for venue in ["main_event", "remaster"] {
            loops(venue);
        }
    }

    fn loops(venue: &str) {
        let (rec, ff) = fight_in(venue);
        let pic = build_picture(rec, &ff).expect("the picture");
        // how many pixels change clearly from one frame to another, but for the left name, which has just slammed in
        let changed = |a: &Rgb8, b: &Rgb8| {
            let far = |y: usize, x: usize| (0..3).any(|c| a.px(x, y)[c].abs_diff(b.px(x, y)[c]) > 40);
            (240..H).map(|y| (0..W).filter(|&x| far(y, x)).count()).sum::<usize>()
        };
        let [before, last, first, next] = [pic.nf() - 2, pic.nf() - 1, 0, 1].map(|f| pic.frame(f));
        let (seam, step) = (
            changed(&last, &first),
            changed(&before, &last).max(changed(&first, &next)),
        );
        assert!(
            seam < 2 * step + 400,
            "{venue}: {seam} pixels change over the seam, {step} between the frames beside it"
        );
    }

    #[test]
    fn a_frame_is_the_same_on_every_thread() {
        for venue in ["main_event", "remaster"] {
            same_on_threads(venue);
        }
    }

    fn same_on_threads(venue: &str) {
        let (rec, ff) = fight_in(venue);
        let pic = build_picture(rec.clone(), &ff).expect("the picture");
        // another picture of the fight, whose frames are drawn at the same time and in another order
        let other = build_picture(rec, &ff).expect("the picture again");
        let at = [40, 300, 1500];
        std::thread::scope(|s| {
            let drawn: Vec<_> = at
                .iter()
                .rev()
                .map(|&f| {
                    (
                        f,
                        s.spawn({
                            let o = &other;
                            move || o.frame(f)
                        }),
                    )
                })
                .collect();
            for (f, d) in drawn {
                assert!(
                    d.join().expect("a frame").data == pic.frame(f).data,
                    "{venue} frame {f}"
                );
            }
        });
    }

    #[test]
    fn every_name_has_room_on_the_signs_and_on_the_scoreboard() {
        for f in roster() {
            let name = bf_core::roster::shown_name(&f.name);
            let holds = |special: &str| {
                bf_picture::ring::sign_holds(name, special) && bf_picture::ring::score_holds(name, special)
            };
            assert!(holds(""), "{name}");
            for form in 1..=3 {
                for a in [&f.unlock1, &f.unlock2, &f.low] {
                    let special = bf_core::roster::shown_move(&f.name, form, &a.name);
                    assert!(holds(special), "{name}: {special}");
                }
            }
        }
    }

    #[test]
    fn the_ported_fighters_have_models() {
        for name in crate::PORTED {
            let m = mesh(name).unwrap_or_else(|| panic!("{name} has no model"));
            assert_eq!(Some(m), fighter(name, 0, 0).ok().map(|(_, m)| m), "{name}");
        }
        // a roster fighter's model is its folder's; a name outside the roster has none
        for f in roster() {
            assert_eq!(
                mesh(&f.name).is_some(),
                crate::fighters::mesh_json(&f.name).is_some(),
                "{}",
                f.name
            );
        }
        for name in ["KAZOO", "", "flute", "NOT A FIGHTER"] {
            assert!(mesh(name).is_none(), "{name:?}");
        }
    }

    #[test]
    fn a_fighter_without_a_look_has_no_preview() {
        // every roster fighter whose model is not in the app yet (found at run time: none once all are ported)
        // has no preview, in words; a name outside the roster has none either
        let mut base = starter("FLUTE", "TROMBONE").expect("the starter");
        // the second fighter changes below: nothing of the file may name TROMBONE
        base.music.roles.clear();
        base.music.lines.clear();
        base.music.solos.clear();
        base.music.title_hits.clear();
        base.pair_rules.clear();
        let lookless: Vec<&str> = roster()
            .iter()
            .map(|f| f.name.as_str())
            .filter(|n| mesh(n).is_none())
            .collect();
        for name in &lookless {
            let mut ff = base.clone();
            ff.fighters[1] = name.to_string();
            let err = title_preview(&ff).expect_err("no model, no preview");
            assert!(
                err.to_string().contains(&format!("{name} has no look yet")),
                "{name}: {err}"
            );
        }
        let mut ff = base.clone();
        ff.fighters[1] = "KAZOO".to_string();
        assert!(title_preview(&ff).is_err());
        // and every fighter the app offers has one (with FLUTE on the other side)
        for name in crate::PORTED.iter().filter(|&&n| n != "FLUTE") {
            let mut ff = base.clone();
            ff.fighters[1] = name.to_string();
            assert!(title_preview(&ff).is_ok(), "{name}");
        }
    }
}
