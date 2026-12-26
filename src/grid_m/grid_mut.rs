use crate::*;

use std::{iter::StepBy, slice::ChunksExactMut};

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

    fn set(&mut self, pos: UVec2, value: Self::Item) {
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

    /// In-place normalizing of each element
    fn normalize(&mut self)
    where
        Self::Item: GridFloat,
    {
        let zero = <Self::Item as GridFloat>::ZERO;
        let max = self
            .as_slice()
            .iter()
            .fold(zero, |m, &v| if v > m { v } else { m });

        // avoids 0/0 on an empty or all-zero grid
        if max > zero {
            for v in self.as_slice_mut() {
                *v = *v / max;
            }
        }
    }
}

pub trait GridFloat: Copy + PartialEq + PartialOrd + std::ops::Div<Output = Self> {
    const ZERO: Self;
}

impl GridFloat for f32 {
    const ZERO: Self = 0.0;
}
impl GridFloat for f64 {
    const ZERO: Self = 0.0;
}
