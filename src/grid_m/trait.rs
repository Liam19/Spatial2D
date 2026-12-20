use crate::*;

use core::ops::{AddAssign, Div};
use std::{
    iter::StepBy,
    slice::{ChunksExact, ChunksExactMut},
};

pub trait Grid2D {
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

    fn cols(&self) -> impl Iterator<Item = StepBy<std::slice::Iter<'_, Self::Item>>> {
        (0..self.size().x).map(move |x| self.col(x))
    }

    fn iter_with_pos(&self) -> impl Iterator<Item = (&Self::Item, UVec2)> {
        let w = self.size().x.max(1) as usize;
        self.as_slice()
            .chunks_exact(w)
            .enumerate()
            .flat_map(move |(y, row)| {
                row.iter()
                    .enumerate()
                    .map(move |(x, v)| (v, UVec2::new(x as u32, y as u32)))
            })
    }

    fn offset(&self, pos: UVec2, offset: IVec2) -> Option<UVec2> {
        let p = UVec2::new(
            pos.x.checked_add_signed(offset.x)?,
            pos.y.checked_add_signed(offset.y)?,
        );

        self.is_in_bounds(p).then_some(p)
    }

    fn offset_positions(&self, pos: UVec2, offsets: &[IVec2]) -> impl Iterator<Item = UVec2> {
        offsets.iter().filter_map(move |&o| self.offset(pos, o))
    }

    fn offset_positions_wrapping(
        &self,
        pos: UVec2,
        offsets: &[IVec2],
    ) -> impl Iterator<Item = UVec2> {
        let size = self.size().as_ivec2();
        let pos = pos.as_ivec2();

        offsets
            .iter()
            .map(move |&o| (pos + o).rem_euclid(size).as_uvec2())
    }

    fn neighbours(&self, pos: UVec2) -> impl Iterator<Item = UVec2> {
        self.offset_positions(pos, &Dir::ALL_VECTORS)
    }

    fn neighbours_wrapping(&self, pos: UVec2) -> impl Iterator<Item = UVec2> {
        self.offset_positions_wrapping(pos, &Dir::ALL_VECTORS)
    }

    /// Orthogonal offsets
    fn neighbours_orth(&self, pos: UVec2) -> impl Iterator<Item = UVec2> {
        self.offset_positions(pos, &Dir::ALL_VECTORS_ORTH)
    }

    /// Orthogonal offsets
    fn neighbours_orth_wrapping(&self, pos: UVec2) -> impl Iterator<Item = UVec2> {
        self.offset_positions_wrapping(pos, &Dir::ALL_VECTORS_ORTH)
    }

    /// Diagonal offsets
    ///
    /// Only returns positions that are in bounds
    fn neighbours_diag(&self, pos: UVec2) -> impl Iterator<Item = UVec2> {
        self.offset_positions(pos, &Dir::ALL_VECTORS_DIAG)
    }

    /// Diagonal offsets
    fn neighbours_diag_wrapping(&self, pos: UVec2) -> impl Iterator<Item = UVec2> {
        self.offset_positions_wrapping(pos, &Dir::ALL_VECTORS_DIAG)
    }

    /// <=
    fn neighbours_radius(&self, pos: UVec2, radius: f32) -> impl Iterator<Item = UVec2> {
        let r = radius as u32;
        let r_sq = radius * radius;
        let max = self.size() - UVec2::ONE;
        let (x0, x1) = (pos.x.saturating_sub(r), (pos.x + r).min(max.x));
        let (y0, y1) = (pos.y.saturating_sub(r), (pos.y + r).min(max.y));

        (y0..=y1)
            .flat_map(move |y| (x0..=x1).map(move |x| UVec2::new(x, y)))
            .filter(move |&p| {
                let (dx, dy) = (p.x.abs_diff(pos.x), p.y.abs_diff(pos.y));
                p != pos && ((dx * dx + dy * dy) as f32) <= r_sq
            })
    }

    // fn neighbours_radius_wrapping(&self, pos: UVec2) -> impl Iterator<Item = UVec2> {
    //     //
    // }

    fn valid_dirs(&self, pos: UVec2) -> impl Iterator<Item = Dir> {
        Dir::ALL
            .into_iter()
            .filter(move |d| self.offset(pos, d.to_vector()).is_some())
    }

    fn max_value(&self) -> (&Self::Item, UVec2)
    where
        Self::Item: PartialOrd,
    {
        let (idx, v) = self
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .unwrap();
        (v, self.idx_to_pos(idx))
    }

    fn min_value(&self) -> (&Self::Item, UVec2)
    where
        Self::Item: PartialOrd,
    {
        let (idx, v) = self
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .unwrap();
        (v, self.idx_to_pos(idx))
    }

    /// TODO - return Self::Item ?
    fn mean_value(&self) -> f64
    where
        Self::Item: Copy + Into<f64>,
    {
        let sum: f64 = self.iter().map(|&v| v.into()).sum();

        sum / f64::from(self.element_count() as u32)
    }
}

