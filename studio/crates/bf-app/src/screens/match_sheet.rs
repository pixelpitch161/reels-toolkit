//! Stage Dive's setup sheet (Task 22; design 8.2 and 8.3), opened by the Match row over the desk, in the app's own
//! look: on the left, top to bottom, Kind, How many, Who (each place's fighter, its lock, the picker, and who fills
//! the places), Stage and Shape, Start, the fairness line and Done; on the right the big stage map
//! (`widgets::stage_map`), where a fighter is dragged square to square. A scrim covers the rest of the desk; a click
//! on it, or Escape, is Done. Everything here pushes `Action::Match`; the state keeps the rules (`state::match_sheet`).

use egui::{
    Align, Area, Context, Id, Label, Layout, Order, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, vec2,
};

use bf_core::fightfile::{DIVE_STAGE, FREE_FOR_ALL, Game, SQUAD};

use crate::model::draft::{Fill, Kind, StartChoice};
use crate::state::match_sheet::MatchAction;
use crate::state::{Action, ViewModel};
use crate::theme::{CONTROL_H, GROUND, LINE, LINE_SOFT, MUTED, PANEL, RADIUS, TEXT, TEXT_STRONG, body, section, small};
use crate::widgets::buttons;
use crate::widgets::chips::roster_chip;
use crate::widgets::stage_map::{MapFighter, StageMap, stage_map};
use crate::wording;

/// The sheet's largest size, and the room it leaves round it.
const SHEET_W: f32 = 1040.0;
const SHEET_H: f32 = 760.0;
const MARGIN: f32 = 24.0;
/// The controls' column, the padding and the gaps.
const CONTROLS_W: f32 = 380.0;
const PAD: f32 = 16.0;
const GAP: f32 = 8.0;
/// The scrim over the desk: `GROUND` at 60 %, as the drawers'.
const SCRIM_ALPHA: f32 = 0.6;
/// The sheet's title, and its Done.
pub const TITLE: &str = "Set up the match";
pub const DONE: &str = "Done";
/// The kinds as the sheet names them, in its order.
const KINDS: [(Kind, &str); 4] = [
    (Kind::Duel, "1 v 1"),
    (Kind::Squads, "Squads"),
    (Kind::Pairs, "Pairs"),
    (Kind::FreeForAll, "Free for all"),
];
/// Who fills the places, as the sheet names them.
const FILLS: [(Fill, &str); 3] = [
    (Fill::Hand, "By hand"),
    (Fill::Fairest, "Auto: fairest"),
    (Fill::SameFamily, "Auto: same family"),
];
/// What a picker's greyed fighter says on hover.
pub const NO_MOVES: &str = "Not in Stage Dive yet: it has no Stage Dive moves.";
/// A grey for a place nobody fills yet.
const NOBODY: [u8; 3] = [0x80, 0x80, 0x80];

