use crate::*;

pub trait GridRebind<V>: Grid2D {
    type Output: Grid2D<Item = V>;

    /// Creates a new Grid of the same size, but with the given elements
    fn transmute(&self, elements: &[V]) -> Self::Output
    where
        V: Clone;

    fn map(&self, f: impl Fn(&Self::Item) -> V) -> Self::Output;
}
