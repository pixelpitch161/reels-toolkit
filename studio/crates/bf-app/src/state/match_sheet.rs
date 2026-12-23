//! Stage Dive's Match row and its setup sheet: the kind of fight, who fights, the stage and where everyone starts; the
//! stage menu with the user's own stages, and the stage builder.
//!
//! What the sheet changes feeds the fight (`DiveDraft::settings`), so `settle` begins a new generation for it as for any
//! other change, and Balance sets its dials again at once, also while the sheet is open (`kick`): the sheet says whom the
//! stage helps, and what is wrong with it. Find fights waits for Done. The sheet belongs to the desk: leaving the desk or
//! opening a drawer is Done.
//!
//! The user's own stages are the stage book's (`ViewModel::stages`), saved with every change (`Effect::SaveStages`). A
//! fight keeps its own copy of its stage, so one that is changed or deleted later stays as it was in every fight made on
//! it. With the menu's switch on, every new fight gets a rolled stage (`AppState::new_stage`).

use bf_core::fightfile::{FREE_FOR_ALL, Game, TEAM};
use bf_dive::stage::Mirror;

use super::{AppState, Effect};
use crate::model::desk::{MatchSheet, SheetPage, StageMenu};
use crate::model::draft::{DiveDraft, Kind, Start};
use crate::model::stage_builder::{Brush, Builder, Dial, surprise};
use crate::model::stages::{OwnStage, StageChoice};

/// What a rolled stage is called until the user keeps it under a name.
pub const SURPRISE_NAME: &str = "A surprise";

/// What the owner does on the setup sheet.
#[derive(Clone, Debug, PartialEq)]
pub enum MatchAction {
    /// The Match row: the sheet opens over the desk (a Stage Dive only).
    Open,
    /// Done (or a click beside the sheet): the sheet closes, and Find fights runs for the match as set.
    Done,
    /// Escape: what is open last closes, the picker, the builder and the stage menu before the sheet.
    Back,
    SetKind(Kind),
    /// Teams: how many fighters a side has.
    SetASide(u8),
    /// Free For All: how many fight.
    SetPlayers(u8),
    /// The picker opens for a spot, or (`None`) closes.
    Pick(Option<usize>),
    /// The fighter `name` (one with Stage Dive moves) goes on spot `spot`.
    SetSpot {
        spot: usize,
        name: String,
    },
    /// A whole side is its first fighter's instrument.
    AllOne(usize),
    /// Where everyone starts (the dice again is a new roll).
    SetStart(Start),
    /// The map's drag: the fighter of spot `spot` to square `to`.
    Move {
        spot: usize,
        to: [u8; 2],
    },
    Stage(StageAction),
    Build(BuildAction),
    /// The fight goes on the stage the desk offers because its own does not do. Works while the sheet is closed too.
    TakeOffer(StageChoice),
}

/// What the owner does about the stage.
#[derive(Clone, Debug, PartialEq)]
pub enum StageAction {
    /// The stage menu opens.
    Menu,
    /// The fight goes on this stage, and the fight's page shows.
    Use(StageChoice),
    /// Surprise me: the fight goes on a stage nobody has seen.
    Surprise,
    /// "Surprise me for every new fight".
    SurpriseEvery(bool),
    /// The user's stage of the first name gets the second (as typed); `None` leaves its name alone.
    Rename(Option<(String, String)>),
    /// The new name as typed is the stage's from now on.
    TakeName,
    /// Delete the user's stage of this name: asked first; `None` keeps it.
    AskDelete(Option<String>),
    /// The question's Delete.
    Delete(String),
    /// The builder opens with a new stage.
    New,
    /// The builder opens with the stage the fight is on, or the user's stage of this name.
    Edit(Option<String>),
}

/// What the owner does in the stage builder.
#[derive(Clone, Debug, PartialEq)]
pub enum BuildAction {
    /// The brush comes over a square; the first one begins a stroke.
    Paint((usize, usize)),
    /// The stroke ends.
    Lift,
    Brush(Brush),
    Mirror(Option<Mirror>),
    /// One more (or less) of something.
    Step {
        dial: Dial,
        more: bool,
    },
    /// The islands lie front to back, or side by side.
    Lie(bool),
    /// Surprise me.
    Roll,
    /// Bridges to the islands nobody can reach.
    LinkUp,
    Undo,
    Name(String),
    /// The stage is kept under its name and the fight goes on it.
    Save,
}

