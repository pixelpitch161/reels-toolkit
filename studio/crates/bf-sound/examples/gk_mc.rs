// Scratch (not committed): MC's samples as one hash a case, to prove the marimba stays bit-identical.
use bf_sound::voice::engine2::play::{Mallet, Mute, Play, Technique};
use bf_sound::voice::engine2::struck::{StruckParts, note, rings_for};
fn main() {
    let techs = [
        Technique::Normal,
        Technique::Roll,
        Technique::DeadStroke,
        Technique::Shaft,
        Technique::Bowed,
    ];
    let mutes = [Mute::Open, Mute::Muted, Mute::Choked, Mute::Clipped];
    let mallets = [
        None,
        Some(Mallet::SoftYarn),
        Some(Mallet::HardYarn),
        Some(Mallet::Rubber),
        Some(Mallet::Hand),
    ];
    let mut n = 0;
    for m in [36.0, 45.0, 60.0, 72.0, 84.0, 96.0] {
        for t in techs {
            for mu in mutes {
                for (k, ma) in mallets.iter().enumerate() {
                    if k > 0 && (t != Technique::Normal || mu != Mute::Open) {
                        continue;
                    }
                    let p = Play {
                        technique: t,
                        mute: mu,
                        mallet: *ma,
                        ..Play::plain(m, 0.6, 0.7)
                    };
                    let len = (rings_for(&StruckParts::MC, &p, 3.0) * 48000.0) as usize;
                    let x = note(&StruckParts::MC, &p, len, k as u64 + 1, 48000.0);
                    let mut h = 0xcbf2_9ce4_8422_2325u64;
                    for v in &x {
                        for b in v.to_bits().to_le_bytes() {
                            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
                        }
                    }
                    println!("{m} {t:?} {mu:?} {ma:?} {h:016x}");
                    n += 1;
                }
            }
        }
    }
    eprintln!("{n} cases");
}
