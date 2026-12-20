// size
// as_slice
// element_count
// is_in_bounds
// pos_to_idx
// idx_to_pos
// try_get
// get
// iter
// row
// rows
// col
// cols
// iter_with_pos
// offset
// offset_positions
// offset_positions_wrapping
// neighbours
// neighbours_wrapping
// neighbours_orth
// neighbours_orth_wrapping
// neighbours_diag
// neighbours_diag_wrapping
// neighbours_radius
// neighbours_radius_wrapping
// valid_dirs
// max_value
// min_value
// mean_value
// as_slice_mut
// try_get_mut
// get_mut
// row_mut
// rows_mut
// col_mut
// set
// set_all
// iter_mut
// iter_with_pos_mut
//
// use spatial2d::*;
//
// /// Cheap deterministic scramble. Values are in 0..1000
// #[inline(always)]
// fn cell_value(x: u32, y: u32) -> u32 {
//     (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)).wrapping_mul(2_654_435_761) % 1000
// }
//
// fn dyn_grid(side: u32) -> Grid<u32> {
//     Grid::from_fn(UVec2::splat(side), |p| cell_value(p.x, p.y))
// }
//
// fn array_grid() -> ArrayGrid<u32, 32, 32> {
//     ArrayGrid::from_fn(|p| cell_value(p.x, p.y))
// }
//
// fn random_positions(size: UVec2, count: usize) -> Vec<UVec2> {
//     let mut state = 0x9E37_79B9_u32; // xorshift32
//     let mut next = || {
//         state ^= state << 13;
//         state ^= state >> 17;
//         state ^= state << 5;
//         state
//     };
//     (0..count)
//         .map(|_| UVec2::new(next() % size.x, next() % size.y))
//         .collect()
// }

//! Benchmarks for every method of `Grid2D` and `GridMut`, compared across implementors.
//!
//! One `bench_*` function per trait method. Each body is expanded once per grid type by
//! `for_each_grid!`, so adding a new implementor is a single block in that macro.
//!
//! Results appear as `Grid2D/<method>/<type>/<size>`:
//!   cargo bench --bench grid2d_benchmarks                       # everything
//!   cargo bench --bench grid2d_benchmarks -- "Grid2D/get/"      # one method
//!   cargo bench --bench grid2d_benchmarks -- "/ArrayGrid/"      # one type

#![allow(missing_docs, reason = "benchmarks")]

use std::hint::black_box;
use std::time::Duration;

use criterion::measurement::WallTime;
use criterion::{
    BenchmarkGroup, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main,
};

use spatial2d::*;

type Group<'a> = BenchmarkGroup<'a, WallTime>;

/// Grid sides. `ArrayGrid` needs these at compile time, so they are `usize` consts.
const SMALL: usize = 32;
const MED: usize = 128;
/// Dynamic Grids only
const LARGE: usize = 1024;

/// Number of random positions used by the per-cell benchmarks.
const POINTS: usize = 1024;

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

/// Cheap deterministic scramble. Values are in 0..1000.
#[inline(always)]
fn cell_value(x: u32, y: u32) -> u32 {
    (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)).wrapping_mul(2_654_435_761) % 1000
}

fn dyn_grid(side: usize) -> Grid<u32> {
    Grid::from_fn(UVec2::splat(side as u32), |p| cell_value(p.x, p.y))
}

fn array_grid<const W: usize, const H: usize>() -> ArrayGrid<u32, W, H> {
    ArrayGrid::from_fn(|p| cell_value(p.x, p.y))
}

fn dims(side: usize) -> String {
    format!("{side}x{side}")
}

