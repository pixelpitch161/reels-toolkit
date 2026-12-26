//! The To post drawer and the post panel (UR2.7, UM8, US2, US11, Task 13).
//!
//! Layout, inside the drawer's body (810 wide): a header 52 tall ("To post", "{n} videos not marked uploaded yet"),
//! then the list of videos to post on the left (220 wide: cover, pair, "Rendered {time ago}", or the posting day an
//! autopilot run gave it, "Post today, 6 PM") and the post panel on
//! the right, in a scroll area: the title and folder name; the cover beside one row per platform (YouTube with "Copy
//! title" and "Copy description", Instagram and TikTok with "Copy caption"; each with "Show file"); the one
//! "Uploaded" tick; "Tell the people who asked", a ready reply per handle with "Copy reply"; and the next request
//! with "Start it" and its N cap.
//!
//! The panel copies a text itself (egui's clipboard) and pushes `PostCopied`, which shows the file too; it pushes
//! `SelectPost`, `ShowPostFile`, `SetUploaded` and `NextRequest`. The app never posts anything.

use bf_core::fightfile::Game;
use egui::{Align, Label, Layout, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2};

use super::autopilot::day_at;
use super::requests::{key_cap, now};
use crate::model::autopilot::post_words;
use crate::model::draft::game_name;
use crate::model::history::FightRecord;
use crate::state::post::{PostCopy, entry_of, next_request, replies, shown, to_post};
use crate::state::requests::ago;
use crate::state::{Action, ViewModel};
use crate::theme::{
    FAINT, HOVER, LINE, LINE_SOFT, MUTED, RADIUS, RADIUS_ROW, SELECTED, TEXT, TEXT_STRONG, body, section, small, strong,
};
use crate::widgets::buttons;
use crate::widgets::chips::{fighter_bar, picture};
use crate::wording;

/// What an empty To post says.
pub const EMPTY: &str = "Nothing to post. A video appears here once it renders.";
/// The tick's name and what it does.
pub const UPLOADED: &str = "Uploaded";
pub const UPLOADED_WORDS: &str =
    "Tick once it is up: the video leaves this list, shows as uploaded in Episodes and its request is marked done.";
/// Under the platform rows.
pub const COPY_NOTE: &str = "Copy also shows the video file in its folder, ready to drag into the upload page.";
/// Under the replies.
pub const POST_YOURSELF: &str = "You post the replies yourself.";
/// A video no one asked for.
pub const NOBODY_ASKED: &str = "Nobody asked for this one.";
/// A video whose fight file could not be read.
pub const NO_TEXTS: &str = "The fight file could not be read, so there is nothing to copy.";

const PAD: f32 = 16.0;
const HEADER_H: f32 = 52.0;
const LIST_W: f32 = 220.0;
const ITEM_H: f32 = 80.0;
const THUMB: egui::Vec2 = egui::Vec2::new(36.0, 64.0);
const COVER: egui::Vec2 = egui::Vec2::new(120.0, 213.0);
const GAP: f32 = 8.0;

/// A fighter's colour and shown name.
fn fighter(vm: &ViewModel, name: &str) -> ([u8; 3], String) {
    vm.roster
        .as_ref()
        .and_then(|r| r.fighters.iter().find(|f| f.name == name))
        .map_or(([0x80; 3], wording::display_name(name)), |f| {
            (f.color, f.display.clone())
        })
}

fn plain(ui: &mut Ui, text: RichText) -> egui::Response {
    ui.add(Label::new(text).selectable(false).truncate())
}

fn wrapped(ui: &mut Ui, text: RichText) -> egui::Response {
    ui.add(Label::new(text).selectable(false).wrap())
}

