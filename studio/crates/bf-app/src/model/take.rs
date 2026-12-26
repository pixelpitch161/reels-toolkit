use std::collections::BTreeMap;
use std::sync::Arc;

use super::{Gen, TakeId};

/// One picture of the video, `w` x `h` pixels of RGB: 360 x 640 unless said.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub w: u32,
    pub h: u32,
    pub rgb: Arc<[u8]>,
}

impl Frame {
    /// The frame scaled to `w` x `h`: each pixel the mean of the pixels it covers, rounded to the nearest (360 x 640
    /// to 120 x 214 takes blocks of 3 x 3 or 3 x 2). A frame whose bytes do not match its size gives a black frame.
    pub fn shrink(&self, w: u32, h: u32) -> Frame {
        let (sw, sh, tw, th) = (self.w as usize, self.h as usize, w as usize, h as usize);
        let mut rgb = vec![0u8; tw * th * 3];
        if sw > 0 && sh > 0 && self.rgb.len() == sw * sh * 3 {
            let span = |i: usize, to: usize, from: usize| {
                let a = i * from / to;
                (a, ((i + 1) * from / to).clamp(a + 1, from))
            };
            for y in 0..th {
                let (y0, y1) = span(y, th, sh);
                for x in 0..tw {
                    let (x0, x1) = span(x, tw, sw);
                    let mut sum = [0u32; 3];
                    for row in y0..y1 {
                        for px in self.rgb[(row * sw + x0) * 3..(row * sw + x1) * 3].as_chunks::<3>().0 {
                            for (total, &v) in sum.iter_mut().zip(px) {
                                *total += u32::from(v);
                            }
                        }
                    }
                    let n = ((y1 - y0) * (x1 - x0)) as u32;
                    for (out, total) in rgb[(y * tw + x) * 3..][..3].iter_mut().zip(sum) {
                        *out = ((total + n / 2) / n) as u8;
                    }
                }
            }
        }
        Frame { w, h, rgb: rgb.into() }
    }
}

/// A fight card's three frames (UM4), as far as they have come.
#[derive(Clone, Debug, PartialEq)]
pub enum CardPics {
    Asked,
    Ready(Vec<Frame>),
    /// No K.O., or the fight broke off: the card shows its words alone.
    Failed,
}

/// The fight cards' frames, the arena previews (US15) and a Bar Fight's page (design 8.2) drawn for the fight on
/// screen. `gen` is the pictures' own generation: a new fight, arena or mood starts a new one, and an answer for an
/// older one is late, except a page, which shows until a newer one comes (`state/pictures.rs`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PictureCache {
    pub r#gen: Gen,
    pub cards: BTreeMap<u64, CardPics>,
    /// Each arena's preview by (arena, the Main Event's mood).
    pub arenas: BTreeMap<(String, Option<String>), Frame>,
    /// The Page row's preview: the fight's page, or an earlier fight's of the pair while the fight's own is drawn.
    pub page: Option<PagePic>,
}

impl PictureCache {
    /// Whether the page shown is the one wanted: drawn for the fight on screen (the pictures' generation), and of the
    /// seed `chosen` when a seed is chosen. Until it is, the Page row asks for it (`Action::PageWanted`).
    pub fn page_is_current(&self, chosen: Option<u64>) -> bool {
        (self.page.as_ref()).is_some_and(|page| page.r#gen == self.r#gen && chosen.is_none_or(|seed| seed == page.seed))
    }
}

/// The Page row's preview: a Bar Fight's page before its first turn (`Command::PagePreview`).
#[derive(Clone, Debug, PartialEq)]
pub struct PagePic {
    /// The pictures' generation it was drawn for.
    pub r#gen: Gen,
    /// The seed whose page it is.
    pub seed: u64,
    pub frame: Frame,
}

/// Draws the frames of one take on demand, on whichever thread asks (the preview draws ahead on several).
pub trait FrameSource: Send + Sync {
    /// How many frames the take has.
    fn frames(&self) -> u32;
    /// Draws frame `f` (0-based).
    fn draw(&self, f: u32) -> Frame;
}

impl std::fmt::Debug for dyn FrameSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrameSource")
            .field("frames", &self.frames())
            .finish_non_exhaustive()
    }
}

/// A take's soundtrack: 48 kHz stereo, `NA` samples long.
#[derive(Clone, PartialEq)]
pub struct AudioTake {
    pub samples: Arc<[[f32; 2]]>,
    /// Each music lane's own sound, keyed by the lane's name as the timeline shows it, for hearing a lane alone.
    /// Kept for the newest take only: a kept older take has none.
    pub stems: Vec<(String, Arc<[[f32; 2]]>)>,
}

impl AudioTake {
    /// A soundtrack with no stems.
    pub fn mix(samples: Arc<[[f32; 2]]>) -> AudioTake {
        AudioTake {
            samples,
            stems: Vec::new(),
        }
    }