impl AppState {
    /// One of the sheet's actions. Only a Stage Dive has the sheet, and only Open and TakeOffer work while it is closed.
    pub(super) fn match_action(&mut self, action: MatchAction, fx: &mut Vec<Effect>) {
        if self.vm.draft.game != Game::StageDive {
            return;
        }
        if action == MatchAction::Open {
            if self.vm.desk.sheet.is_none() {
                self.vm.desk.sheet = Some(MatchSheet::default());
            }
            // the owner is working on its fight
            self.vm.waiting = false;
            return;
        }
        if let MatchAction::TakeOffer(stage) = action {
            self.use_stage(stage);
            return;
        }
        let Some(sheet) = self.vm.desk.sheet.as_mut() else {
            return;
        };
        match action {
            MatchAction::Open | MatchAction::TakeOffer(_) => {}
            // `settle` (at the end of `dispatch`) starts Find fights
            MatchAction::Done => self.vm.desk.sheet = None,
            MatchAction::Back => match &sheet.page {
                SheetPage::Builder(_) => sheet.page = SheetPage::Stages(StageMenu::default()),
                SheetPage::Stages(_) => sheet.page = SheetPage::Fight,
                SheetPage::Fight if sheet.picking.is_some() => sheet.picking = None,
                SheetPage::Fight => self.vm.desk.sheet = None,
            },
            MatchAction::Pick(spot) => {
                let heads = self.vm.draft.dive.heads();
                sheet.picking = spot.filter(|&s| s < heads);
            }
            MatchAction::SetSpot { spot, name } => {
                if self.put_fighter(spot, &name)
                    && let Some(sheet) = self.vm.desk.sheet.as_mut()
                {
                    sheet.picking = None;
                }
            }
            MatchAction::Stage(action) => self.stage_action(action, fx),
            MatchAction::Build(action) => self.build_action(action, fx),
            action => self.change_match(action),
        }
    }

    /// The kind, the numbers and the start.
    fn change_match(&mut self, action: MatchAction) {
        let roll = self.next_roll();
        let mut d = self.vm.draft.dive.clone();
        match action {
            MatchAction::SetKind(kind) => d.kind = kind,
            MatchAction::SetASide(n) => d.a_side = n.clamp(TEAM.0 as u8, TEAM.1 as u8),
            MatchAction::SetPlayers(n) => d.players = n.clamp(FREE_FOR_ALL.0 as u8, FREE_FOR_ALL.1 as u8),
            MatchAction::AllOne(side) => d.all_one(side),
            MatchAction::SetStart(start) if start.fits(d.kind) => d.start_from(start, roll),
            MatchAction::Move { spot, to } => _ = d.move_to(spot, to),
            _ => {}
        }
        if d.counts() != self.vm.draft.dive.counts() || d.kind != self.vm.draft.dive.kind {
            if let Some(sheet) = self.vm.desk.sheet.as_mut() {
                sheet.picking = None;
            }
            self.set_match(d, roll);
        } else {
            self.vm.draft.dive = d;
        }
    }

    /// The draft's match is `d` from now on, whose kind, number or stage is another: everybody who is missing comes from
    /// the roster, and the start stays where it still fits.
    fn set_match(&mut self, mut d: DiveDraft, roll: u64) {
        d.fill_up(&self.vm.draft.fighters, &self.pool(), roll);
        d.settle(roll);
        self.vm.draft.dive = d;
    }

    /// The fight goes on `stage`.
    fn use_stage(&mut self, stage: StageChoice) {
        if stage != self.vm.draft.dive.stage {
            let roll = self.next_roll();
            let mut d = self.vm.draft.dive.clone();
            d.stage = stage;
            self.set_match(d, roll);
        }
    }

    /// Puts `name` on `spot` of the match, the pair's first fighters too (`DiveDraft::put`). `false`, and nothing
    /// changes, for a fighter with no Stage Dive moves, and when both teams would be one and the same instrument.
    fn put_fighter(&mut self, spot: usize, name: &str) -> bool {
        let mut d = self.vm.draft.dive.clone();
        if !self.offered(name) || spot >= d.heads() {
            return false;
        }
        let mut pair = self.vm.draft.fighters.clone();
        if d.everyone(&pair)[spot] == name {
            return true;
        }
        if !d.put(&mut pair, spot, name) {
            return false;
        }
        self.vm.draft.dive = d;
        if pair != self.vm.draft.fighters {
            self.new_pair(pair);
        }
        true
    }

