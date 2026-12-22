//! stub
use bf_sound::mix::Mix;
use bf_sound::music::MusicCtx;
use bf_sound::traits::{Bed, Played, Sound};
#[derive(Clone, Copy, Debug)]
pub struct CimbassoSound { k: usize }
impl CimbassoSound { pub fn new(k: usize) -> CimbassoSound { CimbassoSound { k } } }
impl Sound for CimbassoSound {
    fn k(&self) -> usize { self.k }
    fn play(&self, _: &MusicCtx, _: &dyn Bed, _: &mut Mix) -> Played { Ok(Default::default()) }
}
