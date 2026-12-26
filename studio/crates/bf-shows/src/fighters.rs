//! The table of the shows: a file for each fighter with Bar Fight moves, and which one is whose. It is complete: whoever
//! writes a show changes that fighter's file and no other.

use bf_picture::page::strike::Show;

mod accordion;
mod acoustic;
mod alto_clarinet;
mod alto_sax;
mod bagpipes;
mod bari_sax;
mod baritone_horn;
mod bass_clarinet;
mod bass_drum;
mod bass_flute;
mod bass_guitar;
mod bass_oboe;
mod bass_recorder;
mod bass_sax;
mod bass_trombone;
mod bass_trumpet;
mod bassoon;
mod cello;
mod cimbasso;
mod clarinet;
mod contra_alto_clarinet;
mod contrabass;
mod contrabass_clarinet;
mod contrabassoon;
mod cornet;
mod drums;
mod electric;
mod english_horn;
mod euphonium;
mod flugelhorn;
mod flute;
mod glockenspiel;
mod harp;
mod horn;
mod marimba;
mod mellophone;
mod oboe;
mod octobass;
mod ophicleide;
mod organ;
mod parts;
mod piano;
mod piccolo;
mod sarrusophone;
mod snare_drum;
mod soprano_sax;
mod soprillo_sax;
mod sousaphone;
mod sub_contrabass_sax;
mod synth;
mod tenor_sax;
mod timpani;
mod trombone;
mod trumpet;
mod tuba;
mod turntables;
mod ukulele;
mod vibraphone;
mod viola;
mod violin;
mod voice;

/// Each fighter's show by its roster key, in the kits' order.
pub static SHOWS: [(&str, &Show); 60] = [
    ("TRUMPET", &trumpet::SHOW),
    ("CORNET", &cornet::SHOW),
    ("FLUGELHORN", &flugelhorn::SHOW),
    ("BASS TRUMPET", &bass_trumpet::SHOW),
    ("MELLOPHONE", &mellophone::SHOW),
    ("HORN", &horn::SHOW),
    ("TROMBONE", &trombone::SHOW),
    ("TUBA", &tuba::SHOW),
    ("EUPHONIUM", &euphonium::SHOW),
    ("BARITONE HORN", &baritone_horn::SHOW),
    ("SOUSAPHONE", &sousaphone::SHOW),
    ("OPHICLEIDE", &ophicleide::SHOW),
    ("FLUTE", &flute::SHOW),
    ("PICCOLO", &piccolo::SHOW),
    ("CLARINET", &clarinet::SHOW),
    ("BASS CLARINET", &bass_clarinet::SHOW),
    ("CONTRABASS CLARINET", &contrabass_clarinet::SHOW),
    ("OBOE", &oboe::SHOW),
    ("ENGLISH HORN", &english_horn::SHOW),
    ("BASSOON", &bassoon::SHOW),
    ("CONTRABASSOON", &contrabassoon::SHOW),
    ("BAGPIPES", &bagpipes::SHOW),
    ("SOPRANO SAX", &soprano_sax::SHOW),
    ("ALTO SAX", &alto_sax::SHOW),
    ("TENOR SAX", &tenor_sax::SHOW),
    ("BARI SAX", &bari_sax::SHOW),
    ("BASS SAX", &bass_sax::SHOW),
    ("SOPRILLO SAX", &soprillo_sax::SHOW),
    ("SUB-CONTRABASS SAX", &sub_contrabass_sax::SHOW),
    ("VIOLIN", &violin::SHOW),
    ("VIOLA", &viola::SHOW),
    ("CELLO", &cello::SHOW),
    ("CONTRABASS", &contrabass::SHOW),
    ("OCTOBASS", &octobass::SHOW),
    ("HARP", &harp::SHOW),
    ("UKULELE", &ukulele::SHOW),
    ("ACOUSTIC", &acoustic::SHOW),
    ("ELECTRIC", &electric::SHOW),
    ("BASS GUITAR", &bass_guitar::SHOW),
    ("DRUMS", &drums::SHOW),
    ("SNARE DRUM", &snare_drum::SHOW),
    ("BASS DRUM", &bass_drum::SHOW),
    ("TIMPANI", &timpani::SHOW),
    ("MARIMBA", &marimba::SHOW),
    ("PIANO", &piano::SHOW),
    ("ORGAN", &organ::SHOW),
    ("ACCORDION", &accordion::SHOW),
    ("SYNTH", &synth::SHOW),
    ("TURNTABLES", &turntables::SHOW),
    ("VOICE", &voice::SHOW),
    ("BASS RECORDER", &bass_recorder::SHOW),
    ("CONTRA-ALTO CLARINET", &contra_alto_clarinet::SHOW),
    ("CIMBASSO", &cimbasso::SHOW),
    ("BASS FLUTE", &bass_flute::SHOW),
    ("BASS TROMBONE", &bass_trombone::SHOW),
    ("ALTO CLARINET", &alto_clarinet::SHOW),
    ("SARRUSOPHONE", &sarrusophone::SHOW),
    ("GLOCKENSPIEL", &glockenspiel::SHOW),
    ("BASS OBOE", &bass_oboe::SHOW),
    ("VIBRAPHONE", &vibraphone::SHOW),
];

/// The show of the fighter with the roster key `name`; a fighter without Bar Fight moves draws nothing of its own.
pub fn show_of(name: &str) -> &'static Show {
    (SHOWS.iter().find(|(key, _)| *key == name)).map_or(&Show::STUB, |(_, show)| *show)
}

#[cfg(test)]
mod tests {
    use bf_barfight::kit::KITS;

    use super::*;

    /// Every kit has its show, in the kits' order.
    #[test]
    fn every_kit_has_a_show() {
        let keys: Vec<&str> = SHOWS.iter().map(|(key, _)| *key).collect();
        let kits: Vec<&str> = KITS.iter().map(|k| k.fighter).collect();
        assert_eq!(keys, kits);
    }
}
