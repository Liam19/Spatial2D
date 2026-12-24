#![allow(missing_docs, reason = "benchmarks")]

mod grid_construct;

pub use grid_construct::*;

pub use rng::Rng;

pub use std::hint::black_box;
pub use std::time::Duration;

pub use criterion::measurement::WallTime;
pub use criterion::{
    BenchmarkGroup, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main,
};

pub use spatial2d::*;

pub type Group<'a> = BenchmarkGroup<'a, WallTime>;

/// Grid sides. `ArrayGrid` needs these at compile time, so they are `usize` consts.
pub const SMALL: usize = 32;
pub const MED: usize = 128;
/// Dynamic Grids only
pub const LARGE: usize = 1024;

/// Number of random positions used by the per-cell benchmarks.
pub const POINTS: usize = 1024;

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

/// Cheap deterministic scramble. Values are in 0..1000.
#[inline(always)]
pub fn cell_value(x: u32, y: u32) -> u32 {
    (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)).wrapping_mul(2_654_435_761) % 1000
}

pub fn dyn_grid(side: usize) -> Grid<u32> {
    Grid::from_fn(UVec2::splat(side as u32), |p| cell_value(p.x, p.y))
}

pub fn array_grid<const W: usize, const H: usize>() -> ArrayGrid<u32, W, H> {
    ArrayGrid::from_fn(|p| cell_value(p.x, p.y))
}

pub fn dims(side: usize) -> String {
    format!("{side}x{side}")
}

/// Deterministic xorshift32 positions, all in bounds.
pub fn random_positions(size: UVec2, count: usize) -> Vec<UVec2> {
    let mut state = 0x9E37_79B9_u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };

    (0..count)
        .map(|_| UVec2::new(next() % size.x, next() % size.y))
        .collect()
}

/// Generates random positions and sets the group's throughput to one element per position.
pub fn points(group: &mut Group<'_>, size: UVec2) -> Vec<UVec2> {
    let positions = random_positions(size, POINTS);
    group.throughput(Throughput::Elements(positions.len() as u64));
    positions
}

/// Sets the group's throughput to one element per grid cell.
pub fn whole_grid<G: Grid2D>(group: &mut Group<'_>, grid: &G) {
    group.throughput(Throughput::Elements(grid.element_count() as u64));
}

/// Calls `f` on every position and folds the results into a checksum.
#[inline(always)]
pub fn over(positions: &[UVec2], mut f: impl FnMut(UVec2) -> u32) -> u32 {
    positions
        .iter()
        .fold(0u32, |acc, &p| acc.wrapping_add(f(p)))
}

/// Folds a position iterator into a checksum.
#[inline(always)]
pub fn sum_positions(iter: impl Iterator<Item = UVec2>) -> u32 {
    iter.fold(0u32, |acc, p| acc.wrapping_add(p.x ^ p.y))
}

#[inline(always)]
pub fn mix(acc: u32, v: u32, pos: UVec2) -> u32 {
    acc.wrapping_add(v ^ pos.x ^ pos.y)
}

// /// Runs `$body` once for every (type, size) combination.
// ///
// /// Binds `$name` (&str), `$dims` (String) and `$grid` (the grid, declared `mut`).
// /// To compare another implementor, add a block below.
// #[macro_export]
// macro_rules! for_each_grid {
//     (|$name:ident, $dims:ident, $grid:ident| $body:block) => {{
//         {
//             let $name = "Grid";
//             let $dims = dims(SMALL);
//             #[allow(unused_mut)]
//             let mut $grid = dyn_grid(SMALL);
//             $body
//         }
//         {
//             let $name = "ArrayGrid";
//             let $dims = dims(SMALL);
//             #[allow(unused_mut)]
//             let mut $grid = array_grid::<SMALL, SMALL>();
//             $body
//         }
//         {
//             let $name = "Grid";
//             let $dims = dims(MED);
//             #[allow(unused_mut)]
//             let mut $grid = dyn_grid(MED);
//             $body
//         }
//         {
//             let $name = "ArrayGrid";
//             let $dims = dims(MED);
//             #[allow(unused_mut)]
//             let mut $grid = array_grid::<MED, MED>();
//             $body
//         }
//         {
//             let $name = "Grid";
//             let $dims = dims(LARGE);
//             #[allow(unused_mut)]
//             let mut $grid = dyn_grid(LARGE);
//             $body
//         }
//     }};
// }
