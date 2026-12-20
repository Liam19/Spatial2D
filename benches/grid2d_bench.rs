//! Criterion benchmarks for types implementing Grid2D / GridMut.
//!
//! 1. Add Criterion to Cargo.toml:
//!      [dev-dependencies]
//!      criterion = "0.5"
//!
//! 2. Create `benches/grid2d.rs` and put this file there.
//!
//! 3. Change the crate import below, then register each grid type in
//!    `criterion_benchmark` (examples are shown there).
//!
//! Each factory must construct a grid of the requested size and initialise it
//! with the same deterministic values. The factory is called outside the
//! timed section for mutable benchmarks.

use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};

// Change this to the module/path where your traits are defined.
use spatial2d::*;

#[inline]
fn consume_positions(iter: impl Iterator<Item = UVec2>) {
    for pos in iter {
        black_box(pos);
    }
}

#[inline]
fn consume_refs<'a>(iter: impl Iterator<Item = &'a u32>) {
    for value in iter {
        black_box(value);
    }
}

fn bench_grid<G, F>(c: &mut Criterion, grid_name: &str, make_grid: F, grid: impl Grid2D)
where
    G: Grid2D<Item = u32>,
    F: Fn(UVec2) -> G,
{
    let mut group = c.benchmark_group(format!("Grid2D/{grid_name}"));

    for &(width, height) in SIZES {
        let size = UVec2::new(width, height);
        let grid = make_grid(size);
        let pos = UVec2::new(width / 2, height / 2);
        let idx = (height as usize / 2) * width as usize + width as usize / 2;
        let row_y = height / 2;
        let col_x = width / 2;

        let id = |name: &str| BenchmarkId::new(name, format!("{width}x{height}"));

        // Index conversion and element access.
        group.bench_function(id("pos_to_idx"), |b| {
            b.iter(|| black_box(grid.pos_to_idx(black_box(pos))))
        });
        group.bench_function(id("idx_to_pos"), |b| {
            b.iter(|| black_box(grid.idx_to_pos(black_box(idx))))
        });
        group.bench_function(id("is_in_bounds"), |b| {
            b.iter(|| black_box(grid.is_in_bounds(black_box(pos))))
        });
        group.bench_function(id("get"), |b| {
            b.iter(|| black_box(grid.get(black_box(pos))))
        });
        group.bench_function(id("try_get"), |b| {
            b.iter(|| black_box(grid.try_get(black_box(pos))))
        });

        // Full-grid and partial-grid traversal.
        group.bench_function(id("iter"), |b| {
            b.iter(|| consume_refs(black_box(grid.iter())))
        });
        group.bench_function(id("iter_with_pos"), |b| {
            b.iter(|| {
                for (value, position) in black_box(grid.iter_with_pos()) {
                    black_box((value, position));
                }
            })
        });
        group.bench_function(id("row"), |b| {
            b.iter(|| consume_refs(black_box(grid.row(black_box(row_y)).iter())))
        });
        group.bench_function(id("rows"), |b| {
            b.iter(|| {
                for row in black_box(grid.rows()) {
                    consume_refs(row.iter());
                }
            })
        });
        group.bench_function(id("col"), |b| {
            b.iter(|| consume_refs(black_box(grid.col(black_box(col_x)))))
        });
        group.bench_function(id("cols"), |b| {
            b.iter(|| {
                for col in black_box(grid.cols()) {
                    consume_refs(col);
                }
            })
        });

        // Neighbourhood queries. Consume the returned iterator so the
        // benchmark measures the work, not just iterator construction.
        group.bench_function(id("neighbours"), |b| {
            b.iter(|| consume_positions(black_box(grid.neighbours(black_box(pos)))))
        });
        group.bench_function(id("neighbours_wrapping"), |b| {
            b.iter(|| consume_positions(black_box(grid.neighbours_wrapping(black_box(pos)))))
        });
        group.bench_function(id("neighbours_orth"), |b| {
            b.iter(|| consume_positions(black_box(grid.neighbours_orth(black_box(pos)))))
        });
        group.bench_function(id("neighbours_orth_wrapping"), |b| {
            b.iter(|| consume_positions(black_box(grid.neighbours_orth_wrapping(black_box(pos)))))
        });
        group.bench_function(id("neighbours_diag"), |b| {
            b.iter(|| consume_positions(black_box(grid.neighbours_diag(black_box(pos)))))
        });
        group.bench_function(id("neighbours_diag_wrapping"), |b| {
            b.iter(|| consume_positions(black_box(grid.neighbours_diag_wrapping(black_box(pos)))))
        });
        group.bench_function(id("neighbours_radius_4"), |b| {
            b.iter(|| {
                consume_positions(black_box(
                    grid.neighbours_radius(black_box(pos), black_box(4.0)),
                ))
            })
        });
        group.bench_function(id("neighbours_radius_16"), |b| {
            b.iter(|| {
                consume_positions(black_box(
                    grid.neighbours_radius(black_box(pos), black_box(16.0)),
                ))
            })
        });
        group.bench_function(id("offset_positions"), |b| {
            b.iter(|| {
                consume_positions(black_box(
                    grid.offset_positions(black_box(pos), black_box(&Dir::ALL_VECTORS)),
                ))
            })
        });
        group.bench_function(id("offset_positions_wrapping"), |b| {
            b.iter(|| {
                consume_positions(black_box(
                    grid.offset_positions_wrapping(black_box(pos), black_box(&Dir::ALL_VECTORS)),
                ))
            })
        });
        group.bench_function(id("valid_dirs"), |b| {
            b.iter(|| {
                for dir in black_box(grid.valid_dirs(black_box(pos))) {
                    black_box(dir);
                }
            })
        });

        // Aggregate operations.
        group.bench_function(id("min_value"), |b| b.iter(|| black_box(grid.min_value())));
        group.bench_function(id("max_value"), |b| b.iter(|| black_box(grid.max_value())));
        group.bench_function(id("mean_value"), |b| {
            b.iter(|| black_box(grid.mean_value()))
        });
    }

    group.finish();
}