/// A small boxed word ("YT").
fn tag(ui: &mut Ui, word: &str) {
    let galley = ui.painter().layout_no_wrap(word.to_owned(), small(), MUTED);
    let (rect, _) = ui.allocate_exact_size(vec2(galley.size().x + 10.0, 18.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_stroke(rect, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
    painter.galley(rect.center() - galley.size() / 2.0, galley, MUTED);
}

/// The To post drawer's contents, inside the drawer the desk frame draws.
pub fn show(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let area = ui.max_rect();
    let list = to_post(&vm.history, &vm.library.entries);
    // the header
    let header = Rect::from_min_size(area.min, vec2(area.width(), HEADER_H)).shrink2(vec2(PAD, 0.0));
    let mut head = ui.new_child(
        UiBuilder::new()
            .id_salt("to post header")
            .max_rect(header)
            .layout(Layout::left_to_right(Align::Center)),
    );
    head.spacing_mut().item_spacing.x = 12.0;
    plain(&mut head, RichText::new("To post").font(section()).color(TEXT));
    let count = format!(
        "{} not marked uploaded yet",
        wording::plural(list.len() as u64, "video", "videos")
    );
    plain(&mut head, RichText::new(count).font(small()).color(MUTED));
    let top = area.min.y + HEADER_H;
    ui.painter()
        .hline(area.x_range(), top - 1.0, Stroke::new(1.0, LINE_SOFT));
    let below = Rect::from_x_y_ranges(area.x_range(), top..=area.max.y.max(top));
    if list.is_empty() {
        let mut child = ui.new_child(
            UiBuilder::new()
                .id_salt("to post empty")
                .max_rect(below.shrink(PAD))
                .layout(Layout::top_down(Align::Min)),
        );
        wrapped(&mut child, RichText::new(EMPTY).font(body()).color(MUTED));
        return;
    }
    let left = Rect::from_x_y_ranges(below.min.x..=below.min.x + LIST_W, below.y_range());
    let right = Rect::from_x_y_ranges(left.max.x..=below.max.x, below.y_range());
    ui.painter()
        .vline(left.max.x, below.y_range(), Stroke::new(1.0, LINE_SOFT));
    let chosen = shown(vm);
    let mut items = ui.new_child(
        UiBuilder::new()
            .id_salt("to post list")
            .max_rect(left)
            .layout(Layout::top_down(Align::Min)),
    );
    ScrollArea::vertical()
        .id_salt("to post videos")
        .auto_shrink(false)
        .show(&mut items, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for id in &list {
                if let Some(row) = vm.history.fight(*id) {
                    item(ui, vm, row, chosen == Some(*id), out);
                }
            }
        });
    let Some(row) = chosen.and_then(|id| vm.history.fight(id)) else {
        return;
    };
    let mut panel_ui = ui.new_child(
        UiBuilder::new()
            .id_salt("post panel")
            .max_rect(right.shrink2(vec2(PAD + 10.0, 0.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    ScrollArea::vertical()
        .id_salt("post panel scroll")
        .auto_shrink(false)
        .show(&mut panel_ui, |ui| panel(ui, vm, row, out));
}

/// The height of a name's line in the list where a Bar Fight's row holds four lines beside its cover.
const CLOSE_LINE: f32 = 18.0;

/// A video's title: its fighters, and its game when it is not boxing ("Trumpet vs Tuba · Bar Fight").
fn title(row: &FightRecord, names: [&str; 2]) -> String {
    let pair = format!("{} vs {}", names[0], names[1]);
    match row.game() {
        Game::Boxing => pair,
        game => format!("{pair} · {}", game_name(game)),
    }
}

/// One video of the list: its cover, its pair (and its game, when it is not boxing) and how long ago it rendered.
fn item(ui: &mut Ui, vm: &ViewModel, row: &FightRecord, chosen: bool, out: &mut Vec<Action>) {
    let width = ui.available_width();
    let ground = ui.painter().add(egui::Shape::Noop);
    let (rect, response) = ui.allocate_exact_size(vec2(width, ITEM_H), Sense::click());
    let names = row.fighters.clone().map(|n| fighter(vm, &n));
    let name = format!("{}, to post", title(row, [&names[0].1, &names[1].1]));
    response.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::Button, true, chosen, &name));
    if chosen {
        ui.painter().set(ground, egui::Shape::rect_filled(rect, 0.0, SELECTED));
    } else if response.hovered() {
        ui.painter().set(ground, egui::Shape::rect_filled(rect, 0.0, HOVER));
    }
    if response.clicked() && !chosen {
        out.push(Action::SelectPost(row.id));
    }
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(vec2(10.0, 8.0)))
            .layout(Layout::left_to_right(Align::Min)),
    );
    let ui = &mut child;
    ui.style_mut().interaction.selectable_labels = false;
    ui.spacing_mut().item_spacing = vec2(GAP, 2.0);
    if let Some(cover) = entry_of(row, &vm.library.entries).and_then(|e| vm.library.covers.get(&e.folder)) {
        picture(ui, &format!("post item {}", row.id), cover, THUMB, "Cover");
    }
    ui.vertical(|ui| {
        let colour = if chosen { TEXT_STRONG } else { TEXT };
        let boxing = row.game() == Game::Boxing;
        if !boxing {
            // (a Bar Fight says so on a line of its own, in the same room: its names stand closer)
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.spacing_mut().interact_size.y = CLOSE_LINE;
        }
        for (c, n) in &names {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                fighter_bar(ui, *c, 14.0);
                plain(ui, RichText::new(n).font(body()).color(colour));
            });
        }
        if !boxing {
            plain(ui, RichText::new(game_name(row.game())).font(small()).color(MUTED));
        }
        // a video an autopilot run gave a posting day says the day; the others when they rendered
        let today = now(ui.ctx());
        let when = match row.video.as_ref().and_then(|v| v.post_day) {
            Some(day) => post_words(day, vm.autopilot.book.rules.post.hour, day_at(today)),
            None => format!("Rendered {}", ago(row.made, today)),
        };
        plain(ui, RichText::new(when).font(small()).color(MUTED));
    });
}

