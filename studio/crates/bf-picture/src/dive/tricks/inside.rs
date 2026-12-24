//! What is in a fighter's glass instead of its instrument ([`Fx::inside`]).

use super::super::air::{P3, Part, What};
use super::super::fx::{Fx, Tool};
use super::super::pen::mix;
use super::card::Card;
use crate::bold::px::Surface;
use crate::camera::V3;
use crate::img::Img;

/// What is put into a glass: a [`Tool`] or a [`Card`], made on the page [`Scene::inside`](super::super::moves::Scene::inside)
/// gives.
#[derive(Clone, Debug, PartialEq)]
pub enum Filling {
    Parts(P3, Vec<Part>),
    Card(Box<Card>),
}

impl From<Tool> for Filling {
    fn from(tool: Tool) -> Filling {
        let (at, parts) = tool.taken();
        Filling::Parts(at, parts)
    }
}

impl From<Card> for Filling {
    fn from(card: Card) -> Filling {
        Filling::Card(Box::new(card))
    }
}

impl Filling {
    /// Its middle.
    pub(in super::super) fn at(&self) -> P3 {
        match self {
            Filling::Parts(at, _) => *at,
            Filling::Card(card) => card.at(),
        }
    }

    /// The same moved by `by`.
    pub(in super::super) fn moved(&self, by: P3) -> Filling {
        match self {
            Filling::Parts(at, parts) => {
                let to = |p: P3| (p.0 + by.0, p.1 + by.1, p.2 + by.2);
                Filling::Parts(to(*at), parts.iter().map(|p| p.moved(by)).collect())
            }
            Filling::Card(card) => Filling::Card(Box::new(card.moved(by))),
        }
    }
}

impl Fx<'_> {
    /// Puts something in fighter `who`'s glass, behind its shine, and it goes along with the ball. Its instrument is taken
    /// out with [`Body::EMPTY`](super::super::moves::Body::EMPTY). `what` is a [`Tool`] or a [`Card`] on the page
    /// [`Scene::inside`](super::super::moves::Scene::inside).
    pub fn inside(&mut self, what: impl Into<Filling>) {
        let what = what.into();
        let (x, y, h) = what.at();
        // (right after the ball, which may sway a little)
        self.air((x, y + 9.0, h + 9.0), What::Inside(what));
    }
}

/// The picture of a ball that is already drawn, as something is put behind its glass: only on the ball's own pixels, which
/// are as deep as `z`, and its shine stays before it.
pub(in super::super) struct Glazed<'a> {
    pub pil: &'a mut Img<u8>,
    pub dep: &'a Img<f32>,
    pub z: f32,
}

impl Surface for Glazed<'_> {
    fn size(&self) -> (usize, usize) {
        (self.pil.w, self.pil.h)
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if x < 0 || y < 0 || x as usize >= self.pil.w || y as usize >= self.pil.h {
            return;
        }
        if self.dep.px(x as usize, y as usize)[0] != self.z {
            return;
        }
        let p = self.pil.px(x as usize, y as usize);
        let glass = [p[0], p[1], p[2]].map(f64::from);
        // (what is bright in the glass is its highlight)
        let shine = ((glass[0].min(glass[1]).min(glass[2]) - 150.0) / 60.0).clamp(0.0, 1.0);
        self.pil.mix(x, y, mix(mix(col, glass, 0.10), glass, 0.85 * shine), a);
    }
    fn add(&mut self, _: i32, _: i32, _: V3, _: f64) {}
    fn dim(&mut self, _: i32, _: i32, _: f64) {}
    fn grey(&mut self, _: i32, _: i32, _: f64) {}
}