/// Deterministic xorshift32 positions, all in bounds.
fn random_positions(size: UVec2, count: usize) -> Vec<UVec2> {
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
fn points(group: &mut Group<'_>, size: UVec2) -> Vec<UVec2> {
    let positions = random_positions(size, POINTS);
    group.throughput(Throughput::Elements(positions.len() as u64));
    positions
}

/// Sets the group's throughput to one element per grid cell.
fn whole_grid<G: Grid2D>(group: &mut Group<'_>, grid: &G) {
    group.throughput(Throughput::Elements(grid.element_count() as u64));
}

/// Calls `f` on every position and folds the results into a checksum.
#[inline(always)]
fn over(positions: &[UVec2], mut f: impl FnMut(UVec2) -> u32) -> u32 {
    positions
        .iter()
        .fold(0u32, |acc, &p| acc.wrapping_add(f(p)))
}

/// Folds a position iterator into a checksum.
#[inline(always)]
fn sum_positions(iter: impl Iterator<Item = UVec2>) -> u32 {
    iter.fold(0u32, |acc, p| acc.wrapping_add(p.x ^ p.y))
}

#[inline(always)]
fn mix(acc: u32, v: u32, pos: UVec2) -> u32 {
    acc.wrapping_add(v ^ pos.x ^ pos.y)
}

/// Runs `$body` once for every (type, size) combination.
///
/// Binds `$name` (&str), `$dims` (String) and `$grid` (the grid, declared `mut`).
/// To compare another implementor, add a block below.
macro_rules! for_each_grid {
    (|$name:ident, $dims:ident, $grid:ident| $body:block) => {{
        {
            let $name = "Grid";
            let $dims = dims(SMALL);
            #[allow(unused_mut)]
            let mut $grid = dyn_grid(SMALL);
            $body
        }
        {
            let $name = "ArrayGrid";
            let $dims = dims(SMALL);
            #[allow(unused_mut)]
            let mut $grid = array_grid::<SMALL, SMALL>();
            $body
        }
        {
            let $name = "Grid";
            let $dims = dims(MED);
            #[allow(unused_mut)]
            let mut $grid = dyn_grid(MED);
            $body
        }
        {
            let $name = "ArrayGrid";
            let $dims = dims(MED);
            #[allow(unused_mut)]
            let mut $grid = array_grid::<MED, MED>();
            $body
        }
        {
            let $name = "Grid";
            let $dims = dims(LARGE);
            #[allow(unused_mut)]
            let mut $grid = dyn_grid(LARGE);
            $body
        }
    }};
}

// ===========================================================================
// Grid2D: required methods
// ===========================================================================

fn bench_size(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/size");

    for_each_grid!(|name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).size())
        });
    });

    group.finish();
}

fn bench_as_slice(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/as_slice");

    for_each_grid!(|name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).as_slice())
        });
    });

    group.finish();
}

// ===========================================================================
// Grid2D: indexing and bounds
// ===========================================================================

fn bench_element_count(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/element_count");

    for_each_grid!(|name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).element_count())
        });
    });

    group.finish();
}

fn bench_is_in_bounds(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/is_in_bounds");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| g.is_in_bounds(p) as u32)
            })
        });
    });

    group.finish();
}

fn bench_pos_to_idx(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/pos_to_idx");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| g.pos_to_idx(p) as u32)
            })
        });
    });

    group.finish();
}

fn bench_idx_to_pos(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/idx_to_pos");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());
        let indices: Vec<usize> = positions.iter().map(|&p| grid.pos_to_idx(p)).collect();

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                indices.iter().fold(0u32, |acc, &i| {
                    let p = g.idx_to_pos(i);
                    acc.wrapping_add(p.x ^ p.y)
                })
            })
        });
    });

    group.finish();
}

fn bench_try_get(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/try_get");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| g.try_get(p).copied().unwrap_or(0))
            })
        });
    });

    group.finish();
}

fn bench_get(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/get");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| *g.get(p))
            })
        });
    });

    group.finish();
}

// ===========================================================================
// Grid2D: iteration, rows and columns
// ===========================================================================

fn bench_iter(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/iter");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                black_box(&grid)
                    .iter()
                    .fold(0u32, |acc, &v| acc.wrapping_add(v))
            })
        });
    });

    group.finish();
}

fn bench_iter_with_pos(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/iter_with_pos");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                black_box(&grid)
                    .iter_with_pos()
                    .fold(0u32, |acc, (&v, pos)| mix(acc, v, pos))
            })
        });
    });

    group.finish();
}