/// The sheet over the desk between `top` and `bottom` (the toolbar's and the status bar's edges) of the window `full`.
pub fn show(ctx: &Context, vm: &ViewModel, full: Rect, out: &mut Vec<Action>) {
    let Some(sheet_view) = vm.desk.sheet.as_ref() else {
        return;
    };
    let w = SHEET_W.min(full.width() - 2.0 * MARGIN).max(0.0);
    let h = SHEET_H.min(full.height() - 2.0 * MARGIN).max(0.0);
    let rect = Rect::from_center_size(full.center(), vec2(w, h));
    Area::new(Id::unique("match sheet scrim"))
        .order(Order::Middle)
        .fixed_pos(full.min)
        .constrain(false)
        .show(ctx, |ui| {
            let response = ui.allocate_rect(full, Sense::click());
            ui.painter().rect_filled(full, 0.0, GROUND.gamma_multiply(SCRIM_ALPHA));
            if response.clicked() {
                out.push(Action::Match(MatchAction::Done));
            }
        });
    Area::new(Id::unique("match sheet"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(rect);
            ui.interact(rect, Id::unique("match sheet ground"), Sense::click());
            let painter = ui.painter();
            painter.rect_filled(rect, RADIUS, PANEL);
            painter.rect_stroke(rect, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
            let inner = rect.shrink(PAD);
            let split = (inner.min.x + CONTROLS_W).min(inner.max.x);
            let left = Rect::from_x_y_ranges(inner.min.x..=split, inner.y_range());
            let right = Rect::from_x_y_ranges((split + PAD).min(inner.max.x)..=inner.max.x, inner.y_range());
            painter.vline(split + PAD / 2.0, inner.y_range(), Stroke::new(1.0, LINE_SOFT));
            let mut c = ui.new_child(
                UiBuilder::new()
                    .id_salt("match sheet controls")
                    .max_rect(left)
                    .layout(Layout::top_down(Align::Min)),
            );
            controls(&mut c, vm, sheet_view.picking, out);
            let mut m = ui.new_child(UiBuilder::new().id_salt("match sheet map").max_rect(right));
            if let Some(moved) = stage_map(&mut m, &map_of(vm), right.size()) {
                out.push(Action::Match(MatchAction::Move {
                    fighter: moved.fighter,
                    to: moved.to,
                }));
            }
        });
}

/// Read-only text.
fn words(ui: &mut Ui, text: RichText) {
    ui.add(Label::new(text).selectable(false).wrap());
}

/// A section's name over its controls.
fn heading(ui: &mut Ui, name: &str) {
    ui.add_space(GAP / 2.0);
    words(ui, RichText::new(name).font(small()).color(MUTED));
}

/// The controls' column: the sections, the fairness line and Done; it scrolls when the sheet is short.
fn controls(ui: &mut Ui, vm: &ViewModel, picking: Option<usize>, out: &mut Vec<Action>) {
    let push = |out: &mut Vec<Action>, a: MatchAction| out.push(Action::Match(a));
    let d = &vm.draft.dive;
    let area = ScrollArea::vertical()
        .id_salt("match sheet scroll")
        .auto_shrink([false, false]);
    buttons::scrolled(ui, area, |ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        let w = ui.available_width();
        ui.horizontal(|ui| {
            words(ui, RichText::new(TITLE).font(section()).color(TEXT_STRONG));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if buttons::primary(ui, DONE).clicked() {
                    push(out, MatchAction::Done);
                }
            });
        });

        heading(ui, "Kind");
        let options: Vec<(&str, Option<&str>)> = KINDS.iter().map(|(_, name)| (*name, None)).collect();
        let chosen = KINDS.iter().position(|(k, _)| *k == d.kind);
        if let Some(i) = buttons::segmented(ui, "Kind", &options, chosen, w) {
            push(out, MatchAction::SetKind(KINDS[i].0));
        }

        heading(ui, "How many");
        let names = vm.names();
        match d.kind {
            Kind::Duel => words(ui, RichText::new("One a side, best of three").font(body()).color(TEXT)),
            Kind::Pairs => words(ui, RichText::new("Two a side").font(body()).color(TEXT)),
            Kind::Squads => {
                for (side, name) in names.iter().enumerate() {
                    let label = plural(name);
                    let n = d.counts[side];
                    if let Some(step) = stepper(ui, &label, &n.to_string(), (SQUAD.0 as u8, SQUAD.1 as u8), n) {
                        push(
                            out,
                            MatchAction::SetCount {
                                side,
                                count: n.saturating_add_signed(step),
                            },
                        );
                    }
                }
            }
            Kind::FreeForAll => {
                let n = d.players;
                let range = (FREE_FOR_ALL.0 as u8, FREE_FOR_ALL.1 as u8);
                if let Some(step) = stepper(ui, "Players", &n.to_string(), range, n) {
                    push(out, MatchAction::SetPlayers(n.saturating_add_signed(step)));
                }
            }
        }

        if d.place_count() > 0 {
            heading(ui, "Who");
            who(ui, vm, picking, out);
        }

        heading(ui, "Stage");
        ui.horizontal(|ui| {
            if buttons::toggle(ui, "Auto", d.stage.is_none()).clicked() {
                push(out, MatchAction::StageAuto);
            }
            let n = d.stage_side();
            if let Some(step) = stepper(ui, "Stage", &format!("{n} × {n}"), DIVE_STAGE, n) {
                push(out, MatchAction::StageStep(step));
            }
            words(ui, RichText::new("Shape").font(small()).color(MUTED));
            // Square is the only shape for now; the menu leaves room for more (design 5.2)
            buttons::dropdown(ui, "Shape", &["Square".to_string()], 0, 110.0);
        });

        heading(ui, "Start");
        let starts = StartChoice::of_kind(d.kind);
        let options: Vec<(&str, Option<&str>)> = starts.iter().map(|s| (s.name(), None)).collect();
        let chosen = d.choice().and_then(|c| starts.iter().position(|s| *s == c));
        if let Some(i) = buttons::segmented(ui, "Start", &options, chosen, w) {
            // the dice again rolls again; a preset again clears squares moved by hand
            push(out, MatchAction::SetStart(starts[i]));
        }
        words(
            ui,
            RichText::new("Drag a fighter on the map to move it within its half.")
                .font(small())
                .color(MUTED),
        );

        ui.add_space(GAP);
        words(ui, RichText::new(fairness_line(vm)).font(body()).color(TEXT_STRONG));
        words(
            ui,
            RichText::new("Find fights runs again when you press Done.")
                .font(small())
                .color(MUTED),
        );
    });
}

