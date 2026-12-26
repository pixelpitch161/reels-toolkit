//! Composer 2, stage 2 (the winds): the rest of the brass, the flutes and the reeds are written by the new composer
//! under the Composed arrangement. Each one's fight here is simulated, built whole and held to the rules of the
//! pilot (`written/mod.rs`).

mod written;

written::fights! {
    cornet: "CORNET" v "CLARINET",
    flugelhorn: "FLUGELHORN" v "CLARINET",
    horn: "HORN" v "CLARINET",
    mellophone: "MELLOPHONE" v "CLARINET",
    trombone: "TROMBONE" v "TRUMPET",
    baritone_horn: "BARITONE HORN" v "TRUMPET",
    bass_trumpet: "BASS TRUMPET" v "TRUMPET",
    cimbasso: "CIMBASSO" v "CLARINET",
    bass_trombone: "BASS TROMBONE" v "TRUMPET",
    euphonium: "EUPHONIUM" v "CLARINET",
    sousaphone: "SOUSAPHONE" v "TRUMPET",
    ophicleide: "OPHICLEIDE" v "CLARINET",
    flute: "FLUTE" v "TROMBONE",
    piccolo: "PICCOLO" v "TUBA",
    // (a fight of fifteen bars: its own tune is not in the written part, which only goes under it)
    bass_recorder: "BASS RECORDER" v "VIOLA",
    bass_flute: "BASS FLUTE" v "OBOE",
    soprano_sax: "SOPRANO SAX" v "TROMBONE",
    alto_sax: "ALTO SAX" v "TRUMPET",
    tenor_sax: "TENOR SAX" v "TRUMPET",
    bari_sax: "BARI SAX" v "CLARINET",
    bass_sax: "BASS SAX" v "CLARINET",
    sub_contrabass_sax: "SUB-CONTRABASS SAX" v "CLARINET",
    soprillo_sax: "SOPRILLO SAX" v "TROMBONE",
    oboe: "OBOE" v "TROMBONE",
    english_horn: "ENGLISH HORN" v "TRUMPET",
    // (its backing is long held notes, so a fight of ten bars, as the one with the trumpet, is too short to count them)
    bass_oboe: "BASS OBOE" v "CLARINET",
    bassoon: "BASSOON" v "TRUMPET",
    contrabassoon: "CONTRABASSOON" v "CLARINET",
    alto_clarinet: "ALTO CLARINET" v "FLUTE",
    sarrusophone: "SARRUSOPHONE" v "CLARINET",
    bass_clarinet: "BASS CLARINET" v "TRUMPET",
    contra_alto_clarinet: "CONTRA-ALTO CLARINET" v "TRUMPET",
    contrabass_clarinet: "CONTRABASS CLARINET" v "FLUTE",
    bagpipes: "BAGPIPES" v "TROMBONE",
}
