use crate::*;

use std::{iter::StepBy, slice::ChunksExact};

pub trait Grid2D: Sized {
    type Item;

    fn size(&self) -> UVec2;
    fn as_slice(&self) -> &[Self::Item];

    fn element_count(&self) -> usize {
        self.as_slice().len()
    }

    fn is_in_bounds(&self, pos: UVec2) -> bool {
        let s = self.size();

        pos.x < s.x && pos.y < s.y
    }

    fn pos_to_idx(&self, pos: UVec2) -> usize {
        // debug_assert!(
        //     self.is_in_bounds(pos),
        //     "Position {} is out of bounds for matrix of size {}",
        //     pos,
        //     self.size
        // );

        (pos.y * self.size().x + pos.x) as usize
    }

    fn idx_to_pos(&self, idx: usize) -> UVec2 {
        // debug_assert!(
        //     idx < self.element_count(),
        //     "Index {} is out of bounds for matrix of size {} ({} elements)",
        //     idx,
        //     self.size,
        //     self.element_count()
        // );

        let width = self.size().x;
        let idx = idx as u32;

        UVec2::new(idx % width, idx / width)
    }

    fn try_get(&self, pos: UVec2) -> Option<&Self::Item> {
        self.is_in_bounds(pos)
            .then(|| &self.as_slice()[self.pos_to_idx(pos)])
    }

    fn get(&self, pos: UVec2) -> &Self::Item {
        assert!(
            self.is_in_bounds(pos),
            "{pos} out of bounds for {}",
            self.size()
        );

        &self.as_slice()[self.pos_to_idx(pos)]
    }

    fn iter(&self) -> std::slice::Iter<'_, Self::Item> {
        self.as_slice().iter()
    }

    /// One row as a slice
    fn row(&self, y: u32) -> &[Self::Item] {
        let s = self.size();
        assert!(y < s.y, "row {y} out of bounds for height {}", s.y);

        let w = s.x as usize;
        let start = y as usize * w;
        &self.as_slice()[start..start + w]
    }

    fn rows(&self) -> ChunksExact<'_, Self::Item> {
        // max(1): chunks_exact(0) panics. A zero-width grid has no elements, so this yields nothing.
        self.as_slice().chunks_exact(self.size().x.max(1) as usize)
    }

    /// One column: every `width`-th element starting at `x`
    fn col(&self, x: u32) -> StepBy<std::slice::Iter<'_, Self::Item>> {
        let w = self.size().x;
        assert!(x < w, "column {x} out of bounds for width {w}");

        // get() rather than [x..] so a zero-height grid doesn't panic
        let tail = self.as_slice().get(x as usize..).unwrap_or(&[]);
        tail.iter().step_by(w as usize)
    }

    fn cols(&self) -> Cols<'_, Self::Item> {
        Cols::new(self.as_slice(), self.size().x)
    }

    fn iter_with_pos(&self) -> PosIter<'_, Self::Item> {
        PosIter::new(self.as_slice(), self.size().x)
    }

    fn offset(&self, pos: UVec2, offset: IVec2) -> Option<UVec2> {
        let p = UVec2::new(
            pos.x.checked_add_signed(offset.x)?,
            pos.y.checked_add_signed(offset.y)?,
        );

        self.is_in_bounds(p).then_some(p)
    }

    fn offset_positions<'a>(&self, pos: UVec2, offsets: &'a [IVec2]) -> OffsetPositions<'a> {
        OffsetPositions::new(pos, self.size(), offsets)
    }

    fn offset_positions_wrapping<'a>(
        &self,
        pos: UVec2,
        offsets: &'a [IVec2],
    ) -> WrappingPositions<'a> {
        WrappingPositions::new(pos, self.size(), offsets)
    }

    fn neighbours(&self, pos: UVec2) -> OffsetPositions<'static> {
        self.offset_positions(pos, &Dir::ALL_VECTORS)
    }

    fn neighbours_wrapping(&self, pos: UVec2) -> WrappingPositions<'static> {
        self.offset_positions_wrapping(pos, &Dir::ALL_VECTORS)
    }

    fn neighbours_orth(&self, pos: UVec2) -> OffsetPositions<'static> {
        self.offset_positions(pos, &Dir::ALL_VECTORS_ORTH)
    }

    /// Orthogonal offsets
    fn neighbours_orth_wrapping(&self, pos: UVec2) -> WrappingPositions<'static> {
        self.offset_positions_wrapping(pos, &Dir::ALL_VECTORS_ORTH)
    }

    fn neighbours_diag(&self, pos: UVec2) -> OffsetPositions<'static> {
        self.offset_positions(pos, &Dir::ALL_VECTORS_DIAG)
    }

    fn neighbours_diag_wrapping(&self, pos: UVec2) -> WrappingPositions<'static> {
        self.offset_positions_wrapping(pos, &Dir::ALL_VECTORS_DIAG)
    }

    /// <=
    fn neighbours_radius(&self, pos: UVec2, radius: f32) -> RadiusPositions {
        RadiusPositions::new(pos, self.size(), radius)
    }

    fn neighbours_radius_wrapping(&self, pos: UVec2, radius: f32) -> RadiusWrappingPositions {
        RadiusWrappingPositions::new(pos, self.size(), radius)
    }

    fn valid_dirs(&self, pos: UVec2) -> ValidDirs {
        ValidDirs::new(pos, self.size())
    }
}