pub trait GridMut: Grid2D {
    fn as_slice_mut(&mut self) -> &mut [Self::Item];

    fn try_get_mut(&mut self, pos: UVec2) -> Option<&mut Self::Item> {
        self.is_in_bounds(pos).then(|| {
            let idx = self.pos_to_idx(pos);

            &mut self.as_slice_mut()[idx]
        })
    }

    fn get_mut(&mut self, pos: UVec2) -> &mut Self::Item {
        assert!(
            self.is_in_bounds(pos),
            "{pos} out of bounds for {}",
            self.size()
        );

        let idx = self.pos_to_idx(pos);

        &mut self.as_slice_mut()[idx]
    }

    /// One row as a slice
    fn row_mut(&mut self, y: u32) -> &mut [Self::Item] {
        let s = self.size();
        assert!(y < s.y, "row {y} out of bounds for height {}", s.y);

        let w = s.x as usize;
        let start = y as usize * w;
        &mut self.as_slice_mut()[start..start + w]
    }

    fn rows_mut(&mut self) -> ChunksExactMut<'_, Self::Item> {
        let w = self.size().x;
        // max(1): chunks_exact(0) panics. A zero-width grid has no elements, so this yields nothing.
        self.as_slice_mut().chunks_exact_mut(w.max(1) as usize)
    }

    /// One column: every `width`-th element starting at `x`
    fn col_mut(&mut self, x: u32) -> StepBy<std::slice::IterMut<'_, Self::Item>> {
        let w = self.size().x;
        assert!(x < w, "column {x} out of bounds for width {w}");

        // get() rather than [x..] so a zero-height grid doesn't panic
        let tail = self.as_slice_mut().get_mut(x as usize..).unwrap_or(&mut []);
        tail.iter_mut().step_by(w as usize)
    }

    fn set(&mut self, value: Self::Item, pos: UVec2) {
        *self.get_mut(pos) = value;
    }

    fn set_all(&mut self, value: Self::Item)
    where
        Self::Item: Clone,
    {
        self.as_slice_mut().fill(value);
    }

    fn iter_mut(&mut self) -> std::slice::IterMut<'_, Self::Item> {
        self.as_slice_mut().iter_mut()
    }

    fn iter_with_pos_mut(&mut self) -> impl Iterator<Item = (&mut Self::Item, UVec2)> {
        let w = self.size().x.max(1) as usize;
        self.as_slice_mut()
            .chunks_exact_mut(w)
            .enumerate()
            .flat_map(move |(y, row)| {
                row.iter_mut()
                    .enumerate()
                    .map(move |(x, v)| (v, UVec2::new(x as u32, y as u32)))
            })
    }
}

// UVec2::checked_add_signed()

pub trait GridUnchecked: Grid2D {
    //
}

pub trait GridParallel: Grid2D {
    //
}