fn bench_row(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/row");

    for_each_grid!(|name, dims, grid| {
        group.throughput(Throughput::Elements(grid.size().x as u64));
        let y = grid.size().y / 2;

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                black_box(&grid)
                    .row(black_box(y))
                    .iter()
                    .fold(0u32, |acc, &v| acc.wrapping_add(v))
            })
        });
    });

    group.finish();
}

fn bench_rows(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/rows");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                black_box(&grid).rows().fold(0u32, |acc, row| {
                    row.iter().fold(acc, |a, &v| a.wrapping_add(v))
                })
            })
        });
    });

    group.finish();
}

fn bench_col(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/col");

    for_each_grid!(|name, dims, grid| {
        group.throughput(Throughput::Elements(grid.size().y as u64));
        let x = grid.size().x / 2;

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                black_box(&grid)
                    .col(black_box(x))
                    .fold(0u32, |acc, &v| acc.wrapping_add(v))
            })
        });
    });

    group.finish();
}

fn bench_cols(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/cols");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                black_box(&grid)
                    .cols()
                    .fold(0u32, |acc, col| col.fold(acc, |a, &v| a.wrapping_add(v)))
            })
        });
    });

    group.finish();
}

// ===========================================================================
// Grid2D: offsets and neighbours (one call per random position)
// ===========================================================================

fn bench_offset(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/offset");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                positions.iter().enumerate().fold(0u32, |acc, (i, &p)| {
                    let offset = Dir::ALL_VECTORS[i & 7];
                    acc.wrapping_add(g.offset(p, offset).map_or(0, |q| q.x ^ q.y))
                })
            })
        });
    });

    group.finish();
}

fn bench_offset_positions(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/offset_positions");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| {
                    sum_positions(g.offset_positions(p, &Dir::ALL_VECTORS))
                })
            })
        });
    });

    group.finish();
}

fn bench_offset_positions_wrapping(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/offset_positions_wrapping");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| {
                    sum_positions(g.offset_positions_wrapping(p, &Dir::ALL_VECTORS))
                })
            })
        });
    });

    group.finish();
}

fn bench_neighbours(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/neighbours");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| sum_positions(g.neighbours(p)))
            })
        });
    });

    group.finish();
}

fn bench_neighbours_wrapping(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/neighbours_wrapping");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| sum_positions(g.neighbours_wrapping(p)))
            })
        });
    });

    group.finish();
}

fn bench_neighbours_orth(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/neighbours_orth");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| sum_positions(g.neighbours_orth(p)))
            })
        });
    });

    group.finish();
}

fn bench_neighbours_orth_wrapping(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/neighbours_orth_wrapping");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| sum_positions(g.neighbours_orth_wrapping(p)))
            })
        });
    });

    group.finish();
}

fn bench_neighbours_diag(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/neighbours_diag");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| sum_positions(g.neighbours_diag(p)))
            })
        });
    });

    group.finish();
}

fn bench_neighbours_diag_wrapping(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/neighbours_diag_wrapping");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| sum_positions(g.neighbours_diag_wrapping(p)))
            })
        });
    });

    group.finish();
}

/// One group per radius so each radius compares the types directly.
fn bench_neighbours_radius(c: &mut Criterion) {
    for radius in [1.0f32, 2.0, 4.0] {
        let mut group = c.benchmark_group(format!("Grid2D/neighbours_radius/r{radius}"));

        for_each_grid!(|name, dims, grid| {
            let positions = points(&mut group, grid.size());

            group.bench_function(BenchmarkId::new(name, &dims), |b| {
                b.iter(|| {
                    let g = black_box(&grid);
                    over(&positions, |p| {
                        sum_positions(g.neighbours_radius(p, black_box(radius)))
                    })
                })
            });
        });

        group.finish();
    }
}

fn bench_valid_dirs(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/valid_dirs");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&grid);
                over(&positions, |p| {
                    g.valid_dirs(p)
                        .fold(0u32, |acc, d| acc.wrapping_add(d as u32))
                })
            })
        });
    });

    group.finish();
}

// ===========================================================================
// Grid2D: aggregates
// ===========================================================================

fn bench_max_value(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/max_value");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).max_value())
        });
    });

    group.finish();
}

fn bench_min_value(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/min_value");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).min_value())
        });
    });

    group.finish();
}

