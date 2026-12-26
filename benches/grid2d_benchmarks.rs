//! Benchmarks for every method of `Grid2D`, compared across implementors.
//!
//! One `bench_*` function per trait method. Each body is expanded once per grid type by
//! `for_each_grid!`, so adding a new implementor is a single block in that macro.
//!
//! Results appear as `Grid2D/<method>/<type>/<size>`:
//!   cargo bench --bench grid2d_benchmarks                       # everything
//!   cargo bench --bench grid2d_benchmarks -- "Grid2D/get/"      # one method
//!   cargo bench --bench grid2d_benchmarks -- "/ArrayGrid/"      # one type

// ===========================================================================
// Grid2D: required methods
// ===========================================================================

mod common;
use common::*;

fn bench_size(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/size");

    for_each_grid!(u32, Value(420), |name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).size())
        });
    });

    group.finish();
}

fn bench_as_slice(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/as_slice");

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).element_count())
        });
    });

    group.finish();
}

fn bench_is_in_bounds(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/is_in_bounds");

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

        for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).max_value())
        });
    });

    group.finish();
}

fn bench_min_value(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/min_value");

    for_each_grid!(u32, Value(420), |name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).min_value())
        });
    });

    group.finish();
}

fn bench_mean_value(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grid2D/mean_value");

    for_each_grid!(u32, Value(420), |name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).mean_value())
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
        .sample_size(SAMPLE_SIZE)
        .warm_up_time(Duration::from_secs(WARM_UP_TIME))
        .measurement_time(Duration::from_secs(MEASUREMENT_TIME));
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
);
criterion_main!(benches);