/// A − and + pair round `value`, named `name`, for a number `now` kept in `range`; returns −1 or +1 when one is
/// pressed. A step past the range is a disabled button.
fn stepper(ui: &mut Ui, name: &str, value: &str, range: (u8, u8), now: u8) -> Option<i8> {
    let mut step = None;
    ui.horizontal(|ui| {
        ui.set_min_height(CONTROL_H);
        words(ui, RichText::new(name).font(body()).color(MUTED));
        let fewer = format!("{name}: one less");
        if now > range.0 {
            if buttons::boxed_named(ui, "−", &fewer).clicked() {
                step = Some(-1);
            }
        } else {
            buttons::disabled(ui, "−", "As few as it goes");
        }
        words(ui, RichText::new(value).font(body()).color(TEXT));
        let more = format!("{name}: one more");
        if now < range.1 {
            if buttons::boxed_named(ui, "+", &more).clicked() {
                step = Some(1);
            }
        } else {
            buttons::disabled(ui, "+", "As many as it goes");
        }
    });
    step
}

/// The places: each one's name (Add while nobody fills it, Auto while an auto fill is on its way) opening the picker,
/// its lock, then who fills them and why an auto fill could not; the picker under them while it is open.
fn who(ui: &mut Ui, vm: &ViewModel, picking: Option<usize>, out: &mut Vec<Action>) {
    let d = &vm.draft.dive;
    let names = vm.names();
    for (i, name) in d.places_in_use().into_iter().enumerate() {
        let label = match d.kind {
            Kind::Pairs => format!("{}'s partner", shown(vm, &names[i.min(1)])),
            _ => format!("Player {}", i + 3),
        };
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(vec2(140.0, CONTROL_H), Layout::left_to_right(Align::Center), |ui| {
                ui.set_width(140.0);
                words(ui, RichText::new(&label).font(body()).color(MUTED));
            });
            let empty = if d.fill == Fill::Hand { "Add" } else { "Auto" };
            let button = name.map_or_else(|| empty.to_string(), |n| shown(vm, n));
            if buttons::boxed_named(ui, &button, &format!("{label}: {button}")).clicked() {
                let open = if picking == Some(i) { None } else { Some(i) };
                out.push(Action::Match(MatchAction::Pick(open)));
            }
            let locked = d.places.get(i).is_some_and(|p| p.locked);
            if buttons::toggle(ui, if locked { "Locked" } else { "Lock" }, locked).clicked() {
                out.push(Action::Match(MatchAction::Lock {
                    place: i,
                    locked: !locked,
                }));
            }
        });
    }
    let options: Vec<(&str, Option<&str>)> = FILLS.iter().map(|(_, name)| (*name, None)).collect();
    let chosen = FILLS.iter().position(|(f, _)| *f == d.fill);
    if let Some(i) = buttons::segmented(ui, "Who fills the places", &options, chosen, ui.available_width()) {
        out.push(Action::Match(MatchAction::SetFill(FILLS[i].0)));
    }
    if let Some(problem) = vm.desk.sheet.as_ref().and_then(|s| s.fill_problem.as_deref()) {
        words(ui, RichText::new(problem).font(body()).color(TEXT_STRONG));
    }
    if let Some(place) = picking {
        picker(ui, vm, place, out);
    }
}

