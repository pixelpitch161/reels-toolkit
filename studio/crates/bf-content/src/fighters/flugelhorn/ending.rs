//! When what happens at the end of a fight with the moth (its second form): the picture (`form2/finale.rs`) and the sound
//! (`sound_form2.rs`) read the same times.

/// One time it sees your light out there instead of its lamp.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Flight {
    /// Its lamp goes out.
    pub(crate) out: f64,
    /// There is a light: out there, where you are. It comes, and knocks at the inside of the screen, twice.
    pub(crate) sees: f64,
    pub(crate) flies: f64,
    pub(crate) tink: [f64; 2],
    /// CLICK: the lamp is on again, and then it has it.
    pub(crate) click: f64,
    pub(crate) hugs: f64,
}

/// If the moth won (seconds of the video).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Won {
    /// The lampshade falls on the floor; the light goes; it looks left and right.
    pub(crate) drops: f64,
    pub(crate) looks: f64,
    flights: [Flight; 3],
    n: usize,
    /// Everything is cleared away from here on.
    pub(crate) end: f64,
}

impl Flight {
    /// One more, from `out` on, `q` as slow as it could be.
    fn again(out: f64, q: f64) -> Self {
        let f = |x: f64| out + x * q;
        Self {
            out,
            sees: f(0.7),
            flies: f(1.2),
            tink: [f(1.9), f(2.6)],
            click: f(3.7),
            hugs: f(4.5),
        }
    }
}

impl Won {
    /// Each time its lamp goes out, in order: quicker every time.
    pub(crate) fn flights(&self) -> &[Flight] {
        &self.flights[..self.n]
    }

    /// The one that is on at `t` (the first before it), and its number.
    pub(crate) fn at(&self, t: f64) -> (usize, Flight) {
        let i = self.flights().iter().rposition(|f| t >= f.out).unwrap_or(0);
        (i, self.flights[i])
    }
}

/// If it lost.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Lost {
    /// It comes down like a leaf, and lies there.
    pub(crate) falls: f64,
    pub(crate) lies: f64,
    /// A glass over it; a postcard under it, with the moon on it; up and out.
    pub(crate) glass: f64,
    pub(crate) card: f64,
    pub(crate) lifts: f64,
    pub(crate) gone: f64,
    pub(crate) end: f64,
}

/// Its win: between the K.O.'s freeze, which ends at `hs`, and `end`, where the loser is put together again.
pub(crate) fn won(hs: f64, end: f64) -> Won {
    // (faster if there is not much time left)
    let k = ((end - hs - 0.4) / 7.4).clamp(0.3, 1.0);
    let at = |x: f64| hs + x * k;
    let mut w = Won {
        drops: at(0.75),
        looks: at(1.6),
        n: 1,
        end,
        ..Won::default()
    };
    w.flights[0] = Flight {
        out: at(1.3),
        sees: at(2.75),
        flies: at(3.25),
        tink: [at(3.95), at(4.6)],
        click: at(5.6),
        hugs: at(6.25),
    };
    // it goes out again, and again (sooner, if there is only just time for it)
    for (i, ways) in [[(2.3, 0.62), (1.2, 0.5)], [(1.5, 0.46), (1.1, 0.4)]]
        .into_iter()
        .enumerate()
    {
        let next = ways
            .into_iter()
            .map(|(rest, q)| Flight::again(w.flights[i].hugs + rest, q))
            .find(|f| f.hugs + 1.0 <= end);
        let Some(next) = next else { break };
        w.flights[i + 1] = next;
        w.n = i + 2;
    }
    w
}

/// Its loss: slower, if there is time.
pub(crate) fn lost(hs: f64, end: f64) -> Lost {
    let k = ((end - hs - 0.4) / 7.4).clamp(0.3, 1.3);
    let at = |x: f64| hs + x * k;
    Lost {
        falls: at(0.25),
        lies: at(2.3),
        glass: at(3.15),
        card: at(4.15),
        lifts: at(4.9),
        gone: at(6.7),
        end,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_over_before_the_loser_is_put_together_again() {
        for left in [3.0, 5.0, 8.0, 12.0, 17.0, 30.0] {
            let (w, l) = (won(40.0, 40.0 + left), lost(40.0, 40.0 + left));
            assert!(l.gone < l.end, "{left}");
            let mut was = w.drops;
            for f in w.flights() {
                for t in [f.out, f.sees, f.flies, f.tink[0], f.tink[1], f.click, f.hugs] {
                    assert!(t > was && t < w.end, "{left}: {f:?}");
                    was = t;
                }
            }
        }
        assert_eq!(won(40.0, 57.0).flights().len(), 3);
        assert_eq!(won(40.0, 51.0).flights().len(), 2);
        assert_eq!(won(40.0, 45.0).flights().len(), 1);
    }
}
