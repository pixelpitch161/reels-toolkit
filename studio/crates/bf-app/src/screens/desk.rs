//! The desk frame (UR1, Task 8): the regions, the toolbar, the status bar, the keys, and the drawer frame with
//! its scrim. The app draws every view in it (Task 16): the toolbar, the notice strip (34 tall under the toolbar,
//! only while there is a notice) and the status bar are shared; the desk fills the middle with its regions, Episodes
//! and Settings with their screen in one workspace.
//!
//! The regions at 1440 x 900: the toolbar 40 tall at the top and the status bar 24 at the foot; the recipe 330 wide
//! on the left between them; the timeline 180 tall under the stage and the right panel (300 while the Music row is
//! open); the stage column 440 wide with the video at 337 x 600; the right panel the rest. Each region calls its slot
//! (`recipe::show`, `cards::show`, `recipe::roster`, `more::show`, `stage::show`, `timeline::show`), so the screens
//! of Tasks 9 to 15 show up without this file changing. Panels touch with 1 px `LINE_SOFT` dividers.
//!
//! Theatre (`DeskView::theatre`): the stage takes the window between the toolbar and the timeline, which keeps only
//! its transport row, so the video plays large; the recipe and the right panel are not drawn.
//!
//! A drawer (`DeskView::drawer`) is an `Area` 810 wide over the right panel, from the toolbar to the status bar, its
//! body drawn by the drawer's slot (`requests::show`, `post::show`, `queue_drawer::show`). A scrim covers the rest
//! of the stage, the right panel and the timeline from the recipe's edge; a click on it closes the drawer.
//!
//! A Stage Dive's setup sheet (`DeskView::sheet`) is drawn by `match_sheet::show` over the whole desk between the
//! toolbar and the status bar, with its own scrim.

use egui::accesskit::Role;
use egui::{
    Align, Area, CentralPanel, Color32, Context, Frame as Fill, Id, Key, Label, Layout, Margin, Modifiers, Order,
    Panel, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use crate::model::View;
use crate::model::desk::{Drawer, RecipeRow, RightPanel};
use crate::model::requests::{Answers, Pair, RequestState};
use crate::model::shortlist::SearchState;
use crate::screens::{
    autopilot, cards, episodes, match_sheet, more, post, queue_drawer, recipe, requests, review, settings, shell,
    stage, timeline,
};
use crate::state::{Action, ViewModel};
use crate::theme::{
    CONTROL_H, DESK_TIMELINE_H, DESK_TIMELINE_MUSIC_H, DRAWER_W, FAINT, GROUND, HOVER, LINE, LINE_SOFT, MUTED,
    ON_LIGHT, PANEL, RADIUS, RAISED, RECIPE_W, STAGE, STAGE_COL_W, STATUS_H, TEXT, TOOLBAR_H, TRANSPORT_H, body,
    section, small, value,
};
use crate::widgets::buttons::{self, focus_ring};
use crate::wording;

/// The side padding of the toolbar, the notice strip and the status bar.
const PAD_X: i8 = 10;
/// The notice strip's height.
pub const NOTICE_H: f32 = 34.0;
/// The room above and below the stage's picture and its line: the video is 600 tall at the reference window.
const STAGE_PAD_Y: f32 = 16.0;
/// The scrim over the desk while a drawer is open: `GROUND` at 60 %.
const SCRIM_ALPHA: f32 = 0.6;
/// A keyed button: side padding, the gaps between word, count and key cap, and the key cap's size.
const KEY_PAD_X: f32 = 10.0;
const KEY_GAP: f32 = 6.0;
const CAP_H: f32 = 16.0;
const CAP_PAD_X: f32 = 4.0;

/// Where the regions were drawn, in points. A region not drawn (the recipe and the right panel in Theatre, the
/// desk's regions while Episodes or Settings is shown, the workspace on the desk) is `Rect::NOTHING`; `notice` is
/// `None` while there is no notice, `drawer` while no drawer is open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeskLayout {
    pub toolbar: Rect,
    pub notice: Option<Rect>,
    /// Episodes or Settings.
    pub workspace: Rect,
    pub recipe: Rect,
    pub stage: Rect,
    pub right: Rect,
    pub timeline: Rect,
    pub status: Rect,
    pub drawer: Option<Rect>,
}

/// A panel's fill with `pad_x` at each side.
fn fill(colour: Color32, pad_x: i8) -> Fill {
    Fill::new().fill(colour).inner_margin(Margin::symmetric(pad_x, 0))
}

