//! The filters of the seed search, in the Fighters row's More panel: the winner, when the K.O. lands, the lead
//! changes, an ability, the fights outside the beat sheet, and the box that watches one seed. (The fights found are
//! the fight cards, `cards.rs`.) And when a search has looked at so many fights without one that fits that the
//! match-up is likely uneven ([`finds_no_fit`]).
//!
//! In a Bar Fight a line stands where Boxing sets the K.O.'s seconds, since the tempo decides them; its finishes are its
//! cards' tags, and the moves are its own.
//!
//! Drawn from the view model alone, pushing what the owner does; the only thing remembered is egui's own: the text
//! typed into the watch box.

use bf_core::fightfile::Game;
use bf_dive::kit::{Slot, kit};
use egui::{Align, Key, Label, Layout, Rect, RichText, Sense, Ui, UiBuilder, vec2};

use crate::model::bar;
use crate::model::shortlist::{FilterSpec, Finish};
use crate::model::story::{BAR_PHOTO_FINISH, COMEBACK, STOMP};
use crate::state::{Action, ViewModel};
use crate::theme::{LINE_SOFT, MUTED, TEXT, VALUE_W, body, section};
use crate::widgets::buttons;
use crate::widgets::fields::{self, Unit};
use crate::wording;

/// The filters column's width.
pub const FILTERS_W: f32 = 230.0;
/// Its padding: 12 at the sides, 14 above and below.
const FILTERS_PAD: (f32, f32) = (12.0, 14.0);
/// The gap between two groups of the filters column.
const GROUP_GAP: f32 = 14.0;
/// The gap between a group's label and its control.
const LABEL_GAP: f32 = 5.0;
/// The gap between the watch box and its button.
const WATCH_GAP: f32 = 4.0;
/// The K.O. filter's range, in seconds (the state keeps the bounds inside it too), and the lead changes'. A value
/// field steps a hundredth of its range per arrow press, so 0 to 100 steps the whole number by one.
const KO_RANGE: (f64, f64) = (30.0, 58.0);
const CHANGES_RANGE: (f64, f64) = (0.0, 100.0);

/// The switch's words.
pub const SHOW_OUTSIDE: &str = "Show fights outside the beat sheet";
/// Why "Watch" cannot be used.
pub const WHOLE_NUMBER: &str = "Type a whole number";
/// After this many seeds with no fight that fits, the screen says the match-up is likely uneven and offers
/// Auto-balance. The kit's own search tries seeds 1 to 4,000; 5,000 is the budget milestone 3 Task 59 searched the
/// crossovers with, and found pairs with no fit there at an even handicap (Cello against Flute: none in 20,000). A
/// pair that does fit, at a rate `p` a seed, shows the words wrongly with chance `(1 - p)^5000`: under 1 in 100 at
/// `p` = 0.1 % (a fit in 1,000 fights), about 1 in 12 at 0.05 %.
pub const NO_FIT_AFTER: u64 = 5_000;

/// The search has checked [`NO_FIT_AFTER`] seeds or more and found no fight that fits.
pub fn finds_no_fit(vm: &ViewModel) -> bool {
    vm.shortlist.fits_total == 0 && vm.shortlist.checked >= NO_FIT_AFTER
}

/// A seed typed into the watch box: a whole number from 0 to 9,223,372,036,854,775,807, digits only, with spaces
/// around it allowed.
pub fn parse_seed(text: &str) -> Option<u64> {
    let text = text.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<u64>().ok().filter(|&seed| seed <= i64::MAX as u64)
}

// ---------------------------------------------------------------------------------------------------------------
// The filters
// ---------------------------------------------------------------------------------------------------------------

/// Text that is read, not clicked or selected, cut short with an ellipsis when it does not fit.
fn plain(ui: &mut Ui, text: RichText) -> egui::Response {
    ui.add(Label::new(text).selectable(false).truncate())
}

/// A group's label: body, `MUTED`.
fn group_label(ui: &mut Ui, text: &str) {
    plain(ui, RichText::new(text).font(body()).color(MUTED));
    ui.add_space(LABEL_GAP);
}

/// A 1 px `LINE_SOFT` divider across `ui`.
fn divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, LINE_SOFT);
}

/// Pushes `spec` when it differs from what the view model has.
fn push_filters(vm: &ViewModel, spec: FilterSpec, out: &mut Vec<Action>) {
    if spec != vm.filters {
        out.push(Action::SetFilters(spec));
    }
}

