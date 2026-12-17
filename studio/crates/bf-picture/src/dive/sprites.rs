//! What Stage Dive draws a fighter and the request with, made outside the picture: each fighter's ball pictures and
//! the request sign's texts. Small and self-contained, so they can join Bar Fight's own once it has them.

use crate::img::Img;

/// One fighter's ball, drawn ahead of time: an RGBA picture for every whole radius from [`BallSprites::MIN_R`] to
/// [`BallSprites::MAX_R`], the ball centred in each (bf-content makes them from the fighter's look).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BallSprites {
    /// The pictures, radius [`BallSprites::MIN_R`] first; each is RGBA (`c == 4`).
    pub by_radius: Vec<Img<u8>>,
}

impl BallSprites {
    /// The smallest radius drawn.
    pub const MIN_R: u32 = 8;
    /// The largest radius drawn.
    pub const MAX_R: u32 = 48;

    /// The picture nearest radius `r`, kept to the radii there are; `None` when there are none.
    pub fn nearest(&self, r: f64) -> Option<&Img<u8>> {
        let last = self.by_radius.len().checked_sub(1)?;
        let i = (r.round() - f64::from(Self::MIN_R)).clamp(0.0, last as f64) as usize;
        self.by_radius.get(i)
    }
}

/// The request's texts as the video shows them: who asked (on the sign held up in the crowd), the pinned comment,
/// and the fighter the first requester backs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestArt {
    /// The requesters' handles, the first one first.
    pub handles: Vec<String>,
    /// The first requester's comment, one line; empty for none.
    pub comment: String,
    /// The fighter (by index) the first requester backs.
    pub pick: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_keeps_to_the_radii_there_are() {
        let none = BallSprites::default();
        assert!(none.nearest(20.0).is_none());
        let sprites = BallSprites {
            by_radius: (BallSprites::MIN_R..=BallSprites::MAX_R)
                .map(|r| Img::new(2 * r as usize, 2 * r as usize, 4))
                .collect(),
        };
        assert_eq!(sprites.nearest(18.4).unwrap().w, 36);
        assert_eq!(sprites.nearest(2.0).unwrap().w, 16);
        assert_eq!(sprites.nearest(90.0).unwrap().w, 96);
    }
}
