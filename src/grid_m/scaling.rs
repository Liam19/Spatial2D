use crate::*;
use std::cmp::Ordering;

/// Types whose mean can be taken
pub trait Average: Copy {
    fn average(values: &[Self]) -> Self;
}

macro_rules! impl_average_int {
    ($($t:ty),*) => {$(
        impl Average for $t {
            fn average(values: &[Self]) -> Self {
                // i128 so the sum can't overflow; rounds half up
                let sum: i128 = values.iter().map(|&v| v as i128).sum();
                let n = values.len() as i128;

                (sum + n / 2).div_euclid(n) as $t
            }
        }
    )*};
}

macro_rules! impl_average_float {
    ($($t:ty),*) => {$(
        impl Average for $t {
            fn average(values: &[Self]) -> Self {
                values.iter().sum::<$t>() / values.len() as $t
            }
        }
    )*};
}

impl_average_int!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);
impl_average_float!(f32, f64);

impl<T: Clone> Grid<T> {
    // ---------------- Upscaling ----------------

    /// Each cell becomes a `factor` x `factor` block
    pub fn upscale_nearest(src: &impl Grid2D<Item = T>, factor: u32) -> Self {
        assert!(factor > 0, "factor must be non-zero");

        Grid::from_fn(src.size() * factor, |p| src.get(p / factor).clone())
    }

    // ---------------- Downscaling ----------------

    /// The centre cell of each block (biased top-left)
    pub fn downscale_nearest(src: &impl Grid2D<Item = T>, factor: u32) -> Self {
        assert!(
            factor > 0 && src.size() % factor == UVec2::ZERO,
            "scale factor must be non-zero, & a multiple of grid size (size: {}, factor: {})",
            src.size(),
            factor
        );

        let centre = UVec2::splat((factor - 1) / 2);

        Grid::from_fn(src.size() / factor, |p| {
            src.get(p * factor + centre).clone()
        })
    }

    /// The mean of each block
    pub fn downscale_average(src: &impl Grid2D<Item = T>, factor: u32) -> Self
    where
        T: Average,
    {
        Self::downscale_blocks(src, factor, T::average)
    }

    /// The most common value in each block (ties: first in row-major order)
    pub fn downscale_mode(src: &impl Grid2D<Item = T>, factor: u32) -> Self
    where
        T: PartialEq,
    {
        Self::downscale_blocks(src, factor, |block| {
            block
                .iter()
                .rev() // max_by_key keeps the last max, so reverse
                .max_by_key(|&a| block.iter().filter(|&b| a == b).count())
                .unwrap()
                .clone()
        })
    }

    /// The middle value of each block (lower median)
    pub fn downscale_median(src: &impl Grid2D<Item = T>, factor: u32) -> Self
    where
        T: PartialOrd,
    {
        let mut sorted = Vec::new();

        Self::downscale_blocks(src, factor, move |block| {
            sorted.clear();
            sorted.extend_from_slice(block);
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
            sorted[(sorted.len() - 1) / 2].clone()
        })
    }

    /// The largest value in each block. For bool: true if any are true
    pub fn downscale_max(src: &impl Grid2D<Item = T>, factor: u32) -> Self
    where
        T: PartialOrd,
    {
        Self::downscale_blocks(src, factor, |block| {
            block[1..]
                .iter()
                .fold(&block[0], |m, v| if v > m { v } else { m })
                .clone()
        })
    }

    /// The smallest value in each block. For bool: true only if all are true
    pub fn downscale_min(src: &impl Grid2D<Item = T>, factor: u32) -> Self
    where
        T: PartialOrd,
    {
        Self::downscale_blocks(src, factor, |block| {
            block[1..]
                .iter()
                .fold(&block[0], |m, v| if v < m { v } else { m })
                .clone()
        })
    }

    /// Shared block walker
    fn downscale_blocks(
        src: &impl Grid2D<Item = T>,
        factor: u32,
        mut reduce: impl FnMut(&[T]) -> T,
    ) -> Self {
        assert!(
            factor > 0 && src.size() % factor == UVec2::ZERO,
            "scale factor must be non-zero, & a multiple of grid size (size: {}, factor: {})",
            src.size(),
            factor
        );

        let f = factor as usize;
        let mut block = Vec::with_capacity(f * f);

        Grid::from_fn(src.size() / factor, |p| {
            block.clear();
            for y in p.y * factor..(p.y + 1) * factor {
                let x = p.x as usize * f;
                block.extend_from_slice(&src.row(y)[x..x + f]);
            }
            reduce(&block)
        })
    }
}

impl Grid<f32> {
    /// Smooth upscale, sampling at cell centres and clamping at the edges
    pub fn upscale_bilinear(src: &impl Grid2D<Item = f32>, factor: u32) -> Self {
        assert!(factor > 0, "factor must be non-zero");
        let size = src.size();
        let max = size.saturating_sub(UVec2::ONE).as_vec2();

        Grid::from_fn(size * factor, |p| {
            let s = ((p.as_vec2() + 0.5) / factor as f32 - 0.5).clamp(Vec2::ZERO, max);
            let a = s.as_uvec2();
            let b = (a + UVec2::ONE).min(size - UVec2::ONE);
            let t = s - a.as_vec2();

            let lerp = |u: f32, v: f32, t: f32| u + (v - u) * t;
            let top = lerp(*src.get(a), *src.get(UVec2::new(b.x, a.y)), t.x);
            let bottom = lerp(*src.get(UVec2::new(a.x, b.y)), *src.get(b), t.x);
            lerp(top, bottom, t.y)
        })
    }
}