/// The picker for place `place`: the roster as chips, two to a row; a fighter without Stage Dive moves is greyed and
/// says why on hover.
fn picker(ui: &mut Ui, vm: &ViewModel, place: usize, out: &mut Vec<Action>) {
    let Some(roster) = vm.roster.as_ref() else {
        return;
    };
    ui.horizontal(|ui| {
        words(ui, RichText::new("Pick a fighter").font(small()).color(MUTED));
        if buttons::boxed(ui, "Cancel").clicked() {
            out.push(Action::Match(MatchAction::Pick(None)));
        }
    });
    let chip_w = ((ui.available_width() - GAP) / 2.0).floor();
    for pair in roster.fighters.chunks(2) {
        ui.horizontal(|ui| {
            for f in pair {
                let has_moves = f.has_moves(Game::StageDive);
                let scope = ui.add_enabled_ui(has_moves, |ui| {
                    roster_chip(ui, &f.display, f.color, None, None, f.available, chip_w)
                });
                let got = scope.inner;
                if !has_moves {
                    scope.response.on_disabled_hover_text(NO_MOVES);
                } else if got.left || got.right {
                    out.push(Action::Match(MatchAction::SetPlace {
                        place,
                        name: f.name.clone(),
                    }));
                }
            }
        });
    }
}

/// A fighter's shown name: the roster's, else the roster name in sentence case.
fn shown(vm: &ViewModel, name: &str) -> String {
    (vm.roster.as_ref())
        .and_then(|r| r.fighters.iter().find(|f| f.name == name))
        .map_or_else(|| wording::display_name(name), |f| f.display.clone())
}

/// A squad side's name: its instrument's shown name, more than one ("Flutes", "Bari saxes", "Drums").
fn plural(name: &str) -> String {
    let one = wording::display_name(name);
    let lower = one.to_lowercase();
    if ["ss", "x", "sh", "ch"].iter().any(|end| lower.ends_with(end)) {
        format!("{one}es")
    } else if lower.ends_with('s') {
        one
    } else {
        format!("{one}s")
    }
}

/// Each side's name as the fairness line says it: a fighter's name in a one on one or a Free For All, the
/// instrument's plural for a squad, the two fighters for mixed pairs ("Flute and Clarinet").
fn side_names(vm: &ViewModel) -> Vec<String> {
    let sides = vm.draft.dive.settings(&vm.draft.fighters).sides;
    sides
        .iter()
        .map(|side| {
            let first = side.first().map_or("", String::as_str);
            match vm.draft.dive.kind {
                Kind::Squads => plural(first),
                Kind::Pairs => (side.iter().map(|n| shown(vm, n))).collect::<Vec<_>>().join(" and "),
                Kind::Duel | Kind::FreeForAll => shown(vm, first),
            }
        })
        .collect()
}