/// The timeline's height: its transport row alone in Theatre, taller while the Music row is open.
pub fn timeline_height(vm: &ViewModel) -> f32 {
    if vm.desk.theatre {
        TRANSPORT_H + 1.0
    } else if vm.desk.open == Some(RecipeRow::Music) {
        DESK_TIMELINE_MUSIC_H
    } else {
        DESK_TIMELINE_H
    }
}

impl DeskLayout {
    /// Before the first frame: nowhere.
    pub const NONE: DeskLayout = DeskLayout {
        toolbar: Rect::NOTHING,
        notice: None,
        workspace: Rect::NOTHING,
        recipe: Rect::NOTHING,
        stage: Rect::NOTHING,
        right: Rect::NOTHING,
        timeline: Rect::NOTHING,
        status: Rect::NOTHING,
        drawer: None,
    };
}

/// Draws `vm.view` into `ui` (the whole window), with `picture` on the stage when the player has one, `wall` on the
/// review wall (its three players' pictures) and `note` on the status bar's right (`BfApp::status_note`), pushing
/// what the owner does into `out`. Returns where each region went.
pub fn show(
    ui: &mut Ui,
    vm: &ViewModel,
    note: Option<&str>,
    picture: Option<&TextureHandle>,
    wall: [Option<&TextureHandle>; 3],
    out: &mut Vec<Action>,
) -> DeskLayout {
    let theatre = vm.desk.theatre;
    let top = |id: &'static str, size: f32| {
        Panel::top(id)
            .exact_size(size)
            .resizable(false)
            .show_separator_line(false)
    };
    let bottom = |id: &'static str, size: f32| {
        Panel::bottom(id)
            .exact_size(size)
            .resizable(false)
            .show_separator_line(false)
    };
    let side = |panel: Panel, size: f32| panel.exact_size(size).resizable(false).show_separator_line(false);

    let toolbar = top("desk toolbar", TOOLBAR_H)
        .frame(fill(PANEL, PAD_X))
        .show(ui, |ui| toolbar_row(ui, vm, out))
        .response
        .rect;
    let status = bottom("desk status", STATUS_H)
        .frame(fill(GROUND, PAD_X))
        .show(ui, |ui| status_bar(ui, vm, note))
        .response
        .rect;
    let notice = (!vm.notices.is_empty()).then(|| {
        top("desk notice", NOTICE_H)
            .frame(fill(RAISED, PAD_X))
            .show(ui, |ui| shell::notice(ui, vm, out))
            .response
            .rect
    });
    let below_top = notice.unwrap_or(toolbar);
    if vm.view != View::Desk {
        let workspace = CentralPanel::default()
            .frame(fill(PANEL, 0))
            .show(ui, |ui| match vm.view {
                View::Autopilot => autopilot::show(ui, vm, out),
                View::Review => review::show(ui, vm, wall, out),
                View::Episodes => episodes::show(ui, vm, out),
                View::Settings | View::Desk => settings::show(ui, vm, out),
            })
            .response
            .rect;
        let painter = ui.painter();
        let line = Stroke::new(1.0, LINE_SOFT);
        for above in [Some(toolbar), notice].into_iter().flatten() {
            painter.hline(above.x_range(), above.bottom() - 0.5, line);
        }
        return DeskLayout {
            toolbar,
            notice,
            workspace,
            status,
            ..DeskLayout::NONE
        };
    }
    let recipe = if theatre {
        Rect::NOTHING
    } else {
        side(Panel::left("desk recipe"), RECIPE_W)
            .frame(fill(PANEL, 0))
            .show(ui, |ui| recipe::show(ui, vm, out))
            .response
            .rect
    };
    let timeline = bottom("desk timeline", timeline_height(vm))
        .frame(fill(PANEL, 0))
        .show(ui, |ui| timeline::show(ui, vm, out))
        .response
        .rect;
    let (stage, right) = if theatre {
        let stage = CentralPanel::default()
            .frame(fill(STAGE, 0))
            .show(ui, |ui| stage_column(ui, vm, picture))
            .response
            .rect;
        (stage, Rect::NOTHING)
    } else {
        let stage = side(Panel::left("desk stage"), STAGE_COL_W)
            .frame(fill(STAGE, 0))
            .show(ui, |ui| stage_column(ui, vm, picture))
            .response
            .rect;
        let right = CentralPanel::default()
            .frame(fill(PANEL, 0))
            .show(ui, |ui| right_panel(ui, vm, out))
            .response
            .rect;
        (stage, right)
    };

    let painter = ui.painter();
    let line = Stroke::new(1.0, LINE_SOFT);
    for above in [Some(toolbar), notice].into_iter().flatten() {
        painter.hline(above.x_range(), above.bottom() - 0.5, line);
    }
    painter.hline(timeline.x_range(), timeline.top() + 0.5, line);
    if !theatre {
        painter.vline(recipe.right() - 0.5, recipe.y_range(), line);
        painter.vline(stage.right() - 0.5, stage.y_range(), line);
    }

    let drawer = vm.desk.drawer.map(|which| {
        let right_edge = if theatre { stage.max.x } else { right.max.x };
        let left_edge = if theatre { stage.min.x } else { recipe.max.x };
        let x0 = (right_edge - DRAWER_W).max(left_edge);
        let rect = Rect::from_min_max(pos2(x0, below_top.max.y), pos2(right_edge, status.min.y));
        let scrim = Rect::from_min_max(pos2(left_edge, below_top.max.y), pos2(x0, status.min.y));
        drawer_frame(ui.ctx(), vm, which, rect, scrim, out);
        rect
    });
    // A Stage Dive's setup sheet, over the desk between the toolbar and the status bar.
    if vm.desk.sheet.is_some() {
        let full = Rect::from_min_max(pos2(toolbar.min.x, below_top.max.y), pos2(toolbar.max.x, status.min.y));
        match_sheet::show(ui.ctx(), vm, full, out);
    }
    // A request row dragged out of the drawer starts when it is dropped on the recipe.
    if vm.desk.drawer == Some(Drawer::Requests) && !theatre {
        requests::take_dropped_request(ui, recipe, out);
    }

    DeskLayout {
        toolbar,
        notice,
        workspace: Rect::NOTHING,
        recipe,
        stage,
        right,
        timeline,
        status,
        drawer,
    }
}