fn bench_grid_mut<G, F>(c: &mut Criterion, grid_name: &str, make_grid: F)
where
    G: GridMut<Item = u32>,
    F: Fn(UVec2) -> G,
{
    let mut group = c.benchmark_group(format!("GridMut/{grid_name}"));

    for &(width, height) in SIZES {
        let size = UVec2::new(width, height);
        let pos = UVec2::new(width / 2, height / 2);
        let row_y = height / 2;
        let col_x = width / 2;
        let id = |name: &str| BenchmarkId::new(name, format!("{width}x{height}"));

        // A fresh grid is made outside the timed section for every iteration.
        // This keeps construction/initialisation out of the mutation timings.
        group.bench_function(id("get_mut"), |b| {
            b.iter_batched(
                || make_grid(size),
                |mut grid| {
                    let value = grid.get_mut(black_box(pos));
                    black_box(*value);
                },
                BatchSize::SmallInput,
            )
        });
        group.bench_function(id("try_get_mut"), |b| {
            b.iter_batched(
                || make_grid(size),
                |mut grid| {
                    if let Some(value) = grid.try_get_mut(black_box(pos)) {
                        black_box(*value);
                    }
                },
                BatchSize::SmallInput,
            )
        });
        group.bench_function(id("set"), |b| {
            b.iter_batched(
                || make_grid(size),
                |mut grid| grid.set(black_box(123), black_box(pos)),
                BatchSize::SmallInput,
            )
        });
        group.bench_function(id("set_all"), |b| {
            b.iter_batched(
                || make_grid(size),
                |mut grid| grid.set_all(black_box(123)),
                BatchSize::SmallInput,
            )
        });
        group.bench_function(id("iter_mut"), |b| {
            b.iter_batched(
                || make_grid(size),
                |mut grid| {
                    for value in grid.iter_mut() {
                        *value = black_box(value.wrapping_add(1));
                    }
                },
                BatchSize::SmallInput,
            )
        });
        group.bench_function(id("row_mut"), |b| {
            b.iter_batched(
                || make_grid(size),
                |mut grid| {
                    for value in grid.row_mut(black_box(row_y)) {
                        *value = black_box(value.wrapping_add(1));
                    }
                },
                BatchSize::SmallInput,
            )
        });
        group.bench_function(id("rows_mut"), |b| {
            b.iter_batched(
                || make_grid(size),
                |mut grid| {
                    for row in grid.rows_mut() {
                        for value in row {
                            *value = black_box(value.wrapping_add(1));
                        }
                    }
                },
                BatchSize::SmallInput,
            )
        });
        group.bench_function(id("col_mut"), |b| {
            b.iter_batched(
                || make_grid(size),
                |mut grid| {
                    for value in grid.col_mut(black_box(col_x)) {
                        *value = black_box(value.wrapping_add(1));
                    }
                },
                BatchSize::SmallInput,
            )
        });
        group.bench_function(id("iter_with_pos_mut"), |b| {
            b.iter_batched(
                || make_grid(size),
                |mut grid| {
                    for (value, position) in grid.iter_with_pos_mut() {
                        *value = black_box(value.wrapping_add(position.x).wrapping_add(position.y));
                    }
                },
                BatchSize::SmallInput,
            )
        });
    }

    group.finish();
}

// ---------------------------------------------------------------------------
// Register your grid types here.
//
// Example, assuming:
//   struct FlatGrid { ... }
//   impl Grid2D for FlatGrid { ... }
//   impl GridMut for FlatGrid { ... }
//
// criterion_benchmark can call both suites for each type:
//
//   bench_grid(c, "FlatGrid", |size| FlatGrid::new_filled(size, 1));
//   bench_grid_mut(c, "FlatGrid", |size| FlatGrid::new_filled(size, 1));
//
// Add the equivalent two calls for every implementation you want to compare.
// Make sure each constructor produces identical dimensions and initial values.

// Use a few sizes to show both small-grid overhead and larger-grid throughput.
const SIZES: &[(u32, u32)] = &[(32, 32), (128, 128), (512, 512)];

fn criterion_benchmark(c: &mut Criterion) {
    // TODO: replace with your concrete grid types.
    //
    bench_grid(c, "YourGridA", |size| Grid::splat(size, 1));
    bench_grid_mut(c, "YourGridA", |size| Grid::splat(size, 1));

    bench_grid(c, "YourGridB", |size| ArrayGrid::new_filled(size, 1));
    bench_grid_mut(c, "YourGridB", |size| YourGridB::new_filled(size, 1));

    let _ = c; // Remove this line once you register at least one grid.
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