/// The post panel for `row`.
fn panel(ui: &mut Ui, vm: &ViewModel, row: &FightRecord, out: &mut Vec<Action>) {
    ui.style_mut().interaction.selectable_labels = false;
    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
    let entry = entry_of(row, &vm.library.entries);
    let names = row.fighters.clone().map(|n| fighter(vm, &n).1);
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        plain(
            ui,
            RichText::new(title(row, [&names[0], &names[1]]))
                .font(section())
                .color(TEXT),
        );
        if let Some(e) = entry
            && let Some(folder) = e.folder.file_name()
        {
            plain(ui, RichText::new(folder.to_string_lossy()).font(small()).color(MUTED));
        }
    });
    ui.add_space(4.0);
    ui.horizontal_top(|ui| {
        if let Some(cover) = entry.and_then(|e| vm.library.covers.get(&e.folder)) {
            picture(ui, &format!("post cover {}", row.id), cover, COVER, "Cover");
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = GAP;
            match entry.and_then(|e| e.post.as_ref()) {
                Some(texts) => {
                    platform(
                        ui,
                        vm,
                        row.id,
                        ("YT", "YouTube"),
                        &texts.youtube_title,
                        &[
                            ("Copy title", PostCopy::YoutubeTitle, &texts.youtube_title),
                            (
                                "Copy description",
                                PostCopy::YoutubeDescription,
                                &texts.youtube_description,
                            ),
                        ],
                        out,
                    );
                    platform(
                        ui,
                        vm,
                        row.id,
                        ("IG", "Instagram"),
                        &texts.instagram,
                        &[("Copy caption", PostCopy::Instagram, &texts.instagram)],
                        out,
                    );
                    platform(
                        ui,
                        vm,
                        row.id,
                        ("TT", "TikTok"),
                        &texts.tiktok,
                        &[("Copy caption", PostCopy::Tiktok, &texts.tiktok)],
                        out,
                    );
                    wrapped(ui, RichText::new(COPY_NOTE).font(small()).color(MUTED));
                }
                None => {
                    wrapped(ui, RichText::new(NO_TEXTS).font(body()).color(MUTED));
                    if buttons::boxed(ui, "Show file").clicked() {
                        out.push(Action::ShowPostFile(row.id));
                    }
                }
            }
        });
    });
    ui.add_space(6.0);
    uploaded(ui, row, out);
    ui.add_space(6.0);
    plain(
        ui,
        RichText::new("Tell the people who asked").font(strong()).color(TEXT),
    );
    let lines = replies(vm, row.id);
    if lines.is_empty() {
        plain(ui, RichText::new(NOBODY_ASKED).font(body()).color(MUTED));
    }
    for (n, (reply, platform)) in lines.iter().enumerate() {
        let w = ui.available_width();
        ui.allocate_ui_with_layout(
            vec2(w, crate::theme::CONTROL_H),
            Layout::left_to_right(Align::Center),
            |ui| {
                if let Some(p) = platform {
                    tag(ui, p);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let copied = vm.post.copied == Some((row.id, PostCopy::Reply(n)));
                    if buttons::boxed(ui, "Copy reply").clicked() {
                        ui.ctx().copy_text(reply.clone());
                        out.push(Action::PostCopied {
                            id: row.id,
                            what: PostCopy::Reply(n),
                        });
                    }
                    if copied {
                        plain(ui, RichText::new("Copied").font(small()).color(MUTED));
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        plain(ui, RichText::new(reply).font(body()).color(TEXT));
                    });
                });
            },
        );
    }
    if !lines.is_empty() {
        plain(ui, RichText::new(POST_YOURSELF).font(small()).color(MUTED));
    }
    ui.add_space(6.0);
    next(ui, vm, out);
}

