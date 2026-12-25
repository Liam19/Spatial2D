use crate::*;

/// Methods for converting a grid to use a different element type
pub trait GridRebind<V>: Grid2D {
    type Output: Grid2D<Item = V>;

    /// Creates a new Grid of the same size, but with the given elements
    fn transmute(&self, elements: &[V]) -> Self::Output
    where
        V: Clone;

    fn map(&self, f: impl Fn(&Self::Item) -> V) -> Self::Output;

    fn map_with_pos(&self, f: impl Fn(&Self::Item, UVec2) -> V) -> Self::Output;
}