    /// The sound of the lane `name` alone, when the take has its stem.
    pub fn stem(&self, name: &str) -> Option<&Arc<[[f32; 2]]>> {
        self.stems.iter().find(|(lane, _)| lane == name).map(|(_, s)| s)
    }
}

impl std::fmt::Debug for AudioTake {
    /// The length only: a soundtrack has almost three million samples.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AudioTake")
            .field("samples", &self.samples.len())
            .field("stems", &self.stems.iter().map(|(name, _)| name).collect::<Vec<_>>())
            .finish()
    }
}

/// One of the take's checks (such as "Loudness"), with what it found.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckLine {
    pub title: String,
    pub pass: bool,
    pub note: String,
}

/// Which group of the Music screen's lanes a lane is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LaneGroup {
    Fighters,
    Band,
}

/// One part of the soundtrack and where it sounds.
#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub group: LaneGroup,
    pub name: String,
    /// A fighter's colour; band lanes have none.
    pub color: Option<[u8; 3]>,
    /// (start, end) in seconds.
    pub clips: Vec<(f32, f32)>,
}

/// What the Music screen shows about a take's soundtrack.
#[derive(Clone, Debug, PartialEq)]
pub struct MusicView {
    pub checks: Vec<CheckLine>,
    pub lanes: Vec<Lane>,
    /// (seconds, label) of the fight's moments.
    pub markers: Vec<(f32, String)>,
}

/// What the owner does with the transport.
#[derive(Clone, Debug, PartialEq)]
pub enum TransportAction {
    PlayPause,
    /// Frames forward (or back, when negative).
    Step(i32),
    /// Seconds into the video.
    ScrubTo(f32),
    ScrubEnd,
    SetLoop(bool),
    SetSafeZone(bool),
    /// Highlights (UM5): `Some` plays only these moments (seconds from, to), in order, from the first, starting over
    /// after the last while on; `None` plays the whole video on from the playhead.
    Highlights(Option<Vec<(f32, f32)>>),
    /// A music lane heard alone (`Some(lane name)`), or the mix again (`None`): the sound switches at the playhead.
    /// A new take ends it.
    Solo(Option<String>),
}

/// Whether the preview can be heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundState {
    None,
    Building,
    Ready,
    NoDevice,
}

/// What the transport shows, copied from the player.
#[derive(Clone, Debug, PartialEq)]
pub struct TransportView {
    pub enabled: bool,
    pub frame: u32,
    pub playing: bool,
    pub looping: bool,
    pub safe_zone: bool,
    pub sound: SoundState,
    /// Only the highlight moments play (UM5).
    pub highlights: bool,
    /// The music lane heard alone, by its name; `None` plays the mix.
    pub solo: Option<String>,
}

/// What the interface tells the preview player.
#[derive(Clone, Debug)]
pub enum PlayerCmd {
    /// Show nothing.
    Clear,
    /// Show one picture and stop (such as the title card).
    Still(Frame),
    /// Play a take's frames from `start`.
    Load {
        take: TakeId,
        frames: Arc<dyn FrameSource>,
        start: u32,
        autoplay: bool,
    },
    /// The take's sound, when it is built; ignored for any other take.
    Sound {
        take: TakeId,
        audio: AudioTake,
    },
    Transport(TransportAction),
    /// The sound off (true) or back on at the playhead (false), the picture going on either way: the review wall's
    /// players that are not heard (Task 7; ignored until then).
    Mute(bool),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(w: u32, h: u32, rgb: &[u8]) -> Frame {
        Frame {
            w,
            h,
            rgb: rgb.to_vec().into(),
        }
    }

    #[test]
    fn shrinking_takes_the_mean_of_each_block() {
        // 4 x 2 to 2 x 1: each pixel the rounded mean of a 2 x 2 block.
        let f = frame(
            4,
            2,
            &[
                0, 0, 0, 10, 10, 10, 100, 0, 0, 200, 0, 0, 1, 1, 1, 2, 2, 2, 0, 50, 0, 0, 51, 0,
            ],
        );
        let s = f.shrink(2, 1);
        assert_eq!((s.w, s.h), (2, 1));
        assert_eq!(&s.rgb[..], &[3, 3, 3, 75, 25, 0]);
        // 360 x 640 to 120 x 214: blocks of 3 x 3 or 3 x 2 pixels, every pixel covered.
        let big = frame(360, 640, &vec![200; 360 * 640 * 3]);
        let card = big.shrink(120, 214);
        assert_eq!((card.w, card.h, card.rgb.len()), (120, 214, 120 * 214 * 3));
        assert!(card.rgb.iter().all(|&v| v == 200));
        // A frame whose bytes do not match its size gives a black one, never a panic.
        let odd = frame(4, 4, &[1, 2, 3]).shrink(2, 2);
        assert_eq!(&odd.rgb[..], &[0; 12]);
    }
}