/// The stage column: `stage::show` with room above and below, so the video is 600 tall at the reference window; in
/// Theatre `stage::show_large`, the video as large as fits.
fn stage_column(ui: &mut Ui, vm: &ViewModel, picture: Option<&TextureHandle>) {
    let column = ui.max_rect().shrink2(vec2(0.0, STAGE_PAD_Y));
    ui.scope_builder(UiBuilder::new().max_rect(column), |ui| {
        if vm.desk.theatre {
            stage::show_large(ui, vm, picture);
        } else {
            stage::show(ui, vm, picture);
        }
    });
}

/// The right panel by `vm.desk.right`: the fight cards, the roster for one corner, or a row's More.
fn right_panel(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    match vm.desk.right {
        RightPanel::Cards => cards::show(ui, vm, out),
        RightPanel::Roster { side } => recipe::roster(ui, vm, side, out),
        RightPanel::More(row) => more::show(ui, vm, row, out),
    }
}

/// The scrim over `scrim` (a click on it closes the drawer) and the drawer in `rect`, its body drawn by its slot.
fn drawer_frame(ctx: &Context, vm: &ViewModel, which: Drawer, rect: Rect, scrim: Rect, out: &mut Vec<Action>) {
    if scrim.width() > 0.0 {
        Area::new(Id::unique("desk scrim"))
            .order(Order::Middle)
            .fixed_pos(scrim.min)
            .constrain(false)
            .show(ctx, |ui| {
                let response = ui.allocate_rect(scrim, Sense::click());
                ui.painter().rect_filled(scrim, 0.0, GROUND.gamma_multiply(SCRIM_ALPHA));
                if response.clicked() {
                    out.push(Action::CloseDrawer);
                }
            });
    }
    Area::new(Id::unique("desk drawer"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(rect);
            // The whole drawer takes the pointer, so nothing under it is clicked through its empty parts.
            ui.interact(rect, Id::unique("desk drawer ground"), Sense::click());
            let painter = ui.painter();
            painter.rect_filled(rect, 0.0, PANEL);
            painter.vline(rect.min.x + 0.5, rect.y_range(), Stroke::new(1.0, LINE));
            let body = Rect::from_min_max(pos2(rect.min.x + 1.0, rect.min.y), rect.max);
            ui.scope_builder(UiBuilder::new().id_salt(which_salt(which)).max_rect(body), |ui| {
                ui.set_min_size(body.size());
                match which {
                    Drawer::Requests => requests::show(ui, vm, out),
                    Drawer::ToPost => post::show(ui, vm, out),
                    Drawer::Queue => queue_drawer::show(ui, vm, out),
                }
            });
        });
}

