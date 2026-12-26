//! Unit tests of the ring renderer and the scene on the example episode drawn with the default look for both
//! fighters.

use std::sync::{Arc, OnceLock};

use bf_core::fightfile::{FightFile, Opening};
use bf_core::recording::Recording;
use bf_core::roster::{FighterCfg, parse_roster};
use bf_core::show::Show;
use bf_testdata::{reference, repo_root};

use super::{Picture, PictureCtx, PictureError};
use crate::config::safe_overshoot;
use crate::img::Img;
use crate::look::{DefaultLook, Look};
use crate::scene;
use crate::sprite::Mesh;

fn fighter(name: &str) -> FighterCfg {
    let path = repo_root().join("studio/crates/bf-content/data/roster.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let roster = parse_roster(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    roster
        .into_iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("{name} is not in the roster"))
}

fn mesh(pp: &str) -> Mesh {
    let path = repo_root().join(format!("studio/crates/bf-content/data/models/{pp}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    Mesh::from_json(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// What a picture of the example episode is built from.
struct Parts {
    rec: Arc<Recording>,
    ff: FightFile,
    show: Show,
    cfg: [FighterCfg; 2],
}

fn parts() -> Parts {
    let rec = Recording::read(&reference("fights/flute_vs_trombone/ep392.bfrec")).expect("the recording reads");
    let path = repo_root().join("studio/fights/flute_vs_trombone.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let ff = FightFile::parse(&text).expect("the fight file parses");
    let show = Show::new(&rec, &ff).expect("the episode has a K.O.");
    let cfg = [fighter(&show.names[0]), fighter(&show.names[1])];
    Parts {
        rec: Arc::new(rec),
        ff,
        show,
        cfg,
    }
}

fn build(q: Parts, looks: [Box<dyn Look>; 2]) -> Result<Picture, PictureError> {
    let meshes = [mesh(&q.cfg[0].pp), mesh(&q.cfg[1].pp)];
    Picture::new(q.rec, &q.ff, q.show, [&q.cfg[0], &q.cfg[1]], meshes, looks)
}

fn default_looks() -> [Box<dyn Look>; 2] {
    [Box::new(DefaultLook), Box::new(DefaultLook)]
}

/// The example episode with the default look for both fighters.
fn picture() -> &'static Picture {
    static PICTURE: OnceLock<Picture> = OnceLock::new();
    PICTURE.get_or_init(|| build(parts(), default_looks()).expect("the picture builds"))
}

/// The requester's comment lifts out of the breaking card, stands at the top through the count, then flies to their
/// sign in the crowd. It is filed for the safe-zone check where it stands: a wide one would stick out on its way.
#[test]
fn a_requesters_comment_is_filed_where_it_stands() {
    let mut q = parts();
    let comment = "my money is on the big one, no question at all, it would win every single time";
    q.ff.picture.effects = "bold".to_string();
    q.ff.picture.opening = Some(Opening {
        together: true,
        requested_by: vec!["@sample_one".to_string()],
        count: 12,
        comment: comment.to_string(),
        ..Opening::default()
    });
    let pic = build(q, default_looks()).expect("the picture builds");
    let g = &pic.ctx().show.grid;
    let at = |t: f64| (t * f64::from(g.fps)) as usize;
    let mut stood = 0;
    for f in at(g.t_doors.0)..at(g.t_fight + 2.0) {
        let (_, log) = pic.frame_logged(f);
        for b in log.boxes.iter().filter(|b| b.info == comment.to_uppercase()) {
            let over = safe_overshoot(b.x0, b.y0, b.x1, b.y1);
            assert_eq!(over, 0, "frame {f}: the comment sticks out by {over} pixels");
            stood += 1;
        }
    }
    assert!(stood > at(g.beat), "it stands through the count: {stood} frames");
}

/// Every 30th frame: the ring, the balls and the shards stay in focus.
#[test]
fn the_subjects_stay_in_focus() {
    let pic = picture();
    for f in (0..pic.nf()).step_by(30) {
        let worst = pic
            .focus_points(f)
            .into_iter()
            .fold((0.0, String::new()), |m, q| if q.0 > m.0 { q } else { m });
        assert_eq!(worst.0, 0.0, "frame {f}: {} is out of focus", worst.1);
    }
}

/// Bad input is an error in words, not a panic.
#[test]
fn a_picture_that_cannot_be_built_says_why() {
    let message = |r: Result<Picture, PictureError>| match r {
        Ok(_) => panic!("the picture was built"),
        Err(e) => e.to_string(),
    };
    // the roster entries the wrong way round
    let mut q = parts();
    q.cfg.swap(0, 1);
    assert_eq!(
        message(build(q, default_looks())),
        "the roster entry given for fighter 0 is TROMBONE's, not FLUTE's"
    );
    // a recording without the rings
    let mut q = parts();
    let mut rec = (*q.rec).clone();
    rec.arrays.remove("WAVES");
    q.rec = Arc::new(rec);
    assert_eq!(
        message(build(q, default_looks())),
        "the recording has no WAVES list with one entry a frame"
    );
    // a hit without what hit
    let mut q = parts();
    let mut rec = (*q.rec).clone();
    let at = rec
        .events
        .iter()
        .position(|e| e.kind == "hit")
        .expect("the fight has a hit");
    rec.events[at].fields.truncate(4);
    let when = rec.events[at].t;
    q.rec = Arc::new(rec);
    assert_eq!(
        message(build(q, default_looks())),
        format!("event {at} (hit, at {when:.3} s) is not [t, 'hit', attacker 0 or 1, victim, damage, x, y, what hit]")
    );
    // a show of another fight
    let mut q = parts();
    q.show.t_ko += 1.0;
    assert_eq!(
        message(build(q, default_looks())),
        "the show was not made from this recording (its K.O. differs)"
    );
    // a model without faces
    let q = parts();
    let meshes = [mesh(&q.cfg[0].pp), Mesh { faces: Vec::new() }];
    let r = Picture::new(q.rec, &q.ff, q.show, [&q.cfg[0], &q.cfg[1]], meshes, default_looks());
    assert_eq!(message(r), "TROMBONE's model has no faces");
}

/// `upscale3` is nearest neighbour: every pixel becomes a 3 x 3 block.
#[test]
fn upscale3_repeats_every_pixel() {
    let small: Img<u8> = Img::from_vec(2, 2, 3, (0..12).collect());
    let big = super::upscale3(&small);
    assert_eq!((big.w, big.h, big.c), (6, 6, 3));
    for y in 0..6 {
        for x in 0..6 {
            assert_eq!(big.px(x, y), small.px(x / 3, y / 3), "({x}, {y})");
        }
    }
}

/// A look that notes the side and the roster entry its `setup` saw.
#[derive(Default)]
struct SetupSpy {
    seen: Vec<(usize, String)>,
}

impl Look for SetupSpy {
    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.seen.push((k, p.cfg[k].name.clone()));
    }
}

#[test]
fn setup_as_is_setup_for_a_look_that_reads_no_numbers() {
    // the trait's default for `Look(P, k)` made with another fighter's numbers: the look's own setup for side k
    let p = picture().ctx();
    let mut spy = SetupSpy::default();
    spy.setup_as(p, 1, &p.cfg[0]);
    spy.setup(p, 0);
    assert_eq!(spy.seen, [(1, "TROMBONE".to_string()), (0, "FLUTE".to_string())]);
    // DefaultLook too: nothing to do, nothing changes
    let mut d = DefaultLook;
    d.setup_as(p, 0, &p.cfg[1]);
    assert_eq!(d, DefaultLook);
}

#[test]
fn the_context_has_what_the_looks_call() {
    let p = picture().ctx();
    // P.side_ends(s): the posts of each rope side, the ends rope_points runs between
    for s in 0..4 {
        let (a, b) = p.side_ends(s);
        let (ca, cb) = scene::ROPE_SIDES[s];
        assert_eq!((a, b), (scene::CORNERS[ca], scene::CORNERS[cb]));
        let pts = p.rope_points(s, 0.8, 0.0, 15);
        let first = scene::to_world(a[0], a[1], 0.8);
        assert!(
            (pts[0][0] - first[0]).abs() < 1e-12 && (pts[0][2] - first[2]).abs() < 1e-12,
            "side {s}"
        );
    }
    // P.shade is reelkit.lighting.shade
    let cam = p.camera(10.0);
    let l = p.lights(10.0, &cam);
    let (nrm, ctr, base) = ([[0.0, 1.0, 0.0]], [[0.0, 0.5, 0.0]], [[200.0, 100.0, 50.0]]);
    assert_eq!(
        p.shade(&l, &nrm, &ctr, &base, None, 0.5, 0.0, 5.0),
        crate::lighting::shade(&l, &nrm, &ctr, &base, None, 0.5, 0.0, 5.0)
    );
    assert_eq!(PictureCtx::HITSTOP, 0.35);
    // TT.WORDS and TT.BALLS: the card's layout, the plain one for this fight file (no opt-ins)
    assert_eq!(p.title, crate::title::layout::Layout::plain("FLUTE", "TROMBONE"));
    assert_eq!(picture().card().layout(), &p.title);
}

#[test]
fn the_fight_files_title_opt_ins_reach_the_card() {
    let mut q = parts();
    q.ff.picture
        .title_lines
        .insert("FLUTE".into(), ("SILVER".into(), "FLUTE".into()));
    q.ff.picture.title_balls = Some([[74.0, 250.0, 54.0], [282.0, 396.0, 56.0]]);
    q.ff.picture.middle = Some(("REMATCH".into(), bf_core::fightfile::Middle::Divider));
    let want = crate::title::layout::Layout::new("FLUTE", "TROMBONE", &q.ff.picture).expect("fits");
    let pic = build(q, default_looks()).expect("the picture builds");
    assert_eq!(pic.ctx().title, want);
    assert_eq!(pic.card().layout(), &want);
    assert_eq!(want.balls[0].cx, 74.0);
    assert_eq!(want.words[1].middle.as_ref().map(|m| m.0.as_str()), Some("REMATCH"));
    // a middle word that cannot fit refuses the picture in words
    let mut q = parts();
    q.ff.picture.middle = Some((
        "THE ULTIMATE GRAND FINAL REMATCH".into(),
        bf_core::fightfile::Middle::Divider,
    ));
    let err = build(q, default_looks()).err().expect("refused");
    assert_eq!(
        err.to_string(),
        "MIDDLE 'THE ULTIMATE GRAND FINAL REMATCH' does not fit the diagonal"
    );
}

#[test]
fn the_runs_rows_are_the_recordings() {
    let run = &picture().ctx().run;
    for i in [0, 7, run.last()] {
        for k in 0..2 {
            let p = run.p(i, k);
            assert_eq!(run.row("P", i, k), Some(p.to_vec()), "P[{i}, {k}]");
            assert_eq!(run.row("HP", i, k), run.f("HP", i, k).map(|v| vec![v]), "HP[{i}, {k}]");
        }
        let all = run.frame_values("P", i).expect("P");
        assert_eq!(all.len(), 4);
        assert_eq!([all[2], all[3]], run.p(i, 1));
    }
    assert_eq!(run.row("P", run.last() + 1, 0), None);
    assert_eq!(run.row("NO SUCH KEY", 0, 0), None);
    assert_eq!(
        run.frame_values("WAVES", 0),
        None,
        "a ragged array has its own accessor"
    );
}
