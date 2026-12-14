//! The review wall (UR3, Task 8 of the autopilot plan): three fights of one pair side by side, picked with 1, 2 or
//! 3. Drawn in a harness the size of the workspace, the wall's three pictures made from a sample frame.

use bf_app::fixtures::autopilot;
use bf_app::model::View;
use bf_app::screens::{desk, review};
use bf_app::state::review::WallAction;
use bf_app::state::{Action, ViewModel};
use egui::accesskit::Toggled;
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{REF, gpu, wgpu_setup};
use crate::requests::{Slot, view_harness};

const WORK: (f32, f32) = (1440.0, 836.0);

/// The wall's three pictures as the app would have them: a sample frame each.
fn textures(ctx: &Context, vm: &ViewModel) -> [TextureHandle; 3] {
    [0, 1, 2].map(|i| {
        let f = autopilot::wall_frame(vm, i);
        let image = ColorImage::from_rgb([f.w as usize, f.h as usize], &f.rgb);
        ctx.load_texture(format!("wall {i}"), image, TextureOptions::NEAREST)
    })
}

/// The wall in the workspace, with pictures when `pictures`.
fn wall<'a>(size: (f32, f32), vm: ViewModel, pictures: bool) -> Harness<'a, Slot> {
    let mut made: Option<[TextureHandle; 3]> = None;
    let frames = vm.clone();
    view_harness(size, vm, move |ui, vm, out| {
        if pictures && made.is_none() {
            made = Some(textures(ui.ctx(), &frames));
        }
        let shown = match &made {
            Some(t) => [Some(&t[0]), Some(&t[1]), Some(&t[2])],
            None => [None, None, None],
        };
        review::show(ui, vm, shown, out);
    })
}

fn has(harness: &Harness<'_, Slot>, text: &str) -> bool {
    harness.query_all_by_label(text).next().is_some()
}

fn walled(harness: &Harness<'_, Slot>) -> Vec<WallAction> {
    harness
        .state()
        .log
        .iter()
        .filter_map(|a| match a {
            Action::Wall(a) => Some(a.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_wall_draws_three_fights() {
    let _gpu = gpu();
    let mut harness = wall(WORK, autopilot::wall(), true);
    assert!(has(&harness, "Flute vs Tuba"));
    assert!(has(&harness, "Fair · Flute 47% / Tuba 53%"));
    assert!(has(&harness, "Fights 1 to 3 of 14 · pair 1 of 3"));
    let tiles: Vec<_> = (1..=3)
        .map(|n| harness.get_by_label(&format!("Fight {n}")).rect())
        .collect();
    assert!(
        tiles[0].max.x <= tiles[1].min.x && tiles[1].max.x <= tiles[2].min.x,
        "side by side"
    );
    for n in 1..=3 {
        assert!(has(&harness, &format!("Pick {n}")), "Pick {n}");
        assert!(has(&harness, &format!("Fight {n} video")), "its video");
    }
    // the heard tile is told by its outline and named so
    assert_eq!(
        harness.get_by_label("Fight 1").accesskit_node().toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        harness.get_by_label("Fight 2").accesskit_node().toggled(),
        Some(Toggled::False)
    );
    assert!(
        harness
            .query_all_by(|n| {
                n.label().is_some_and(|l| l.contains("lead changes · K.O."))
                    || n.value().is_some_and(|l| l.contains("lead changes · K.O."))
            })
            .next()
            .is_some()
    );
    // the key strip and the next pair (before the buttons below pick and move the wall on)
    assert!(has(&harness, "Sound follows the pointer"));
    assert!(has(&harness, "Next: Alto Sax vs French Horn · ready"));
    // hovering the second tile moves the sound there
    harness.get_by_label("Fight 2").hover();
    harness.run();
    assert_eq!(walled(&harness).last(), Some(&WallAction::Listen(1)));
    // the buttons
    harness.get_by_label("Pick 3").click();
    harness.run();
    for label in ["Three more", "Highlights", "Skip this pair", "Pause all"] {
        harness.get_by_label(label).click();
        harness.run();
    }
    let acts: Vec<WallAction> = walled(&harness)
        .into_iter()
        .filter(|a| !matches!(a, WallAction::Listen(_)))
        .collect();
    assert_eq!(
        acts,
        [
            WallAction::Pick(2),
            WallAction::More,
            WallAction::Highlights,
            WallAction::Skip,
            WallAction::PauseAll
        ]
    );
    // no pictures yet: the tiles are raised boxes, still named
    let harness = wall(WORK, autopilot::wall(), false);
    assert!(has(&harness, "Fight 1 video"));
    // an uneven pair says the share it was made at
    let mut vm = autopilot::wall();
    vm.autopilot.book.run.as_mut().unwrap().pairs[0].uneven = Some((1, 0.63));
    let harness = wall(WORK, vm, false);
    assert!(has(
        &harness,
        "Uneven · Tuba wins 63%. You ticked it, so it was made at that share."
    ));
    // nothing on the wall
    let mut vm = autopilot::wall();
    vm.review = Default::default();
    let mut harness = wall(WORK, vm, false);
    assert!(has(&harness, review::NOTHING));
    harness.get_by_label("Open Autopilot").click();
    harness.run();
    assert_eq!(harness.state().log.last(), Some(&Action::Go(View::Autopilot)));
}

/// The whole window, as the app draws it: the desk frame showing the Review view, with the three pictures.
#[test]
fn review_matches() {
    let _gpu = gpu();
    let vm = autopilot::wall();
    let frames = vm.clone();
    let mut made: Option<[TextureHandle; 3]> = None;
    let mut harness = Harness::builder()
        .with_size(egui::Vec2::new(REF.0, REF.1))
        .with_pixels_per_point(1.0)
        .with_render_cursor(false)
        .wgpu_setup(wgpu_setup())
        .with_context_setup(bf_app::theme::install)
        .build_ui_state(
            move |ui, vm: &mut ViewModel| {
                let ctx = ui.ctx().clone();
                if made.is_none() {
                    made = Some(textures(&ctx, &frames));
                }
                let t = made.as_ref().unwrap();
                let mut root = egui::Ui::new(
                    ctx.clone(),
                    egui::Id::unique("review root"),
                    egui::UiBuilder::new().max_rect(ctx.content_rect()),
                );
                let wall = [Some(&t[0]), Some(&t[1]), Some(&t[2])];
                desk::show(&mut root, vm, None, None, wall, &mut Vec::new());
            },
            vm,
        );
    harness.run();
    harness.snapshot("review_1440x900");
}
