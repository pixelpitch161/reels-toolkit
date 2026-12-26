//! Composer 2, stage 3 (the bowed strings): VIOLIN, VIOLA, CELLO, CONTRABASS and OCTOBASS are written by the new
//! composer under the Composed arrangement. Each one's fight here is simulated, built whole and held to the rules
//! of the pilot (`written/mod.rs`).

mod written;

written::fights! {
    violin: "VIOLIN" v "CELLO",
    viola: "VIOLA" v "CLARINET",
    cello: "CELLO" v "VIOLA",
    contrabass: "CONTRABASS" v "VIOLIN",
    octobass: "OCTOBASS" v "CLARINET",
}