/// The fairness line (design 8.2, 8.4): why the match cannot be fought while the description says so; "Testing"
/// while its test fights are asked for; then for two sides the left side's share, "Fair · Flutes 48%" when each side
/// wins 40 to 60 %, else "Uneven · Flutes 26%"; for a Free For All the least and the most a fighter wins, "Fair ·
/// Tuba 22% to Flute 28%" when every fighter is within 7 points of an even share, else "Uneven · ...", and "Fair · each
/// 25%" when they all win the same; the engine's words when it could not test. Fair is the engine's judgement
/// (`bf_story::fair_shares`, on the shares as they are, not as rounded), so the line agrees with the desk's Balance
/// row.
pub fn fairness_line(vm: &ViewModel) -> String {
    if let Some(problem) = &vm.fight_problem {
        return problem.clone();
    }
    let Some(Some(tested)) = vm.desk.sheet.as_ref().map(|s| s.tested.as_ref()) else {
        return "Testing the match".to_string();
    };
    match tested {
        Ok(shares) => shares_line(vm, shares, "Uneven").unwrap_or_else(|| "Testing the match".to_string()),
        Err(words) => words.clone(),
    }
}

/// A Stage Dive's shares in words, as the fairness line says them: "Fair · Flutes 48%", "Fair · Tuba 22% to Flute
/// 28%", "Fair · each 25%"; `unfair` in place of Fair when they are not fair (`bf_story::fair_shares` with the
/// match's kind's band, the engine's judgement:
/// the setup sheet's "Uneven", the desk's Balance row's "Can't make as Stage Dive"). `None` when the shares are not
/// the draft's sides.
pub fn shares_line(vm: &ViewModel, shares: &[f64], unfair: &str) -> Option<String> {
    let names = side_names(vm);
    if shares.len() != names.len() || shares.is_empty() {
        return None;
    }
    let verdict = if bf_story::fair_shares(shares, vm.draft.dive.kind == Kind::FreeForAll) {
        "Fair"
    } else {
        unfair
    };
    let pct = |share: f64| (share * 100.0).round() as i64;
    if shares.len() == 2 {
        return Some(format!("{verdict} · {} {}%", names[0], pct(shares[0])));
    }
    let order = |pick: fn(f64, f64) -> bool| {
        (0..shares.len())
            .reduce(|a, b| if pick(shares[b], shares[a]) { b } else { a })
            .unwrap_or(0)
    };
    let (least, most) = (order(|b, a| b < a), order(|b, a| b > a));
    if pct(shares[least]) == pct(shares[most]) {
        return Some(format!("{verdict} · each {}%", pct(shares[least])));
    }
    Some(format!(
        "{verdict} · {} {}% to {} {}%",
        names[least],
        pct(shares[least]),
        names[most],
        pct(shares[most])
    ))
}

/// The stage map of the draft's match: each fighter on its start square in its colour, by side.
fn map_of(vm: &ViewModel) -> StageMap {
    let d = &vm.draft.dive;
    let names: Vec<String> = (d.settings(&vm.draft.fighters).sides.into_iter()).flatten().collect();
    let squares = d.squares();
    let fighters = names
        .iter()
        .zip(squares)
        .enumerate()
        .map(|(i, (name, square))| {
            let entry = (vm.roster.as_ref()).and_then(|r| r.fighters.iter().find(|f| &f.name == name));
            MapFighter {
                name: entry.map_or_else(|| "Add".to_string(), |f| f.display.clone()),
                color: entry.map_or(NOBODY, |f| f.color),
                square,
                side: d.side_of(i),
            }
        })
        .collect();
    StageMap {
        n: d.stage_side(),
        fighters,
    }
}

#[cfg(test)]
mod tests {
    use bf_core::fightfile::Game;

    use super::*;
    use crate::model::desk::MatchSheet;
    use crate::model::draft::Place;

