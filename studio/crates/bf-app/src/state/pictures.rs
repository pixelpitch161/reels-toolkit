//! The fight cards' frames, the arena previews and a Bar Fight's page (UM4, US15, design 8.2): which to ask the engine
//! for, and what came back.
//!
//! The pictures have a generation of their own (`PictureCache::gen`): a new fight (a new generation of the fight)
//! or a new arena or mood starts a new one, so nothing drawn for the old fight or the old arena is shown. A new
//! fight forgets the card frames and the previews; a new arena or mood forgets the card frames and keeps the
//! previews, which show every arena anyway, and the page, which no arena changes. Either way the engine stops
//! drawing what it was asked for before.
//!
//! The page stays on screen until a newer one comes (design 8.2: it changes as a Cover or Mix slider is dragged, and
//! each step of a drag is a new fight). A new fight of the same match-up keeps it and asks for its own; a page drawn
//! for an earlier fight of the match-up that comes meanwhile (the engine sends a page it finished after a newer one
//! was asked) shows when it is newer than the one shown, so a drag shows a page as often as the engine draws one.
//! Other fighters, another order or another game have another page: the page goes, and a late one of theirs never
//! shows.

use bf_core::fightfile::Game;

use super::{AppState, Effect};
use crate::engine::frames::PREVIEWS;
use crate::model::story;
use crate::model::take::{CardPics, PagePic, PictureCache};
use crate::seam::{Command, Event};

impl AppState {
    /// The cards on screen: asks for the frames of each seed in the list not asked for yet in the pictures'
    /// generation. A seed with no K.O. has none: its card is marked failed at once.
    pub(crate) fn cards_shown(&mut self, seeds: &[u64], fx: &mut Vec<Effect>) {
        for &seed in seeds {
            if self.vm.pictures.cards.contains_key(&seed) {
                continue;
            }
            let Some(row) = self.vm.shortlist.rows.iter().find(|r| r.seed == seed) else {
                continue;
            };
            let pics = match story::card_times(row) {
                Some(times) => {
                    fx.push(Effect::Send(Command::CardFrames {
                        r#gen: self.vm.pictures.r#gen,
                        draft: self.vm.draft.clone(),
                        seed,
                        times,
                    }));
                    CardPics::Asked
                }
                None => CardPics::Failed,
            };
            self.vm.pictures.cards.insert(seed, pics);
        }
    }

    /// The Show section is open: once per pictures' generation, once the fighters are described with no problem,
    /// asks for every arena's preview of the selected seed, else the first fit, else seed 1 (the engine takes the
    /// first of seeds 1 to 20 with a K.O. when that one has none).
    pub(crate) fn previews_wanted(&mut self, fx: &mut Vec<Effect>) {
        if self.previews_asked || !self.fighters_known || self.vm.fight_problem.is_some() {
            return;
        }
        let fit = || self.vm.shortlist.rows.iter().find(|r| r.fits).map(|r| r.seed);
        let seed = self.vm.draft.seed.or_else(fit).unwrap_or(1);
        fx.push(Effect::Send(Command::ArenaPreviews {
            r#gen: self.vm.pictures.r#gen,
            draft: self.vm.draft.clone(),
            seed,
        }));
        self.previews_asked = true;
    }

    /// The Page row is open: once the fighters are described with no problem, asks for the page a Bar Fight of the
    /// draft is fought on (`Command::PagePreview`), of the selected seed, else the first fit, else seed 1: once per
    /// pictures' generation, and again when another seed is selected, so the preview is the chosen fight's page. A
    /// boxing fight and a Stage Dive have no page.
    pub(crate) fn page_wanted(&mut self, fx: &mut Vec<Effect>) {
        let has_page = match self.vm.draft.game {
            Game::Boxing | Game::StageDive => false,
            Game::BarFight => true,
        };
        if !has_page || !self.fighters_known || self.vm.fight_problem.is_some() {
            return;
        }
        let fit = || self.vm.shortlist.rows.iter().find(|r| r.fits).map(|r| r.seed);
        let seed = match (self.vm.draft.seed, self.page_asked) {
            (Some(seed), _) => seed,
            // the page shown stays while no seed is chosen
            (None, Some(asked)) => asked,
            (None, None) => fit().unwrap_or(1),
        };
        if self.page_asked == Some(seed) {
            return;
        }
        fx.push(Effect::Send(Command::PagePreview {
            r#gen: self.vm.pictures.r#gen,
            draft: self.vm.draft.clone(),
            seed,
        }));
        self.page_asked = Some(seed);
    }