fn which_salt(which: Drawer) -> &'static str {
    match which {
        Drawer::Requests => "requests drawer",
        Drawer::ToPost => "to post drawer",
        Drawer::Queue => "queue drawer",
    }
}

/// The open requests whose two fighters are in the app (two different ones): the toolbar's "Requests {n}".
pub fn open_requests(vm: &ViewModel) -> usize {
    let answers = Answers::of(&vm.history);
    vm.requests
        .rows
        .iter()
        .filter(|row| matches!(&row.pair, Pair::Fighters(p) if p[0] != p[1]))
        .filter(|row| answers.state_of(row) == RequestState::Open)
        .count()
}

/// What runs in the background, in one line: "Balancing", "Searching 612 checked · 41 fit", "Checking request
/// health 3 of 75", joined with " · "; empty when nothing runs. The health count is of the checks in the desk's game
/// (`HealthView`), so a check in the other game says only "Checking request health".
pub fn background_line(vm: &ViewModel) -> String {
    let mut parts = Vec::new();
    if vm.balance.running.is_some() {
        parts.push("Balancing".to_string());
    }
    if vm.shortlist.state == SearchState::Searching {
        parts.push(format!(
            "Searching {} checked · {} fit",
            wording::thousands(vm.shortlist.checked),
            wording::thousands(u64::from(vm.shortlist.fits_total))
        ));
    }
    let health = &vm.health;
    if health.running.is_some() {
        // counted when it is one of the desk's checks: its game's, or a Stage Dive request's match
        let counted =
            health.running_game == crate::model::health::checked_game(vm.draft.game) || health.running_dive.is_some();
        if counted && health.total > 0 {
            let at = (health.done + 1).min(health.total);
            parts.push(format!("Checking request health {at} of {}", health.total));
        } else {
            parts.push("Checking request health".to_string());
        }
    }
    parts.join(" · ")
}

/// The status bar's right side: how far the request health checks have got, once there are any.
pub fn health_line(vm: &ViewModel) -> Option<String> {
    let health = &vm.health;
    (health.total > 0).then(|| format!("Request health: {} of {} checked", health.done, health.total))
}

/// The toolbar: the app's name and the tabs "Desk", "Autopilot", "Review" (with how many pairs wait on the wall),
/// "Episodes" and "Settings" on the left, the open one inverted; on the right the drawer buttons "Requests {n}" (R), "To post {n}" (P), "Queue {n}" (Q), each inverted while its
/// drawer is open, "Update" before them (`shell::update`; a click goes to Settings, where the Updates row is), and
/// what runs in the background in one muted line before that.
fn toolbar_row(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    shell::window_duties(ui, vm);
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        plain(ui, RichText::new("BALLFIGHT Studio").font(section()).color(TEXT));
        ui.add_space(16.0 - 2.0);
        // Review counts the run's pairs waiting on the wall, when there are any.
        let waiting = vm.autopilot.book.run.as_ref().map_or(0, |run| run.waiting());
        for (view, word) in [
            (View::Desk, "Desk"),
            (View::Autopilot, "Autopilot"),
            (View::Review, "Review"),
            (View::Episodes, "Episodes"),
            (View::Settings, "Settings"),
        ] {
            let on = vm.view == view;
            let button = if view == View::Review && waiting > 0 {
                keyed(ui, word, Some(waiting), None, on)
            } else {
                buttons::toggle(ui, word, on)
            };
            if button.clicked() {
                out.push(Action::Go(view));
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let open = vm.desk.drawer;
            let (rendering, waiting) = vm.queue.counts();
            let to_post = crate::state::post::to_post(&vm.history, &vm.library.entries).len();
            for (drawer, word, count, key) in [
                (Drawer::Queue, "Queue", rendering + waiting, "Q"),
                (Drawer::ToPost, "To post", to_post, "P"),
                (Drawer::Requests, "Requests", open_requests(vm), "R"),
            ] {
                if keyed(ui, word, Some(count), Some(key), open == Some(drawer)).clicked() {
                    out.push(Action::OpenDrawer(drawer));
                }
            }
            ui.add_space(6.0);
            if shell::update(ui, &vm.update).clicked() {
                out.push(Action::Go(View::Settings));
            }
            let line = background_line(vm);
            if !line.is_empty() {
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let text = RichText::new(line).font(small()).color(MUTED);
                    ui.add(Label::new(text).selectable(false).truncate());
                });
            }
        });
    });
}