/// One platform's row: its tag and name, its copy buttons and "Show file", and the start of its text.
fn platform(
    ui: &mut Ui,
    vm: &ViewModel,
    id: u64,
    (short, name): (&str, &str),
    text: &str,
    copies: &[(&str, PostCopy, &String)],
    out: &mut Vec<Action>,
) {
    let w = ui.available_width();
    egui::Frame::new()
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(RADIUS)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_width(w - 20.0);
            ui.spacing_mut().item_spacing = vec2(GAP, 6.0);
            ui.horizontal(|ui| {
                tag(ui, short);
                plain(ui, RichText::new(name).font(strong()).color(TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if buttons::boxed(ui, "Show file").clicked() {
                        out.push(Action::ShowPostFile(id));
                    }
                    for (label, what, copy) in copies.iter().rev() {
                        if buttons::boxed(ui, label).clicked() {
                            ui.ctx().copy_text((*copy).clone());
                            out.push(Action::PostCopied { id, what: *what });
                        }
                    }
                    if copies.iter().any(|(_, what, _)| vm.post.copied == Some((id, *what))) {
                        plain(ui, RichText::new("Copied").font(small()).color(MUTED));
                    }
                });
            });
            let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
            plain(ui, RichText::new(first).font(body()).color(TEXT));
        });
}

/// The one Uploaded tick and what it does.
fn uploaded(ui: &mut Ui, row: &FightRecord, out: &mut Vec<Action>) {
    let w = ui.available_width();
    egui::Frame::new()
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(RADIUS_ROW)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(w - 24.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                if buttons::tick_box(ui, UPLOADED, row.uploaded).clicked() {
                    out.push(Action::SetUploaded {
                        id: row.id,
                        uploaded: !row.uploaded,
                    });
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    plain(ui, RichText::new(UPLOADED).font(strong()).color(TEXT));
                    wrapped(ui, RichText::new(UPLOADED_WORDS).font(small()).color(MUTED));
                });
            });
        });
}

/// The next request N starts, with "Start it".
fn next(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let w = ui.available_width();
    egui::Frame::new()
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(RADIUS_ROW)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(w - 24.0);
            ui.horizontal(|ui| match next_request(vm) {
                Some(i) => {
                    let row = &vm.requests.rows[i];
                    let names = match &row.pair {
                        crate::model::requests::Pair::Fighters(p) => p.clone().map(|n| fighter(vm, &n).1),
                        crate::model::requests::Pair::Missing(_) => [String::new(), String::new()],
                    };
                    let health = crate::model::health::line(&vm.health_of(row), [&names[0], &names[1]]);
                    // (the names as the rest of the app writes them; the game N starts it in, unless it is boxing)
                    let fight = match row.asked_game() {
                        game if !row.extra.is_none() => format!("{}, a {}", row.fight, game_name(game)),
                        Game::Boxing => format!("{} vs {}", names[0], names[1]),
                        game => format!("{} vs {}, a {}", names[0], names[1], game_name(game)),
                    };
                    // the button first, and the words in the room it leaves
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        key_cap(ui, "N");
                        if buttons::boxed(ui, "Start it").clicked() {
                            out.push(Action::NextRequest);
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            plain(ui, RichText::new("Next request:").font(body()).color(TEXT));
                            plain(ui, RichText::new(fight).font(strong()).color(TEXT_STRONG));
                            plain(ui, RichText::new(format!("· {health}")).font(small()).color(MUTED));
                        });
                    });
                }
                None => {
                    plain(ui, RichText::new("No request is waiting.").font(body()).color(FAINT));
                }
            });
        });
}