    /// A new fight: the card frames and the previews are forgotten, and the engine stops drawing any picture it was
    /// asked for. The page stays on screen until a newer one comes, unless the fight is a new match-up (other
    /// fighters, another order or another game), whose page is another.
    pub(crate) fn forget_pictures(&mut self, new_matchup: bool, fx: &mut Vec<Effect>) {
        let asked = self.pictures_asked();
        let page = self.vm.pictures.page.take().filter(|_| !new_matchup);
        self.vm.pictures = PictureCache {
            r#gen: self.vm.pictures.r#gen + 1,
            page,
            ..PictureCache::default()
        };
        if new_matchup {
            self.page_since = self.vm.pictures.r#gen;
        }
        self.previews_asked = false;
        self.page_asked = None;
        if asked {
            fx.push(Effect::Send(Command::StopPictures));
        }
    }

    /// Whether anything was asked for in the pictures' generation.
    fn pictures_asked(&self) -> bool {
        self.previews_asked
            || self.page_asked.is_some()
            || self.vm.pictures.cards.values().any(|c| *c == CardPics::Asked)
    }

    /// A new arena or mood: the card frames are drawn again in it; the previews and the page stay, and those still to
    /// come are asked for again.
    pub(crate) fn new_look(&mut self, fx: &mut Vec<Effect>) {
        if self.pictures_asked() {
            fx.push(Effect::Send(Command::StopPictures));
        }
        let pictures = &mut self.vm.pictures;
        pictures.r#gen += 1;
        pictures.cards.clear();
        if pictures.arenas.len() < PREVIEWS {
            self.previews_asked = false;
        }
        match &mut pictures.page {
            // the page asked for in the generation before, drawn: no arena changes it
            Some(page) if page.r#gen + 1 == pictures.r#gen && self.page_asked == Some(page.seed) => {
                page.r#gen = pictures.r#gen;
            }
            _ => self.page_asked = None,
        }
    }

    /// The engine's pictures: kept when they belong to the pictures' generation; a page also when it is of the
    /// match-up on screen and newer than the page shown.
    pub(crate) fn take_pictures(&mut self, event: Event) {
        let pictures = &mut self.vm.pictures;
        match event {
            Event::CardFrames { r#gen, seed, frames } if r#gen == pictures.r#gen => {
                let pics = if frames.is_empty() {
                    CardPics::Failed
                } else {
                    CardPics::Ready(frames)
                };
                pictures.cards.insert(seed, pics);
            }
            Event::CardFramesFailed { r#gen, seed } if r#gen == pictures.r#gen => {
                pictures.cards.insert(seed, CardPics::Failed);
            }
            Event::ArenaPreview {
                r#gen,
                venue,
                mood,
                frame,
            } if r#gen == pictures.r#gen => {
                pictures.arenas.insert((venue, mood), frame);
            }
            Event::PagePreview { r#gen, seed, frame } => {
                let asked = r#gen == pictures.r#gen && self.page_asked == Some(seed);
                let newer =
                    r#gen >= self.page_since && (pictures.page.as_ref()).is_none_or(|shown| shown.r#gen < r#gen);
                if asked || newer {
                    pictures.page = Some(PagePic { r#gen, seed, frame });
                }
            }
            _ => {}
        }
    }
}