fn bench_mean_value(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/mean_value");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).mean_value())
        });
    });

    group.finish();
}

// ===========================================================================
// GridMut
// ===========================================================================

fn bench_as_slice_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/as_slice_mut");

    for_each_grid!(|name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            // Return a raw pointer: a `&mut` borrowed from the closure can't escape it
            b.iter(|| black_box(&mut grid).as_slice_mut().as_mut_ptr())
        });
    });

    group.finish();
}

fn bench_try_get_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/try_get_mut");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&mut grid);
                for &p in &positions {
                    if let Some(v) = g.try_get_mut(p) {
                        *v = v.wrapping_add(1);
                    }
                }
            })
        });
    });

    group.finish();
}

fn bench_get_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/get_mut");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&mut grid);
                for &p in &positions {
                    let v = g.get_mut(p);
                    *v = v.wrapping_add(1);
                }
            })
        });
    });

    group.finish();
}

fn bench_set(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/set");

    for_each_grid!(|name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&mut grid);
                for &p in &positions {
                    g.set(p.x ^ p.y, p);
                }
            })
        });
    });

    group.finish();
}

fn bench_set_all(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/set_all");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&mut grid).set_all(black_box(7)))
        });
    });

    group.finish();
}

fn bench_iter_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/iter_mut");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                for v in black_box(&mut grid).iter_mut() {
                    *v = v.wrapping_add(1);
                }
            })
        });
    });

    group.finish();
}

fn bench_iter_with_pos_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/iter_with_pos_mut");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                for (v, pos) in black_box(&mut grid).iter_with_pos_mut() {
                    *v = pos.x ^ pos.y;
                }
            })
        });
    });

    group.finish();
}

fn bench_row_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/row_mut");

    for_each_grid!(|name, dims, grid| {
        group.throughput(Throughput::Elements(grid.size().x as u64));
        let y = grid.size().y / 2;

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                for v in black_box(&mut grid).row_mut(black_box(y)) {
                    *v = v.wrapping_add(1);
                }
            })
        });
    });

    group.finish();
}

fn bench_rows_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/rows_mut");

    for_each_grid!(|name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                for (y, row) in black_box(&mut grid).rows_mut().enumerate() {
                    row.fill(y as u32);
                }
            })
        });
    });

    group.finish();
}

fn bench_col_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/col_mut");

    for_each_grid!(|name, dims, grid| {
        group.throughput(Throughput::Elements(grid.size().y as u64));
        let x = grid.size().x / 2;

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                for v in black_box(&mut grid).col_mut(black_box(x)) {
                    *v = v.wrapping_add(1);
                }
            })
        });
    });

    group.finish();
}

// ===========================================================================
// Registration
// ===========================================================================

criterion_group!(
    name = benches;
    config = Criterion::default()
        .sample_size(32)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(3));
    targets =
        // Grid2D: required
        bench_size,
        bench_as_slice,
        // Grid2D: indexing and bounds
        bench_element_count,
        bench_is_in_bounds,
        bench_pos_to_idx,
        bench_idx_to_pos,
        bench_try_get,
        bench_get,
        // Grid2D: iteration, rows and columns
        bench_iter,
        bench_iter_with_pos,
        bench_row,
        bench_rows,
        bench_col,
        bench_cols,
        // Grid2D: offsets and neighbours
        bench_offset,
        bench_offset_positions,
        bench_offset_positions_wrapping,
        bench_neighbours,
        bench_neighbours_wrapping,
        bench_neighbours_orth,
        bench_neighbours_orth_wrapping,
        bench_neighbours_diag,
        bench_neighbours_diag_wrapping,
        bench_neighbours_radius,
        bench_valid_dirs,
        // Grid2D: aggregates
        bench_max_value,
        bench_min_value,
        bench_mean_value,
        // GridMut
        bench_as_slice_mut,
        bench_try_get_mut,
        bench_get_mut,
        bench_set,
        bench_set_all,
        bench_iter_mut,
        bench_iter_with_pos_mut,
        bench_row_mut,
        bench_rows_mut,
        bench_col_mut,
);
criterion_main!(benches);