    /// Whether the picker may put `name` on `spot`; otherwise why not, in words.
    pub fn spot_refused(vm: &super::ViewModel, spot: usize, name: &str) -> Option<&'static str> {
        let mut d = vm.draft.dive.clone();
        let mut pair = vm.draft.fighters.clone();
        (spot < d.heads() && !d.put(&mut pair, spot, name)).then_some(BOTH_ONE)
    }

    /// Whether a spot may take `name`: a fighter of the roster that is in the app and has Stage Dive moves.
    pub(crate) fn offered(&self, name: &str) -> bool {
        (self.vm.roster.as_ref())
            .is_some_and(|r| (r.fighters.iter()).any(|f| f.name == name && f.available && f.has_moves(Game::StageDive)))
    }

    /// Everybody a spot may take, by roster name.
    pub(super) fn pool(&self) -> Vec<String> {
        let fighters = self.vm.roster.iter().flat_map(|r| &r.fighters);
        (fighters.filter(|f| f.available && f.has_moves(Game::StageDive)))
            .map(|f| f.name.clone())
            .collect()
    }

    /// The next roll of the dice's seed: the music seed and how many times the dice were rolled.
    pub(super) fn next_roll(&mut self) -> u64 {
        self.dice_rolls += 1;
        self.vm.draft.music_seed ^ self.dice_rolls.wrapping_mul(0x9e37_79b9_7f4a_7c15)
    }

    /// A stage nobody has seen, not the one `d` is on.
    fn rolled_stage(&mut self, d: &DiveDraft) -> StageChoice {
        let last = d.map().ok();
        let map = surprise(self.next_roll(), last.as_ref());
        StageChoice::Own(OwnStage {
            name: SURPRISE_NAME.to_string(),
            rows: map.rows().to_vec(),
        })
    }

    /// A new Stage Dive begins with the match `d`: with "Surprise me for every new fight" on, it gets a rolled stage.
    pub(super) fn new_stage(&mut self, d: &mut DiveDraft) {
        if self.vm.stages.surprise {
            d.stage = self.rolled_stage(d);
            let roll = self.next_roll();
            d.settle(roll);
        }
    }

    /// The stage menu's page, when it shows.
    fn menu(&mut self) -> Option<&mut StageMenu> {
        match &mut self.vm.desk.sheet.as_mut()?.page {
            SheetPage::Stages(menu) => Some(menu),
            _ => None,
        }
    }

    /// The page of the open sheet that shows from now on, with the picker closed.
    fn show_page(&mut self, page: SheetPage) {
        if let Some(sheet) = self.vm.desk.sheet.as_mut() {
            sheet.page = page;
            sheet.picking = None;
        }
    }

    fn stage_action(&mut self, action: StageAction, fx: &mut Vec<Effect>) {
        match action {
            StageAction::Menu => self.show_page(SheetPage::Stages(StageMenu::default())),
            StageAction::Use(stage) => {
                self.use_stage(stage);
                self.show_page(SheetPage::Fight);
            }
            StageAction::Surprise => {
                let d = self.vm.draft.dive.clone();
                let stage = self.rolled_stage(&d);
                self.use_stage(stage);
                self.show_page(SheetPage::Fight);
            }
            StageAction::SurpriseEvery(on) => {
                if self.vm.stages.surprise != on {
                    self.vm.stages.surprise = on;
                    self.save_stages(fx);
                }
            }
            StageAction::Rename(names) => {
                if let Some(menu) = self.menu() {
                    menu.renaming = names;
                    menu.deleting = None;
                }
            }
            StageAction::TakeName => {
                let Some((name, new)) = self.menu().and_then(|menu| menu.renaming.clone()) else {
                    return;
                };
                let rows = self.vm.stages.get(&name).map(|s| s.rows.clone());
                if let Some(rows) = rows.filter(|_| self.vm.stages.refused(&new, Some(&name)).is_none()) {
                    self.keep_stage(&new, rows, Some(&name), fx);
                    if let Some(menu) = self.menu() {
                        menu.renaming = None;
                    }
                }
            }
            StageAction::AskDelete(name) => {
                if let Some(menu) = self.menu() {
                    menu.deleting = name;
                    menu.renaming = None;
                }
            }
            StageAction::Delete(name) => {
                if self.vm.stages.get(&name).is_some() {
                    self.vm.stages.delete(&name);
                    self.save_stages(fx);
                }
                if let Some(menu) = self.menu() {
                    menu.deleting = None;
                }
            }
            StageAction::New => {
                let builder = Builder::new(self.vm.stages.free_name());
                self.show_page(SheetPage::Builder(Box::new(builder)));
            }
            StageAction::Edit(name) => {
                let builder = match name {
                    Some(name) => {
                        (self.vm.stages.get(&name)).and_then(|own| Some(Builder::of(&own.name, &own.map().ok()?)))
                    }
                    None => self.vm.draft.dive.map().ok().map(|map| self.builder_of_fight(&map)),
                };
                if let Some(builder) = builder {
                    self.show_page(SheetPage::Builder(Box::new(builder)));
                }
            }
        }
    }

    /// The builder with the stage the fight is on, `map`: one of the user's to change, any other as a new one.
    fn builder_of_fight(&self, map: &bf_dive::stage::StageMap) -> Builder {
        let own = match &self.vm.draft.dive.stage {
            StageChoice::Own(own) => self.vm.stages.get(&own.name),
            _ => None,
        };
        match own {
            Some(own) => Builder::of(&own.name, map),
            None => {
                let mut new = Builder::of(&self.vm.stages.free_name(), map);
                new.was = None;
                new
            }
        }
    }

    fn build_action(&mut self, action: BuildAction, fx: &mut Vec<Effect>) {
        let roll = self.next_roll();
        let Some(SheetPage::Builder(b)) = self.vm.desk.sheet.as_mut().map(|sheet| &mut sheet.page) else {
            return;
        };
        match action {
            BuildAction::Paint(at) => b.paint(at),
            BuildAction::Lift => b.lift(),
            BuildAction::Brush(brush) => b.brush = brush,
            BuildAction::Mirror(mirror) => b.mirror_by(mirror),
            BuildAction::Step { dial, more } => b.step(dial, more),
            BuildAction::Lie(deep) => b.lie(deep),
            BuildAction::Roll => b.surprise(roll),
            BuildAction::LinkUp => b.link_up(),
            BuildAction::Undo => b.undo(),
            BuildAction::Name(name) => b.name = name,
            BuildAction::Save => {
                b.lift();
                let (name, was, rows) = (b.name.trim().to_string(), b.was.clone(), b.map().rows().to_vec());
                // (the page's Save is greyed out with the same words)
                if b.problem(LEAST).is_some() || self.vm.stages.refused(&name, was.as_deref()).is_some() {
                    return;
                }
                self.keep_stage(&name, rows.clone(), was.as_deref(), fx);
                self.use_stage(StageChoice::Own(OwnStage { name, rows }));
                self.show_page(SheetPage::Fight);
            }
        }
    }

    /// Keeps `rows` as the user's stage `name`, in place of the one called `was`; the draft goes along when it is on
    /// that one as it was.
    fn keep_stage(&mut self, name: &str, rows: Vec<String>, was: Option<&str>, fx: &mut Vec<Effect>) {
        let old = was.and_then(|was| self.vm.stages.get(was)).cloned();
        self.vm.stages.keep(name, rows, was);
        self.save_stages(fx);
        if let (Some(old), Some(new)) = (old, self.vm.stages.get(name).cloned())
            && self.vm.draft.dive.stage == StageChoice::Own(old)
        {
            self.use_stage(StageChoice::Own(new));
        }
    }

    fn save_stages(&self, fx: &mut Vec<Effect>) {
        fx.push(Effect::SaveStages(self.vm.stages.clone()));
    }

    /// The user's own stages and the menu's switch, as an earlier start saved them (`store::stages`).
    pub fn set_stages(&mut self, book: crate::model::stages::StageBook) {
        self.vm.stages = book;
    }
}

/// Why a fighter can't go on a spot.
pub const BOTH_ONE: &str = "Both teams would be the same instrument.";
/// The fewest fighters a stage must have room for to be kept.
pub const LEAST: usize = 2;
