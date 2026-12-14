//! The autopilot's run in the state (UR3): the plan, Start, the run's finding one pair at a time, picks into the
//! queue, following each pair's job, the summary and the usual run starting by itself.
//!
//! Built in Task 5 of the autopilot plan (`docs/superpowers/plans/2026-12-14-autopilot.md`); until then the
//! actions and answers below change nothing but the view.

use std::collections::{BTreeMap, BTreeSet};

use super::{AppState, Effect};
use crate::model::autopilot::{AutopilotBook, PairShow, PlanRow, PostRule, Rule, SelfStart, Trust, When};
use crate::model::draft::Draft;
use crate::model::requests::RequestRow;
use crate::model::story::StoryView;
use crate::model::take::Frame;
use crate::seam::Event;

/// What the Autopilot view draws from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutopilotView {
    /// The house rules, the usual run and the current (or last) run, as kept in `config/autopilot.toml`.
    pub book: AutopilotBook,
    /// The plan being made, until Start.
    pub plan: PlanView,
    /// The run plan's title cards, by the key they were asked with (`Command::PlanCard`).
    pub cards: BTreeMap<u64, Frame>,
    /// This PC says when it is idle (When the PC is idle can be chosen).
    pub idle_known: bool,
}

/// The plan, until Start: the request rows, what is ticked, the pairs added by hand, the dial, When and each
/// pair's show.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanView {
    pub rows: Vec<PlanRow>,
    /// The ticked rows' fights ("Flute vs Tuba").
    pub ticked: BTreeSet<String>,
    /// Pairs typed in by hand, roster names, left then right.
    pub added: Vec<[String; 2]>,
    pub trust: Trust,
    pub when: When,
    /// Each pair's arena, mood, theme and tempo, in the run plan's order (ticked rows, then added pairs).
    pub shows: Vec<PairShow>,
    /// The run plan's columns changed by hand for this run.
    pub edited: BTreeSet<CellKind>,
    /// The house rules table is open.
    pub editing_rules: bool,
}

impl Default for PlanView {
    fn default() -> PlanView {
        PlanView {
            rows: Vec::new(),
            ticked: BTreeSet::new(),
            added: Vec::new(),
            trust: Trust::FindIPick,
            when: When::TONIGHT,
            shows: Vec::new(),
            edited: BTreeSet::new(),
            editing_rules: false,
        }
    }
}

/// One pair of the run plan.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanPair {
    /// Roster names, left then right.
    pub fighters: [String; 2],
    /// The request's place in the request list, when the pair comes from one.
    pub request: Option<usize>,
}

impl PlanView {
    /// The run plan's pairs in its order: the ticked rows as the list orders them, then the pairs added by hand.
    /// `shows` follows this order.
    pub fn pairs(&self) -> Vec<PlanPair> {
        let ticked = self.rows.iter().filter(|r| self.ticked.contains(&r.fight));
        let from_rows = ticked.filter_map(|r| {
            r.fighters.clone().map(|fighters| PlanPair {
                fighters,
                request: Some(r.index),
            })
        });
        let added = self.added.iter().map(|f| PlanPair {
            fighters: f.clone(),
            request: None,
        });
        from_rows.chain(added).collect()
    }
}

/// One of a run plan pair's menus, with its new value.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    /// A `picture.venue` word.
    Arena(String),
    /// A Main Event mood word.
    Mood(String),
    /// A theme's id.
    Theme(String),
}

/// Which of the run plan's columns (and house rules) a change is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CellKind {
    Arena,
    Mood,
    Theme,
}

/// What the owner does on the Autopilot view.
#[derive(Clone, Debug, PartialEq)]
pub enum AutopilotAction {
    /// Tick or untick a request row (by its fight).
    Tick {
        fight: String,
        on: bool,
    },
    /// Add a pair typed by hand (roster names).
    AddPair([String; 2]),
    /// Take out the run plan's pair at this place.
    RemovePair(usize),
    SetTrust(Trust),
    SetWhen(When),
    /// Change one pair's arena, mood or theme for this run.
    SetCell {
        pair: usize,
        cell: Cell,
    },
    /// Keep this column's change as a house rule.
    SaveCell(CellKind),
    SetRule {
        kind: CellKind,
        rule: Rule,
    },
    SetPostRule(PostRule),
    /// Open or close the house rules table.
    EditRules(bool),
    /// "Save as my usual run": the dial, When and the number ticked.
    SaveUsual,
    SetSelfStart(SelfStart),
    Start,
    /// Stop the run: its finding ends.
    Stop,
    /// "Make it anyway": find the pair at this place again with one lead change allowed.
    Anyway(usize),
    /// Play the video of the pair at this place with the PC's own player.
    PlayVideo(usize),
    /// Show the video of the pair at this place in its folder.
    ShowVideo(usize),
    /// Clear an ended run and plan the next.
    PlanNext,
}