/// The status bar: the status words on the left in small `MUTED` (cut short when they do not fit); on the right
/// `note` when there is one (`--fixtures`: "Sample data, not a real fight"), then what the background checks are
/// doing.
fn status_bar(ui: &mut Ui, vm: &ViewModel, note: Option<&str>) {
    ui.horizontal_centered(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(note) = note {
                plain(ui, RichText::new(note).font(small()).color(MUTED));
                ui.add_space(12.0);
            }
            if let Some(line) = health_line(vm) {
                plain(ui, RichText::new(line).font(small()).color(MUTED));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let status = RichText::new(&vm.status).font(small()).color(MUTED);
                ui.add(Label::new(status).selectable(false).truncate());
            });
        });
    });
}

/// Text that is read, not clicked or selected.
fn plain(ui: &mut Ui, text: RichText) {
    ui.add(Label::new(text).selectable(false));
}

/// A flat toggle button with a key cap: `word`, then `count` in mono `MUTED` when given, then `key` in a small
/// outlined cap when given; inverted while `on`. Named "{word} {count}" (or "{word}") for the accessibility tree,
/// selected while `on`. The drawer buttons, the toolbar's Review with its count and the timeline's Highlights and
/// Theatre are drawn with it.
pub(crate) fn keyed(ui: &mut Ui, word: &str, count: Option<usize>, key: Option<&str>, on: bool) -> Response {
    keyed_as(ui, word, count, key, on, ui.is_enabled())
}

/// [`keyed`] that cannot be pressed: `FAINT`, named disabled, and hovering it says `why`.
pub(crate) fn keyed_off(ui: &mut Ui, word: &str, key: Option<&str>, why: &str) -> Response {
    keyed_as(ui, word, None, key, false, false)
        .on_hover_text(why)
        .on_disabled_hover_text(why)
}

fn keyed_as(ui: &mut Ui, word: &str, count: Option<usize>, key: Option<&str>, on: bool, enabled: bool) -> Response {
    let painter = ui.painter();
    let (text, muted) = if on {
        (ON_LIGHT, ON_LIGHT)
    } else if enabled {
        (TEXT, MUTED)
    } else {
        (FAINT, FAINT)
    };
    let word_g = painter.layout_no_wrap(word.to_owned(), body(), text);
    let count_g = count.map(|n| painter.layout_no_wrap(n.to_string(), value(), muted));
    let key_g = key.map(|key| painter.layout_no_wrap(key.to_owned(), small(), muted));
    let cap_w = key_g
        .as_ref()
        .map_or(0.0, |g| (g.size().x + 2.0 * CAP_PAD_X).max(CAP_H).ceil());
    let count_w = count_g.as_ref().map_or(0.0, |g| KEY_GAP + g.size().x);
    let key_w = key_g.as_ref().map_or(0.0, |_| KEY_GAP + cap_w);
    let width = (2.0 * KEY_PAD_X + word_g.size().x + count_w + key_w).ceil();
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(width, CONTROL_H), sense);
    let name = match count {
        Some(n) => format!("{word} {n}"),
        None => word.to_string(),
    };
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, on, &name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if on {
            painter.rect_filled(rect, RADIUS, TEXT);
        } else if enabled && response.hovered() {
            painter.rect_filled(rect, RADIUS, HOVER);
        }
        let mid = |h: f32| (rect.center().y - h / 2.0).round();
        let mut x = rect.min.x + KEY_PAD_X;
        let word_w = word_g.size().x;
        painter.galley(pos2(x.round(), mid(word_g.size().y)), word_g, text);
        x += word_w;
        if let Some(g) = count_g {
            x += KEY_GAP;
            let w = g.size().x;
            painter.galley(pos2(x.round(), mid(g.size().y)), g, muted);
            x += w;
        }
        if let Some(key_g) = key_g {
            x += KEY_GAP;
            let cap = Rect::from_min_size(pos2(x.round(), mid(CAP_H)), vec2(cap_w, CAP_H));
            let edge = if on { ON_LIGHT } else { FAINT };
            painter.rect_stroke(cap, RADIUS, Stroke::new(1.0, edge), StrokeKind::Inside);
            let kx = cap.center().x - key_g.size().x / 2.0;
            painter.galley(pos2(kx.round(), mid(key_g.size().y)), key_g, muted);
        }
        if response.has_focus() {
            focus_ring(painter, rect);
        }
    }
    response
}

