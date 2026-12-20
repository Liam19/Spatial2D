//! Benchmarks for the `Grid` trait and its implementors.
//!
//! cargo bench --bench grid_benchmarks                          # everything (slow)
//! cargo bench --bench grid_benchmarks -- iteration             # one group
//! cargo bench --bench grid_benchmarks -- "iteration/for_each_with_pos"
//! cargo bench --bench grid_benchmarks -- --save-baseline before
//! cargo bench --bench grid_benchmarks -- --baseline before

#![allow(missing_docs, reason = "benchmarks")]

use std::hint::black_box;
use std::ops::ControlFlow;

use criterion::measurement::WallTime;
use criterion::{
    BenchmarkGroup, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main,
};

// If your names differ, this `use` is the only place to change
// (e.g. `Matrix as Grid, Grid as Grid2D, GridMut as GridMut`).
use spatial2d::*;

type Group<'a> = BenchmarkGroup<'a, WallTime>;

const SMALL: u32 = 32; // 1,024 cells. Must match the ArrayGrid dimensions below.
const LARGE: u32 = 1024; // ~1M cells (4 MiB of u32), bigger than most L2 caches

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

/// Cheap deterministic scramble. Values are in 0..1000, so `u32::MAX` never occurs
/// (used as the "not found" target in the search benches) and `% 2` matches ~50%.
#[inline(always)]
fn cell_value(x: u32, y: u32) -> u32 {
    (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)).wrapping_mul(2_654_435_761) % 1000
}

fn dyn_grid(side: u32) -> Grid<u32> {
    Grid::from_fn(UVec2::splat(side), |p| cell_value(p.x, p.y))
}

fn array_grid() -> ArrayGrid<u32, 32, 32> {
    ArrayGrid::from_fn(|p| cell_value(p.x, p.y))
}