    fn vm(tested: Option<Result<Vec<f64>, String>>) -> ViewModel {
        let mut vm = crate::fixtures::recipe::vm();
        vm.draft.game = Game::StageDive;
        vm.desk.sheet = Some(MatchSheet {
            tested,
            ..MatchSheet::default()
        });
        vm
    }

    /// The fairness line in words: the left side's share for two sides, by its plural for a squad; the least and the
    /// most for a Free For All, fair within 7 points of an even share; the engine's words, and the description's
    /// problem first.
    #[test]
    fn fairness_words() {
        assert_eq!(fairness_line(&vm(None)), "Testing the match");
        assert_eq!(fairness_line(&vm(Some(Ok(vec![0.48, 0.52])))), "Fair · Flutes 48%");
        assert_eq!(fairness_line(&vm(Some(Ok(vec![0.26, 0.74])))), "Uneven · Flutes 26%");
        // fair as the engine judges it (Task 21b): 39.6% shows as 40% and is still uneven
        assert_eq!(fairness_line(&vm(Some(Ok(vec![0.396, 0.604])))), "Uneven · Flutes 40%");
        assert_eq!(fairness_line(&vm(Some(Err("Not yet.".to_string())))), "Not yet.");
        let mut v = vm(Some(Ok(vec![0.6, 0.4])));
        v.draft.dive.kind = Kind::Duel;
        assert_eq!(fairness_line(&v), "Fair · Flute 60%");
        v.draft.dive.kind = Kind::Pairs;
        v.draft.dive.places = vec![
            Place {
                name: Some("CLARINET".to_string()),
                locked: false,
            },
            Place::default(),
        ];
        assert_eq!(fairness_line(&v), "Fair · Flute and Clarinet 60%");
        v.draft.dive.kind = Kind::FreeForAll;
        v.draft.dive.players = 3;
        v.desk.sheet = Some(MatchSheet {
            tested: Some(Ok(vec![0.30, 0.27, 0.43])),
            ..MatchSheet::default()
        });
        assert_eq!(fairness_line(&v), "Uneven · Trombone 27% to Clarinet 43%");
        v.desk.sheet = Some(MatchSheet {
            tested: Some(Ok(vec![0.36, 0.30, 0.34])),
            ..MatchSheet::default()
        });
        assert_eq!(fairness_line(&v), "Fair · Trombone 30% to Flute 36%");
        // every share the same (the fake seam's answer for any Free For All): one share for all
        v.draft.dive.players = 4;
        v.desk.sheet = Some(MatchSheet {
            tested: Some(Ok(vec![0.25; 4])),
            ..MatchSheet::default()
        });
        assert_eq!(fairness_line(&v), "Fair · each 25%");
        v.fight_problem = Some("Pick a fighter where it says Add.".to_string());
        assert_eq!(fairness_line(&v), "Pick a fighter where it says Add.");
    }

    #[test]
    fn squads_are_named_in_the_plural() {
        assert_eq!(
            ["FLUTE", "BARI SAX", "DRUMS", "CONTRABASS", "BAGPIPES"].map(plural),
            ["Flutes", "Bari saxes", "Drums", "Contrabasses", "Bagpipes"]
        );
    }

    /// The map shows the match as set: each fighter on its square, by side, a place nobody fills as Add in grey.
    #[test]
    fn the_map_is_the_match() {
        let mut v = vm(None);
        let map = map_of(&v);
        assert_eq!((map.n, map.fighters.len()), (7, 6));
        assert_eq!(map.fighters[0].name, "Flute");
        assert_eq!(map.fighters[5].side, Some(1));
        v.draft.dive.kind = Kind::FreeForAll;
        let map = map_of(&v);
        assert_eq!((map.n, map.fighters.len()), (6, 4));
        assert_eq!((map.fighters[3].name.as_str(), map.fighters[3].color), ("Add", NOBODY));
        assert!(map.fighters.iter().all(|f| f.side.is_none()));
    }
}
