//! Short lists and sets of squares without the heap, so that a brain can try thousands of moves a turn.

use crate::stage::At;

/// A short list of fighters or squares, by their numbers, in an order that matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct List<const N: usize> {
    items: [u8; N],
    len: u8,
}

impl<const N: usize> List<N> {
    /// An empty one.
    pub const fn new() -> List<N> {
        List { items: [0; N], len: 0 }
    }

    /// Puts one more at its end.
    pub fn push(&mut self, item: usize) {
        self.items[usize::from(self.len)] = item as u8;
        self.len += 1;
    }

    fn slice(&self) -> &[u8] {
        &self.items[..usize::from(self.len)]
    }

    /// How many there are.
    pub fn len(&self) -> usize {
        usize::from(self.len)
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The one in place `i`, from 0.
    pub fn get(&self, i: usize) -> Option<usize> {
        self.slice().get(i).map(|&x| usize::from(x))
    }

    /// The first of them.
    pub fn first(&self) -> Option<usize> {
        self.get(0)
    }

    /// The last of them.
    pub fn last(&self) -> Option<usize> {
        self.slice().last().map(|&x| usize::from(x))
    }

    /// Whether `item` is one of them.
    pub fn has(&self, item: usize) -> bool {
        self.slice().contains(&(item as u8))
    }

    /// The same ones, the last first.
    pub fn reversed(mut self) -> List<N> {
        self.items[..usize::from(self.len)].reverse();
        self
    }

    /// Takes the last one off.
    pub fn pop(&mut self) -> Option<usize> {
        let last = self.last()?;
        self.len -= 1;
        Some(last)
    }

    /// The first `n` of them.
    pub fn at_most(mut self, n: usize) -> List<N> {
        self.len = self.len.min(n as u8);
        self
    }

    /// Those that `keep` wants.
    pub fn only(self, keep: impl Fn(usize) -> bool) -> List<N> {
        self.into_iter().filter(|&x| keep(x)).collect()
    }

    /// The smallest `key` first; where it is the same, as they were.
    pub fn sorted_by<K: Ord>(mut self, key: impl Fn(usize) -> K) -> List<N> {
        self.items[..usize::from(self.len)].sort_by_key(|&x| key(usize::from(x)));
        self
    }
}

/// Goes through a [`List`] from its start.
pub(crate) struct Items<const N: usize> {
    list: List<N>,
    next: usize,
}

impl<const N: usize> Iterator for Items<N> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        let item = self.list.get(self.next);
        self.next += 1;
        item
    }
}

impl<const N: usize> IntoIterator for List<N> {
    type Item = usize;
    type IntoIter = Items<N>;

    fn into_iter(self) -> Items<N> {
        Items { list: self, next: 0 }
    }
}

impl<const N: usize> FromIterator<usize> for List<N> {
    fn from_iter<I: IntoIterator<Item = usize>>(items: I) -> List<N> {
        let mut list = List::new();
        for item in items {
            list.push(item);
        }
        list
    }
}

/// A set of squares; it goes through them in the stage's order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Squares(u128);

impl Squares {
    /// No square at all.
    pub const NONE: Squares = Squares(0);

    /// Puts `q` in.
    pub fn add(&mut self, q: At) {
        self.0 |= 1 << q;
    }

    /// Whether `q` is in it.
    pub fn has(self, q: At) -> bool {
        (self.0 >> q) & 1 == 1
    }

    /// Puts all of `others` in.
    pub fn join(&mut self, others: Squares) {
        self.0 |= others.0;
    }

    /// Only `q`.
    pub fn just(q: At) -> Squares {
        Squares(1 << q)
    }

    /// Takes `q` out.
    pub fn remove(&mut self, q: At) {
        self.0 &= !(1 << q);
    }

    /// All that are in this one or in `others`.
    pub fn and(self, others: Squares) -> Squares {
        Squares(self.0 | others.0)
    }

    /// Those that are in `others` too.
    pub fn both(self, others: Squares) -> Squares {
        Squares(self.0 & others.0)
    }

    /// Those that are not in `others`.
    pub fn without(self, others: Squares) -> Squares {
        Squares(self.0 & !others.0)
    }

    /// Whether there are none.
    pub fn none(self) -> bool {
        self.0 == 0
    }

    /// How many there are.
    pub fn many(self) -> usize {
        self.0.count_ones() as usize
    }
}

impl Iterator for Squares {
    type Item = At;

    /// Takes the first one out.
    fn next(&mut self) -> Option<At> {
        if self.0 == 0 {
            return None;
        }
        let q = self.0.trailing_zeros() as At;
        self.0 &= self.0 - 1;
        Some(q)
    }
}

impl FromIterator<At> for Squares {
    fn from_iter<I: IntoIterator<Item = At>>(items: I) -> Squares {
        let mut set = Squares::default();
        for q in items {
            set.add(q);
        }
        set
    }
}

/// The one of `items` that is worth the most, of equals the first.
pub(crate) fn best_of<T: Copy>(items: impl IntoIterator<Item = T>, worth: impl Fn(T) -> f64) -> Option<T> {
    let mut best: Option<(T, f64)> = None;
    for item in items {
        let w = worth(item);
        if best.is_none_or(|(_, most)| w > most) {
            best = Some((item, w));
        }
    }
    best.map(|(item, _)| item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_and_sets_keep_their_order() {
        let list: List<8> = [5, 2, 7, 2].into_iter().collect();
        assert_eq!(list.sorted_by(|x| x).into_iter().collect::<Vec<_>>(), [2, 2, 5, 7]);
        assert_eq!(list.reversed().at_most(2).into_iter().collect::<Vec<_>>(), [2, 7]);
        assert_eq!((list.first(), list.last(), list.len()), (Some(5), Some(2), 4));
        assert_eq!(list.only(|x| x != 2).into_iter().collect::<Vec<_>>(), [5, 7]);
        let set: Squares = [95, 3, 40].into_iter().collect();
        assert_eq!(set.collect::<Vec<_>>(), [3, 40, 95]);
        assert!(set.has(40) && !set.has(41));
        assert_eq!(best_of([3, 1, 4, 4], f64::from), Some(4));
        assert_eq!(best_of([(0, 7), (1, 7)], |x| f64::from(x.1)), Some((0, 7)));
    }
}