/// What the run keeps beside the view: built in Task 5.
#[derive(Debug, Default)]
pub(crate) struct Lane {}

impl AppState {
    /// One of the Autopilot view's actions.
    pub(super) fn autopilot_action(&mut self, _action: AutopilotAction, _fx: &mut Vec<Effect>) {}

    /// The finding lane's answers (`FindProgress`, `Found`, `FindFailed`, `FindStopped`) and the run plan's title
    /// cards (`PlanCard`).
    pub(super) fn autopilot_event(&mut self, _event: Event, _fx: &mut Vec<Effect>) {}

    /// The Autopilot view was opened.
    pub(super) fn autopilot_opened(&mut self, _fx: &mut Vec<Effect>) {}

    /// After every action and event, once a frame, from `poll_upkeep`: the plan's rows, pausing the finding for
    /// desk work, the usual run starting by itself.
    pub(crate) fn autopilot_tick(&mut self, _fx: &mut Vec<Effect>) {}

    /// The fight `story` was picked for pair `pair` of the run (on the wall, or by the run itself).
    #[expect(dead_code, reason = "the wall calls it from the autopilot plan's Task 7")]
    pub(crate) fn autopilot_pick(&mut self, _pair: usize, _story: StoryView, _fx: &mut Vec<Effect>) {}

    /// The run is finding a pair now.
    #[expect(dead_code, reason = "the health lane asks it from the autopilot plan's Task 5")]
    pub(crate) fn finding(&self) -> bool {
        false
    }

    /// The whole fight of a run's pair, fixed at Start.
    #[expect(dead_code, reason = "Start uses it from the autopilot plan's Task 5")]
    pub(crate) fn new_run_draft(
        &self,
        fighters: &[String; 2],
        _request: Option<&RequestRow>,
        _show: &PairShow,
    ) -> Draft {
        Draft {
            fighters: fighters.clone(),
            ..self.vm.draft.clone()
        }
    }

    /// The book kept in `config/autopilot.toml`, as the app starts.
    pub fn set_autopilot_book(&mut self, book: AutopilotBook) {
        self.vm.autopilot.book = book;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::health::Health;

    fn row(index: usize, fight: &str, fighters: Option<[&str; 2]>) -> PlanRow {
        PlanRow {
            index,
            fight: fight.to_string(),
            fighters: fighters.map(|f| f.map(str::to_string)),
            health: Health::Unchecked,
            tickable: fighters.is_some(),
            why: None,
        }
    }

    #[test]
    fn the_run_plan_lists_ticked_rows_in_list_order_then_added_pairs() {
        let plan = PlanView {
            rows: vec![
                row(0, "Flute vs Tuba", Some(["FLUTE", "TUBA"])),
                row(2, "Marimba vs Vibraphone", None),
                row(3, "Cornet vs Trumpet", Some(["CORNET", "TRUMPET"])),
                row(5, "Alto Sax vs Clarinet", Some(["ALTO_SAX", "CLARINET"])),
            ],
            ticked: ["Alto Sax vs Clarinet", "Flute vs Tuba", "Marimba vs Vibraphone"]
                .map(str::to_string)
                .into(),
            added: vec![["PIANO".to_string(), "ORGAN".to_string()]],
            ..PlanView::default()
        };
        let pairs: Vec<_> = plan.pairs().into_iter().map(|p| (p.fighters, p.request)).collect();
        let f = |a: &str, b: &str| [a.to_string(), b.to_string()];
        assert_eq!(
            pairs,
            vec![
                (f("FLUTE", "TUBA"), Some(0)),
                (f("ALTO_SAX", "CLARINET"), Some(5)),
                (f("PIANO", "ORGAN"), None),
            ]
        );
    }
}
