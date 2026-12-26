//! The fighters' effects on an arena's floor (2026-12-10, the every-arena check): the effects were made on the
//! original arena's violet canvas, a floor of middling brightness. On a dark floor (the Neon Grid's) their light is
//! reflected as the original canvas reflected it (`canvas`, `venue_fx`); on a bright one (the Ice Rink's, the
//! Colosseum's sand) light has no room left to show, so the floor round what the effects light up is dimmed a
//! little, the way a glow reads on a white wall only with a shadow round it ([`FloorFx::backing`]).
//!
//! Only an arena does any of this: the original arena's frames are the ones they always were.

use crate::config::{H, W};
use crate::img::Img;
use crate::lighting::Lights;

/// How far the dimming reaches round what the effects light, in pixels (two box blurs of this radius).
const REACH: usize = 4;
/// The floor's own brightness (luma) where the dimming starts, and where it is full.
const BRIGHT0: f32 = 105.0;
const BRIGHT1: f32 = 210.0;
/// How much the floor beside a lit effect is dimmed at most.
const DIM: f32 = 0.5;
/// The effects' light (luma, blurred) that dims the floor fully round it.
const AROUND: f32 = 26.0;
/// The effects' own light from which a pixel is the effect itself, not the floor round it, and is not dimmed.
const OWN: f32 = 36.0;

/// What the effects do to the floor of one frame of an arena.
pub struct FloorFx<'a> {
    /// The lights without the fighters' effects.
    pub base: &'a Lights,
    /// The effects' light at each pixel (luma added), canvas marks and effects over the ring together.
    pub light: Vec<f32>,
    /// The canvas's pixels.
    pub floor: Vec<bool>,
}

fn luma(p: &[f32]) -> f32 {
    0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]
}

/// A box blur of radius `r` along rows, then columns.
fn box_blur(v: &[f32], r: usize) -> Vec<f32> {
    let mut tmp = vec![0.0f32; W * H];
    let n = (2 * r + 1) as f32;
    for y in 0..H {
        let row = &v[y * W..(y + 1) * W];
        let mut acc: f32 = row[..=r.min(W - 1)].iter().sum();
        for x in 0..W {
            tmp[y * W + x] = acc / n;
            if x + r + 1 < W {
                acc += row[x + r + 1];
            }
            if x >= r {
                acc -= row[x - r];
            }
        }
    }
    let mut out = vec![0.0f32; W * H];
    for x in 0..W {
        let mut acc: f32 = (0..=r.min(H - 1)).map(|y| tmp[y * W + x]).sum();
        for y in 0..H {
            out[y * W + x] = acc / n;
            if y + r + 1 < H {
                acc += tmp[(y + r + 1) * W + x];
            }
            if y >= r {
                acc -= tmp[(y - r) * W + x];
            }
        }
    }
    out
}

/// Adds to `light` how much brighter (luma) each pixel of `after` is than of `before`.
pub fn add_brighter(light: &mut [f32], before: &Img<f32>, after: &Img<f32>) {
    for ((l, a), b) in light
        .iter_mut()
        .zip(after.data.as_chunks::<3>().0)
        .zip(before.data.as_chunks::<3>().0)
    {
        *l += (luma(a) - luma(b)).max(0.0);
    }
}

impl<'a> FloorFx<'a> {
    pub fn new(base: &'a Lights) -> FloorFx<'a> {
        FloorFx {
            base,
            light: vec![0.0; W * H],
            floor: vec![false; W * H],
        }
    }

    /// Adds what was drawn between `before` and `after` that made pixels brighter to the effects' light.
    pub fn add_drawn(&mut self, before: &Img<f32>, after: &Img<f32>) {
        add_brighter(&mut self.light, before, after);
    }

    /// Dims the bright floor round what the effects light up: on the canvas's pixels that nothing stands on
    /// (`canvas` is the picture as the canvas pass left it, `arr` the picture now).
    pub fn backing(&self, arr: &mut Img<f32>, canvas: &Img<f32>, painted: &Img<f32>) {
        if self.light.iter().all(|&l| l < 1.0) {
            return;
        }
        let around = box_blur(&box_blur(&self.light, REACH), REACH);
        for (i, (&near, &own)) in around.iter().zip(&self.light).enumerate() {
            if !self.floor[i] || near < 0.5 {
                continue;
            }
            // something stands here (a ball, a post, a rope): not the floor
            if painted.data[i * 3..i * 3 + 3] != canvas.data[i * 3..i * 3 + 3] {
                continue;
            }
            let px = &mut arr.data[i * 3..i * 3 + 3];
            let floor = (luma(px) - own).max(0.0);
            let u = ((floor - BRIGHT0) / (BRIGHT1 - BRIGHT0)).clamp(0.0, 1.0);
            let bright = u * u * (3.0 - 2.0 * u);
            let dim = DIM * bright * (near / AROUND).min(1.0) * (1.0 - (own / OWN).min(1.0));
            if dim > 0.0 {
                // the floor's share of the pixel is dimmed, the effect's own light on it kept
                let keep = 1.0 - dim * floor / luma(px).max(1.0);
                for v in px.iter_mut() {
                    *v *= keep;
                }
            }
        }
    }
}
