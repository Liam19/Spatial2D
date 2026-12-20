use crate::*;

/// MAYBE
#[derive(Clone, Default, Debug)]
pub struct GridSelection(Vec<UVec2>);

impl GridSelection {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self(Vec::with_capacity(capacity))
    }

    /// Adds a position to the end
    pub fn push(&mut self, pos: UVec2) {
        todo!()
    }

    /// Adds a position in row-major order
    pub fn insert(&mut self, pos: UVec2) {
        todo!()
    }

    pub fn remove(&mut self, pos: UVec2) {
        todo!()
    }

    pub fn remove_at(&mut self, idx: usize) {
        todo!()
    }
}