fn random_positions(size: UVec2, count: usize) -> Vec<UVec2> {
    let mut state = 0x9E37_79B9_u32; // xorshift32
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

#[inline(always)]
fn mix(acc: u32, v: u32, pos: UVec2) -> u32 {
    acc.wrapping_add(v ^ pos.x ^ pos.y)
}

#[inline(always)]
fn sum(acc: u32, v: u32) -> u32 {
    acc.wrapping_add(v)
}

fn elements<G: Grid2D>(grid: &G) -> u64 {
    grid.as_slice().len() as u64
}

/// Runs `$bench(group, label, &grid)` for every read-only implementor.
macro_rules! read_group {
    ($c:expr, $name:literal, $bench:ident) => {{
        let mut group = $c.benchmark_group($name);
        let small = dyn_grid(SMALL);
        let small_array = array_grid();
        let large = dyn_grid(LARGE);
        let view = GridView::new(large.as_slice(), large.size());

        $bench(&mut group, "vec 32x32", &small);
        $bench(&mut group, "array 32x32", &small_array);
        $bench(&mut group, "vec 1024x1024", &large);
        $bench(&mut group, "view 1024x1024", &view);
        group.finish();
    }};
}

// ---------------------------------------------------------------------------
// Construction
// ---------------------------------------------------------------------------

fn bench_construction(c: &mut Criterion) {
    let mut group = c.benchmark_group("construction");

    for side in [SMALL, LARGE] {
        let size = UVec2::splat(side);
        group.throughput(Throughput::Elements((side * side) as u64));

        group.bench_with_input(BenchmarkId::new("Grid::splat", side), &size, |b, &size| {
            b.iter(|| Grid::splat(black_box(size), black_box(42u32)))
        });

        let grid = dyn_grid(side);
        group.bench_with_input(BenchmarkId::new("Grid::clone", side), &grid, |b, g| {
            b.iter(|| black_box(g).clone())
        });
    }

    group.throughput(Throughput::Elements((SMALL * SMALL) as u64));
    group.bench_function(BenchmarkId::new("ArrayGrid::from_fn", SMALL), |b| {
        b.iter(array_grid)
    });
    let array = array_grid();
    group.bench_function(BenchmarkId::new("ArrayGrid::clone", SMALL), |b| {
        b.iter(|| black_box(&array).clone())
    });

    group.finish();
}

// ---------------------------------------------------------------------------
// Random access
// ---------------------------------------------------------------------------

fn access_benches<G: Grid2D<Item = u32>>(group: &mut Group<'_>, label: &str, grid: &G) {
    let positions = random_positions(grid.size(), 4096);
    group.throughput(Throughput::Elements(positions.len() as u64));

    group.bench_function(BenchmarkId::new("get (checked)", label), |b| {
        b.iter(|| {
            let g = black_box(grid);
            positions.iter().fold(0u32, |acc, &p| sum(acc, *g.get(p)))
        })
    });

    group.bench_function(BenchmarkId::new("try_get", label), |b| {
        b.iter(|| {
            let g = black_box(grid);
            positions
                .iter()
                .fold(0u32, |acc, &p| sum(acc, g.try_get(p).copied().unwrap_or(0)))
        })
    });
}

fn bench_access(c: &mut Criterion) {
    read_group!(c, "access", access_benches);
}

// ---------------------------------------------------------------------------
// Iteration: every way of visiting (value, position), all folded into a checksum
// so nothing is black_box'd per element
// ---------------------------------------------------------------------------

fn iteration_benches<G: Grid2D<Item = u32>>(group: &mut Group<'_>, label: &str, grid: &G) {
    group.throughput(Throughput::Elements(elements(grid)));

    // Floor: no positions at all
    group.bench_with_input(BenchmarkId::new("iter (no pos)", label), grid, |b, g| {
        b.iter(|| black_box(g).iter().fold(0u32, |acc, &v| sum(acc, v)))
    });

    // The old approach: position derived from the index with div and mod
    group.bench_with_input(BenchmarkId::new("div_mod baseline", label), grid, |b, g| {
        b.iter(|| {
            let g = black_box(g);
            let w = g.size().x;
            let mut acc = 0u32;
            for (i, &v) in g.as_slice().iter().enumerate() {
                let i = i as u32;
                acc = mix(acc, v, UVec2::new(i % w, i / w));
            }
            acc
        })
    });

    group.bench_with_input(
        BenchmarkId::new("iter_with_pos / for", label),
        grid,
        |b, g| {
            b.iter(|| {
                let mut acc = 0u32;
                for (&v, pos) in black_box(g).iter_with_pos() {
                    acc = mix(acc, v, pos);
                }
                acc
            })
        },
    );

    group.bench_with_input(
        BenchmarkId::new("iter_with_pos / for_each", label),
        grid,
        |b, g| {
            b.iter(|| {
                let mut acc = 0u32;
                black_box(g)
                    .iter_with_pos()
                    .for_each(|(&v, pos)| acc = mix(acc, v, pos));
                acc
            })
        },
    );

    group.bench_with_input(
        BenchmarkId::new("iter_with_pos / fold", label),
        grid,
        |b, g| {
            b.iter(|| {
                black_box(g)
                    .iter_with_pos()
                    .fold(0u32, |acc, (&v, pos)| mix(acc, v, pos))
            })
        },
    );

    group.bench_with_input(
        BenchmarkId::new("for_each_with_pos", label),
        grid,
        |b, g| {
            b.iter(|| {
                let mut acc = 0u32;
                black_box(g).for_each_with_pos(|&v, pos| acc = mix(acc, v, pos));
                acc
            })
        },
    );

    group.bench_with_input(
        BenchmarkId::new("try_for_each_with_pos", label),
        grid,
        |b, g| {
            b.iter(|| {
                let mut acc = 0u32;
                let _ = black_box(g).try_for_each_with_pos(|&v, pos| {
                    acc = mix(acc, v, pos);
                    ControlFlow::<()>::Continue(())
                });
                acc
            })
        },
    );

    // Hand-written nested loops: the ceiling
    group.bench_with_input(
        BenchmarkId::new("rows() nested loops", label),
        grid,
        |b, g| {
            b.iter(|| {
                let mut acc = 0u32;
                for (y, row) in black_box(g).rows().enumerate() {
                    for (x, &v) in row.iter().enumerate() {
                        acc = mix(acc, v, UVec2::new(x as u32, y as u32));
                    }
                }
                acc
            })
        },
    );

    // Early exit, worst case: the target is absent so every cell is visited
    group.bench_with_input(
        BenchmarkId::new("search / iterator find", label),
        grid,
        |b, g| {
            b.iter(|| {
                let target = black_box(u32::MAX);
                black_box(g)
                    .iter_with_pos()
                    .find(|&(&v, _)| v == target)
                    .map(|(_, p)| p)
            })
        },
    );

    group.bench_with_input(
        BenchmarkId::new("search / try_for_each_with_pos", label),
        grid,
        |b, g| {
            b.iter(|| {
                let target = black_box(u32::MAX);
                match black_box(g).try_for_each_with_pos(|&v, pos| {
                    if v == target {
                        ControlFlow::Break(pos)
                    } else {
                        ControlFlow::Continue(())
                    }
                }) {
                    ControlFlow::Break(pos) => Some(pos),
                    ControlFlow::Continue(()) => None,
                }
            })
        },
    );
}

fn bench_iteration(c: &mut Criterion) {
    read_group!(c, "iteration", iteration_benches);
}

// ---------------------------------------------------------------------------
// Neighbours: lazy iteration vs collecting into a Vec (the old allocating behaviour)
// ---------------------------------------------------------------------------

fn neighbour_benches<G: Grid2D<Item = u32>>(group: &mut Group<'_>, label: &str, grid: &G) {
    let size = grid.size();
    let orthogonal: &[IVec2] = &Dir::ALL_VECTORS_ORTH;
    let all: &[IVec2] = &Dir::ALL_VECTORS;

    for (spot, pos) in [("centre", size / 2), ("corner", UVec2::ZERO)] {
        for (kind, offsets) in [("orthogonal", orthogonal), ("all8", all)] {
            group.bench_with_input(
                BenchmarkId::new(format!("offset_positions/{kind}/{spot}/lazy"), label),
                grid,
                |b, g| {
                    b.iter(|| {
                        let mut acc = 0u32;
                        for n in black_box(g).offset_positions(black_box(pos), offsets) {
                            acc = acc.wrapping_add(n.x ^ n.y);
                        }
                        acc
                    })
                },
            );

            group.bench_with_input(
                BenchmarkId::new(format!("offset_positions/{kind}/{spot}/collected"), label),
                grid,
                |b, g| {
                    b.iter(|| {
                        let v: Vec<UVec2> = black_box(g)
                            .offset_positions(black_box(pos), offsets)
                            .collect();
                        v.iter().fold(0u32, |acc, n| acc.wrapping_add(n.x ^ n.y))
                    })
                },
            );
        }
    }

    for radius in [1.0f32, 2.0, 4.0] {
        group.bench_with_input(
            BenchmarkId::new(format!("neighbours_radius/{radius}"), label),
            grid,
            |b, g| {
                b.iter(|| {
                    let mut acc = 0u32;
                    for n in black_box(g).neighbours_radius(black_box(size / 2), radius) {
                        acc = acc.wrapping_add(n.x ^ n.y);
                    }
                    acc
                })
            },
        );
    }
}

fn bench_neighbours(c: &mut Criterion) {
    read_group!(c, "neighbours", neighbour_benches);
}

// ---------------------------------------------------------------------------
// Analysis and extraction
// ---------------------------------------------------------------------------

fn analysis_benches<G: Grid2D<Item = u32>>(group: &mut Group<'_>, label: &str, grid: &G) {
    group.throughput(Throughput::Elements(elements(grid)));

    group.bench_with_input(BenchmarkId::new("max_by", label), grid, |b, g| {
        b.iter(|| black_box(g).max_by(|a, b| a.cmp(b)).map(|(_, p)| p))
    });

    group.bench_with_input(BenchmarkId::new("mean_value", label), grid, |b, g| {
        b.iter(|| black_box(g).mean_value())
    });

    group.bench_with_input(
        BenchmarkId::new("count_matches (50%)", label),
        grid,
        |b, g| b.iter(|| black_box(g).count_matches(|&v, _| v % 2 == 0)),
    );

    group.bench_with_input(
        BenchmarkId::new("extract_values / count (50%)", label),
        grid,
        |b, g| b.iter(|| black_box(g).extract_values(|&v| v % 2 == 0).count()),
    );

    group.bench_with_input(
        BenchmarkId::new("extract_values / collect (50%)", label),
        grid,
        |b, g| {
            b.iter(|| {
                black_box(g)
                    .extract_values(|&v| v % 2 == 0)
                    .collect::<Vec<_>>()
            })
        },
    );

    group.bench_with_input(
        BenchmarkId::new("extract_positions / collect (10%)", label),
        grid,
        |b, g| {
            b.iter(|| {
                black_box(g)
                    .extract_positions(|&v, _| v % 10 == 0)
                    .collect::<Vec<UVec2>>()
            })
        },
    );
}

fn bench_analysis(c: &mut Criterion) {
    read_group!(c, "analysis", analysis_benches);
}

// ---------------------------------------------------------------------------
// Rows and columns (read-only): rows are contiguous, columns are strided
// ---------------------------------------------------------------------------

fn rows_cols_benches<G: Grid2D<Item = u32>>(group: &mut Group<'_>, label: &str, grid: &G) {
    group.throughput(Throughput::Elements(elements(grid)));

    group.bench_with_input(BenchmarkId::new("rows (all)", label), grid, |b, g| {
        b.iter(|| {
            black_box(g)
                .rows()
                .fold(0u32, |acc, row| row.iter().fold(acc, |a, &v| sum(a, v)))
        })
    });

    group.bench_with_input(
        BenchmarkId::new("cols (all, strided)", label),
        grid,
        |b, g| {
            b.iter(|| {
                black_box(g)
                    .cols()
                    .fold(0u32, |acc, col| col.fold(acc, |a, &v| sum(a, v)))
            })
        },
    );

    // One row vs one column: throughput is per line, not per grid
    let size = grid.size();
    group.throughput(Throughput::Elements(size.y as u64));

    group.bench_with_input(BenchmarkId::new("col (single)", label), grid, |b, g| {
        b.iter(|| {
            let x = black_box(g.size().x / 2);
            g.col(x).fold(0u32, |acc, &v| sum(acc, v))
        })
    });

    group.throughput(Throughput::Elements(size.x as u64));

    group.bench_with_input(BenchmarkId::new("row (single)", label), grid, |b, g| {
        b.iter(|| {
            let y = black_box(g.size().y / 2);
            g.row(y).iter().fold(0u32, |acc, &v| sum(acc, v))
        })
    });
}

fn bench_rows_and_cols(c: &mut Criterion) {
    read_group!(c, "rows_and_cols", rows_cols_benches);
}

// ---------------------------------------------------------------------------
// Mutation (owning implementors only; a GridView is read-only)
// ---------------------------------------------------------------------------

fn mutation_benches<G>(group: &mut Group<'_>, label: &str, grid: &G)
where
    G: GridMut<Item = u32> + Clone,
{
    group.throughput(Throughput::Elements(elements(grid)));
    let mut g = grid.clone();

    group.bench_function(BenchmarkId::new("set_all", label), |b| {
        b.iter(|| black_box(&mut g).set_all(black_box(7)))
    });

    group.bench_function(BenchmarkId::new("iter_mut", label), |b| {
        b.iter(|| {
            for v in black_box(&mut g).iter_mut() {
                *v = v.wrapping_add(1);
            }
        })
    });

    group.bench_function(BenchmarkId::new("iter_with_pos_mut", label), |b| {
        b.iter(|| {
            for (v, pos) in black_box(&mut g).iter_with_pos_mut() {
                *v = pos.x ^ pos.y;
            }
        })
    });

    // group.bench_function(BenchmarkId::new("for_each_with_pos_mut", label), |b| {
    //     b.iter(|| black_box(&mut g).for_each_with_pos_mut(|v, pos| *v = pos.x ^ pos.y))
    // });

    group.bench_function(BenchmarkId::new("rows_mut + fill", label), |b| {
        b.iter(|| {
            for (y, row) in black_box(&mut g).rows_mut().enumerate() {
                row.fill(y as u32);
            }
        })
    });

    // group.bench_function(BenchmarkId::new("cols_mut (all, strided)", label), |b| {
    //     b.iter(|| {
    //         for col in black_box(&mut g).cols_mut() {
    //             for v in col {
    //                 *v = v.wrapping_add(1);
    //             }
    //         }
    //     })
    // });
}

fn bench_mutation(c: &mut Criterion) {
    let mut group = c.benchmark_group("mutation");

    mutation_benches(&mut group, "vec 32x32", &dyn_grid(SMALL));
    mutation_benches(&mut group, "array 32x32", &array_grid());
    mutation_benches(&mut group, "vec 1024x1024", &dyn_grid(LARGE));

    group.finish();
}

// ---------------------------------------------------------------------------
// A* (same scenarios as matrix_benchmarks.rs)
// ---------------------------------------------------------------------------

// - - - - - - - - - - - - - - - -
// - - - # # # # - - # # # # - - -
// ... two blocks separated by a gap, with the left column blocked half-way
fn a_star_test_grid(size: u32) -> Grid<f32> {
    let mut grid = Grid::splat(UVec2::splat(size), 1.0);
    let half = size / 2;
    let gap = size / 8;
    let x_range_1 = (gap + 1)..(half - (gap - 1));
    let x_range_2 = (half + (gap - 1))..(size - (gap + 1));
    let y_range = (gap + 1)..(size - (gap + 1));

    for (v, pos) in grid.iter_with_pos_mut() {
        if (x_range_1.contains(&pos.x) || x_range_2.contains(&pos.x)) && y_range.contains(&pos.y) {
            *v = 0.0;
        }
    }

    for x in 0..(gap + 1) {
        grid.set(0.0, UVec2::new(x, half));
    }

    grid
}

fn bench_a_star(c: &mut Criterion) {
    let cases = [
        ("16x16", 16, UVec2::new(2, 2), UVec2::new(13, 14), None),
        ("100x100", 100, UVec2::new(5, 5), UVec2::new(92, 95), None),
        (
            "1000x1000",
            1000,
            UVec2::new(50, 50),
            UVec2::new(920, 950),
            Some(10_000_000u32),
        ),
    ];
    let move_speed = |_from: UVec2, _to: UVec2, v: &f32| *v;

    let mut group = c.benchmark_group("a_star");
    group.sample_size(10);

    for (label, size, start, target, depth) in cases {
        let grid = a_star_test_grid(size);

        for (mode, diag) in [("orthogonal", None), ("diagonal", Some(1.0f32))] {
            group.bench_function(BenchmarkId::new(mode, label), |b| {
                b.iter(|| {
                    black_box(&grid).a_star_search(start, target, move_speed, 0.1, depth, diag)
                })
            });
        }
    }

    group.finish();
}

criterion_group!(
    name = benches;
    config = Criterion::default().sample_size(32);
    targets =
        bench_construction,
        bench_access,
        bench_iteration,
        bench_neighbours,
        bench_analysis,
        bench_rows_and_cols,
        bench_mutation,
        bench_a_star
);
criterion_main!(benches);