pub(crate) fn filters_column(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let inner = ui.max_rect().shrink2(vec2(FILTERS_PAD.0, FILTERS_PAD.1));
    let width = inner.width().max(0.0);
    let mut top = ui.new_child(
        UiBuilder::new()
            .id_salt("top")
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    top.spacing_mut().item_spacing.y = 0.0;
    let ui = &mut top;
    let names = vm.names();
    let filters = &vm.filters;

    plain(ui, RichText::new("Filters").font(section()).color(TEXT));
    ui.add_space(GROUP_GAP);

    group_label(ui, "Winner");
    let options = [("Any", None), (names[0].as_str(), None), (names[1].as_str(), None)];
    let chosen = filters.winner.filter(|&w| w < 2).map_or(0, |w| w + 1);
    if let Some(i) = buttons::segmented(ui, "Winner", &options, Some(chosen), width) {
        let winner = i.checked_sub(1);
        push_filters(
            vm,
            FilterSpec {
                winner,
                ..filters.clone()
            },
            out,
        );
    }
    ui.add_space(GROUP_GAP);

    let game = vm.draft.game;
    if game == Game::Boxing {
        ko_fields(ui, vm, width, out);
    } else {
        let line = RichText::new(bar::ko_line(vm.draft.tempo_bpm()))
            .font(body())
            .color(TEXT);
        ui.add(Label::new(line).selectable(false).wrap());
    }
    ui.add_space(GROUP_GAP);

    group_label(ui, "Lead changes");
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        plain(ui, RichText::new("At least").font(body()).color(MUTED));
        let mut changes = f64::from(filters.min_lead_changes);
        let unit = Unit {
            prefix: "",
            suffix: "",
            decimals: 0,
        };
        fields::value_field(ui, "Lead changes, at least", &mut changes, CHANGES_RANGE, unit, VALUE_W);
        let changes = changes.round() as u32;
        if changes != filters.min_lead_changes {
            push_filters(
                vm,
                FilterSpec {
                    min_lead_changes: changes,
                    ..filters.clone()
                },
                out,
            );
        }
    });
    ui.add_space(GROUP_GAP);

    group_label(ui, "Finish");
    let finishes = finishes_of(game);
    let options: Vec<(&str, Option<&str>)> = finishes.iter().map(|(_, word, _)| (*word, None)).collect();
    let chosen = finishes.iter().position(|f| f.0 == filters.finish);
    let hint = finishes
        .iter()
        .filter_map(|f| f.2.as_deref())
        .collect::<Vec<_>>()
        .join("\n");
    let picked = ui.scope(|ui| buttons::segmented(ui, "Finish", &options, chosen, width));
    if !hint.is_empty() {
        picked.response.on_hover_text(hint);
    }
    if let Some(i) = picked.inner {
        push_filters(
            vm,
            FilterSpec {
                finish: finishes[i].0,
                ..filters.clone()
            },
            out,
        );
    }
    ui.add_space(GROUP_GAP);

    group_label(ui, "This ability lands");
    // "Any ability", then the left card's three abilities and the right card's.
    let abilities = moves(vm);
    let mut options = vec!["Any ability".to_string()];
    options.extend(abilities.iter().map(|(name, _)| name.clone()));
    let chosen = filters
        .ability
        .as_deref()
        .and_then(|key| abilities.iter().position(|(_, k)| k == key))
        .map_or(0, |i| i + 1);
    if let Some(i) = buttons::dropdown(ui, "This ability lands", &options, chosen, width) {
        let ability = i.checked_sub(1).map(|i| abilities[i].1.clone());
        push_filters(
            vm,
            FilterSpec {
                ability,
                ..filters.clone()
            },
            out,
        );
    }
    ui.add_space(GROUP_GAP);

    divider(ui);
    ui.add_space(GROUP_GAP);
    show_outside(ui, vm, out);

    watch_box(ui, inner, out);
}

/// The finishes `game` can be searched for: the filter, its word on the switch, and what it means where the word alone does
/// not say it. A Bar Fight's are the tags its cards show, with their numbers.
fn finishes_of(game: Game) -> Vec<(Finish, &'static str, Option<String>)> {
    match game {
        Game::Boxing | Game::StageDive => vec![
            (Finish::Any, "Any", None),
            (Finish::Close, "Close", None),
            (Finish::Comeback, "Comeback", None),
        ],
        Game::BarFight => vec![
            (Finish::Any, "Any", None),
            (
                Finish::Close,
                "Close",
                Some(format!(
                    "Close finish: the winners keep {BAR_PHOTO_FINISH:.0} HP or less."
                )),
            ),
            (
                Finish::Comeback,
                "Comeback",
                Some(format!("Comeback: the winners were {COMEBACK:.0} HP or more behind.")),
            ),
            (
                Finish::Stomp,
                "Stomp",
                Some(format!("Stomp: the winners keep {STOMP:.0} HP or more.")),
            ),
        ],
    }
}