/// The desk's letters and what each pushes, the drawers' first; F (Theatre) and Enter depend on what is open.
const LETTERS: [(Key, Action); 6] = [
    (Key::R, Action::OpenDrawer(Drawer::Requests)),
    (Key::P, Action::OpenDrawer(Drawer::ToPost)),
    (Key::Q, Action::OpenDrawer(Drawer::Queue)),
    (Key::N, Action::NextRequest),
    (Key::H, Action::ToggleHighlights),
    (Key::S, Action::StarSelected),
];

/// The review wall's keys: 1, 2, 3 pick; Left, Right move the sound; M three more; H highlights or the whole fight;
/// X skip the pair for now; Space pause all three.
const WALL_KEYS: [(Key, crate::state::review::WallAction); 9] = {
    use crate::state::review::WallAction;
    [
        (Key::Num1, WallAction::Pick(0)),
        (Key::Num2, WallAction::Pick(1)),
        (Key::Num3, WallAction::Pick(2)),
        (Key::ArrowLeft, WallAction::ListenStep(-1)),
        (Key::ArrowRight, WallAction::ListenStep(1)),
        (Key::M, WallAction::More),
        (Key::H, WallAction::Highlights),
        (Key::X, WallAction::Skip),
        (Key::Space, WallAction::PauseAll),
    ]
};

/// The desk's keys (the plan's Global Constraints): R, P and Q open or close their drawers, N starts the next
/// request, H turns Highlights on or off, F goes in or out of Theatre, S stars the selected fight, Enter starts the
/// selected request while the Requests drawer is open and uses the selected fight while no drawer is, Ctrl+Enter adds
/// to the queue, Esc closes the drawer (then leaves Theatre, then closes More).
///
/// They are taken from the widgets (`consume_key`), so nothing else acts on them too. The letters and Enter are left
/// alone while a text field has the keyboard (`text_edit_focused`), so typing "s" into a search types it; Enter is
/// also left to any other focused control (a button Tab moved to clicks on Enter). Esc and Ctrl+Enter act from a
/// text field as well. A letter with Ctrl held is not the letter's key.
///
/// While Stage Dive's setup sheet shows, only Esc acts (the sheet's Done). Outside the desk only R, P and Q act: they
/// open their drawer on the desk. On Review the wall's keys act too
/// ([`WALL_KEYS`]), never while a text field has the keyboard. The rest are the desk's alone (Episodes handles its
/// own Enter).
pub fn keys(ctx: &Context, vm: &ViewModel, out: &mut Vec<Action>) {
    if vm.view != View::Desk {
        if ctx.text_edit_focused() {
            return;
        }
        ctx.input_mut(|i| {
            for (key, action) in &LETTERS[..3] {
                if i.consume_key(Modifiers::NONE, *key) {
                    out.push(action.clone());
                }
            }
            if vm.view == View::Review {
                for (key, action) in WALL_KEYS {
                    if i.consume_key(Modifiers::NONE, key) {
                        out.push(Action::Wall(action));
                    }
                }
            }
        });
        return;
    }
    if vm.desk.sheet.is_some() {
        // Stage Dive's setup sheet covers the desk: its keys do not reach the desk behind it, Escape is its Done
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            out.push(Action::Escape);
        }
        return;
    }
    ctx.input_mut(|i| {
        if i.consume_key(Modifiers::COMMAND, Key::Enter) {
            out.push(Action::AddToQueue);
        }
        if i.consume_key(Modifiers::NONE, Key::Escape) {
            out.push(Action::Escape);
        }
    });
    if ctx.text_edit_focused() {
        return;
    }
    ctx.input_mut(|i| {
        for (key, action) in LETTERS {
            if i.consume_key(Modifiers::NONE, key) {
                out.push(action);
            }
        }
        if i.consume_key(Modifiers::NONE, Key::F) {
            out.push(Action::Theatre(!vm.desk.theatre));
        }
    });
    if ctx.memory(|m| m.focused()).is_some() {
        return;
    }
    let enter = match vm.desk.drawer {
        None => Some(Action::UseSeed),
        Some(Drawer::Requests) => vm.requests.selected.map(Action::StartRequest),
        Some(Drawer::ToPost | Drawer::Queue) => None,
    };
    if let Some(action) = enter
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
    {
        out.push(action);
    }
}

#[cfg(test)]
mod tests {
    use egui::{Context, Event, Id, Key, Modifiers, RawInput, TextEdit};

    use super::keys;
    use crate::fixtures;
    use crate::model::View;
    use crate::model::desk::Drawer;
    use crate::state::{Action, ViewModel};

    /// What [`keys`] pushes for one press of `key` with `mods` held, with a text field holding the keyboard when
    /// `typing`.
    fn pressed(vm: &ViewModel, mods: Modifiers, key: Key, typing: bool) -> Vec<Action> {
        let ctx = Context::default();
        let field = Id::unique("a text field");
        let mut text = String::new();
        let mut draw = |mut out: Option<&mut Vec<Action>>, events: Vec<Event>| {
            let input = RawInput {
                events,
                ..RawInput::default()
            };
            let mut full = ctx.run_ui(input, |ui| {
                if let Some(out) = out.as_mut() {
                    keys(ui.ctx(), vm, out);
                }
                let response = ui.add(TextEdit::singleline(&mut text).id(field));
                if typing {
                    response.request_focus();
                }
            });
            full.textures_delta.clear();
        };
        draw(None, Vec::new());
        draw(None, Vec::new());
        let mut out = Vec::new();
        let press = Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: mods,
        };
        draw(Some(&mut out), vec![press]);
        out
    }

    fn press(vm: &ViewModel, key: Key) -> Vec<Action> {
        pressed(vm, Modifiers::NONE, key, false)
    }

    /// The health count is the desk's game's (ruling R52): a check in the other game runs without it.
    #[test]
    fn the_health_lines_count_in_the_desks_game() {
        use bf_core::fightfile::Game;

        use super::{background_line, health_line};
        use crate::model::shortlist::SearchState;

        let mut vm = fixtures::desk::vm();
        vm.balance.running = None;
        vm.shortlist.state = SearchState::Idle;
        vm.health.running = Some(["FLUTE".to_string(), "TUBA".to_string()]);
        (vm.health.done, vm.health.total) = (2, 8);
        assert_eq!(background_line(&vm), "Checking request health 3 of 8");
        assert_eq!(health_line(&vm).as_deref(), Some("Request health: 2 of 8 checked"));
        vm.health.running_game = Game::BarFight;
        assert_eq!(background_line(&vm), "Checking request health");
        vm.draft.game = Game::BarFight;
        assert_eq!(background_line(&vm), "Checking request health 3 of 8");
        vm.health.running_game = Game::Boxing;
        assert_eq!(background_line(&vm), "Checking request health");
        vm.health.running = None;
        assert_eq!(background_line(&vm), "");
    }

    #[test]
    fn letters_open_the_drawers_and_act() {
        let mut vm = fixtures::desk::vm();
        assert_eq!(press(&vm, Key::R), [Action::OpenDrawer(Drawer::Requests)]);
        assert_eq!(press(&vm, Key::P), [Action::OpenDrawer(Drawer::ToPost)]);
        assert_eq!(press(&vm, Key::Q), [Action::OpenDrawer(Drawer::Queue)]);
        assert_eq!(press(&vm, Key::N), [Action::NextRequest]);
        assert_eq!(press(&vm, Key::H), [Action::ToggleHighlights]);
        assert_eq!(press(&vm, Key::S), [Action::StarSelected]);
        assert_eq!(press(&vm, Key::F), [Action::Theatre(true)]);
        vm.desk.theatre = true;
        assert_eq!(press(&vm, Key::F), [Action::Theatre(false)]);
        assert_eq!(press(&vm, Key::Escape), [Action::Escape]);
        assert!(
            press(&vm, Key::X).is_empty(),
            "a key the desk does not use does nothing"
        );
    }

    /// While Stage Dive's setup sheet shows, the desk's keys do not reach the desk behind it: Escape alone acts (the
    /// sheet's Done).
    #[test]
    fn only_escape_acts_while_the_sheet_shows() {
        let mut vm = fixtures::desk::vm();
        vm.desk.sheet = Some(crate::model::desk::MatchSheet::default());
        for key in [Key::R, Key::P, Key::Q, Key::N, Key::H, Key::F, Key::S, Key::Enter] {
            assert!(press(&vm, key).is_empty(), "{key:?} acted behind the sheet");
        }
        assert!(pressed(&vm, Modifiers::COMMAND, Key::Enter, false).is_empty());
        assert_eq!(press(&vm, Key::Escape), [Action::Escape]);
    }

    #[test]
    fn no_letter_acts_while_a_text_field_has_the_keyboard() {
        let vm = fixtures::desk::vm();
        for key in [Key::R, Key::P, Key::Q, Key::N, Key::H, Key::F, Key::S, Key::Enter] {
            assert!(
                pressed(&vm, Modifiers::NONE, key, true).is_empty(),
                "{key:?} typed into a field acted"
            );
        }
    }

    #[test]
    fn esc_and_ctrl_enter_also_act_from_a_field() {
        let vm = fixtures::desk::vm();
        for typing in [false, true] {
            assert_eq!(pressed(&vm, Modifiers::NONE, Key::Escape, typing), [Action::Escape]);
            assert_eq!(
                pressed(&vm, Modifiers::COMMAND, Key::Enter, typing),
                [Action::AddToQueue]
            );
        }
        assert!(
            pressed(&vm, Modifiers::COMMAND, Key::R, false).is_empty(),
            "Ctrl with a letter is not the letter's key"
        );
    }

    #[test]
    fn outside_the_desk_only_the_drawer_keys_act() {
        for view in [View::Episodes, View::Settings] {
            let mut vm = fixtures::desk::vm();
            vm.view = view;
            assert_eq!(press(&vm, Key::R), [Action::OpenDrawer(Drawer::Requests)], "{view:?}");
            assert_eq!(press(&vm, Key::P), [Action::OpenDrawer(Drawer::ToPost)], "{view:?}");
            assert_eq!(press(&vm, Key::Q), [Action::OpenDrawer(Drawer::Queue)], "{view:?}");
            for key in [Key::N, Key::H, Key::F, Key::S, Key::Enter, Key::Escape] {
                assert!(press(&vm, key).is_empty(), "{view:?}: {key:?} is the desk's");
            }
            assert!(
                pressed(&vm, Modifiers::COMMAND, Key::Enter, false).is_empty(),
                "{view:?}: Ctrl+Enter is the desk's"
            );
            assert!(
                pressed(&vm, Modifiers::NONE, Key::R, true).is_empty(),
                "{view:?}: R typed into a field"
            );
        }
    }

    #[test]
    fn wall_keys_act_only_on_review() {
        use crate::state::review::WallAction;
        let mut vm = fixtures::desk::vm();
        vm.view = View::Review;
        let wall = [
            (Key::Num1, WallAction::Pick(0)),
            (Key::Num2, WallAction::Pick(1)),
            (Key::Num3, WallAction::Pick(2)),
            (Key::ArrowLeft, WallAction::ListenStep(-1)),
            (Key::ArrowRight, WallAction::ListenStep(1)),
            (Key::M, WallAction::More),
            (Key::H, WallAction::Highlights),
            (Key::X, WallAction::Skip),
            (Key::Space, WallAction::PauseAll),
        ];
        for (key, action) in &wall {
            assert_eq!(press(&vm, *key), [Action::Wall(action.clone())], "{key:?}");
            assert!(
                pressed(&vm, Modifiers::NONE, *key, true).is_empty(),
                "{key:?} typed into a field"
            );
        }
        assert_eq!(
            press(&vm, Key::R),
            [Action::OpenDrawer(Drawer::Requests)],
            "R still opens Requests"
        );
        assert_eq!(press(&vm, Key::Q), [Action::OpenDrawer(Drawer::Queue)]);
        for view in [View::Desk, View::Autopilot, View::Episodes, View::Settings] {
            vm.view = view;
            for (key, action) in &wall {
                assert!(
                    !press(&vm, *key).contains(&Action::Wall(action.clone())),
                    "{view:?}: {key:?} is the wall's"
                );
            }
        }
    }

    #[test]
    fn enter_starts_the_selected_request_or_uses_the_selected_fight() {
        let mut vm = fixtures::desk::vm();
        assert_eq!(
            press(&vm, Key::Enter),
            [Action::UseSeed],
            "no drawer: the selected fight"
        );
        vm.desk.drawer = Some(Drawer::Requests);
        assert!(press(&vm, Key::Enter).is_empty(), "no request selected");
        vm.requests.selected = Some(2);
        assert_eq!(press(&vm, Key::Enter), [Action::StartRequest(2)]);
        vm.desk.drawer = Some(Drawer::ToPost);
        assert!(press(&vm, Key::Enter).is_empty(), "the fights are under another drawer");
    }

    #[test]
    fn enter_after_starting_a_request_never_starts_it_again() {
        let mut s = crate::state::AppState::showing(fixtures::drawers::requests());
        assert_eq!(s.vm.desk.drawer, Some(Drawer::Requests));
        let i = fixtures::drawers::row_of(&s.vm, "Flute vs Tuba");
        s.dispatch(Action::SelectRequest(i));
        assert_eq!(press(&s.vm, Key::Enter), [Action::StartRequest(i)]);
        s.dispatch(Action::StartRequest(i));
        assert_eq!(
            press(&s.vm, Key::Enter),
            [Action::UseSeed],
            "the selected fight, not the request"
        );
    }
}