/// The moves a fight of the desk's game can show, the left fighter's three and then the right one's (a Stage Dive's are
/// everybody's in it): each as shown, and as the filter stores it (Boxing's by the roster's name, the other two's by the
/// kit's).
fn moves(vm: &ViewModel) -> Vec<(String, String)> {
    let shown = |name: &str| (wording::move_name(name), name.to_string());
    if vm.draft.game == Game::StageDive {
        let mut everyone = vm.draft.everyone_in(Game::StageDive);
        let mut seen = std::collections::BTreeSet::new();
        everyone.retain(|name| seen.insert(name.clone()));
        let of = |name: &String| {
            let moves = kit(name)?;
            Some([Slot::Lv2, Slot::Lv3, Slot::Low].map(|slot| shown(moves.mv(slot).name)))
        };
        return everyone.iter().filter_map(of).flatten().collect();
    }
    let of = |side: usize| -> Vec<(String, String)> {
        match vm.draft.game {
            Game::Boxing => vm
                .fighter(side)
                .and_then(|f| f.card.as_ref())
                .map_or_else(Vec::new, |card| {
                    card.abilities.iter().map(|a| (a.name.clone(), a.key.clone())).collect()
                }),
            Game::BarFight | Game::StageDive => bf_barfight::kit::kit(&vm.draft.fighters[side])
                .map_or_else(Vec::new, |kit| kit.specials.iter().map(|s| shown(s.name)).collect()),
        }
    };
    [0, 1].into_iter().flat_map(of).collect()
}

/// "K.O. lands between" and its two fields, in seconds.
fn ko_fields(ui: &mut Ui, vm: &ViewModel, width: f32, out: &mut Vec<Action>) {
    let filters = &vm.filters;
    group_label(ui, "K.O. lands between");
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let and = ui.painter().layout_no_wrap("and".to_owned(), body(), MUTED).size().x;
        let field_w = ((width - and - 16.0) / 2.0).floor();
        let unit = Unit {
            prefix: "",
            suffix: " s",
            decimals: 1,
        };
        let (mut from, mut to) = filters.ko;
        fields::value_field(ui, "Earliest K.O.", &mut from, KO_RANGE, unit, field_w);
        plain(ui, RichText::new("and").font(body()).color(MUTED));
        fields::value_field(ui, "Latest K.O.", &mut to, KO_RANGE, unit, field_w);
        if (from, to) != filters.ko {
            push_filters(
                vm,
                FilterSpec {
                    ko: (from, to),
                    ..filters.clone()
                },
                out,
            );
        }
    });
}

/// The switch "Show fights outside the beat sheet". Its words take two lines in the column, so they wrap inside it;
/// the switch and its words are one control, and clicking the words turns it over too.
fn show_outside(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let on = vm.filters.show_outside;
    if buttons::wrapped_switch(ui, SHOW_OUTSIDE, on, ui.available_width()).clicked() {
        push_filters(
            vm,
            FilterSpec {
                show_outside: !on,
                ..vm.filters.clone()
            },
            out,
        );
    }
}

/// At the bottom of the column, under a divider: "Watch any seed", the box for a seed number and "Watch", which
/// asks for that seed (Enter in the box does the same) and says why when what is typed is not a seed.
fn watch_box(ui: &mut Ui, inner: Rect, out: &mut Vec<Action>) {
    let mut bottom = ui.new_child(
        UiBuilder::new()
            .id_salt("watch")
            .max_rect(inner)
            .layout(Layout::bottom_up(Align::Min)),
    );
    let ui = &mut bottom;
    ui.spacing_mut().item_spacing.y = 0.0;
    let text_id = ui.scope_id().with("seed to watch");
    let mut text: String = ui.data(|d| d.get_temp(text_id)).unwrap_or_default();
    let seed = parse_seed(&text);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = WATCH_GAP;
        let button_w = ui.painter().layout_no_wrap("Watch".to_owned(), body(), TEXT).size().x + 20.0;
        let field_w = (inner.width() - button_w.ceil() - WATCH_GAP).floor();
        let field = fields::text_line(ui, "Seed to watch", &mut text, "Seed number", field_w);
        let entered = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let watch = match seed {
            Some(_) => buttons::boxed(ui, "Watch").clicked(),
            None => {
                buttons::disabled(ui, "Watch", WHOLE_NUMBER);
                false
            }
        };
        if let Some(seed) = seed.filter(|_| watch || entered) {
            out.push(Action::SelectSeed(seed));
        }
    });
    ui.data_mut(|d| d.insert_temp(text_id, text));
    ui.add_space(LABEL_GAP);
    plain(ui, RichText::new("Watch any seed").font(body()).color(MUTED));
    ui.add_space(GROUP_GAP);
    divider(ui);
}
