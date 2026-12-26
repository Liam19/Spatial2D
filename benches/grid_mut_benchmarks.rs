mod common;

use common::*;

fn bench_as_slice_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/as_slice_mut");

    for_each_grid!(u32, Value(420), |name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            // Return a raw pointer: a `&mut` borrowed from the closure can't escape it
            b.iter(|| black_box(&mut grid).as_slice_mut().as_mut_ptr())
        });
    });

    group.finish();
}

fn bench_try_get_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/try_get_mut");

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
        let positions = points(&mut group, grid.size());

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| {
                let g = black_box(&mut grid);
                for &p in &positions {
                    g.set(p, p.x ^ p.y);
                }
            })
        });
    });

    group.finish();
}

fn bench_set_all(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/set_all");

    for_each_grid!(u32, Value(420), |name, dims, grid| {
        whole_grid(&mut group, &grid);

        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&mut grid).set_all(black_box(7)))
        });
    });

    group.finish();
}

fn bench_iter_mut(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridMut/iter_mut");

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

    for_each_grid!(u32, Value(420), |name, dims, grid| {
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

criterion_group!(
    name = benches;
    config = Criterion::default()
        .sample_size(SAMPLE_SIZE)
        .warm_up_time(Duration::from_secs(WARM_UP_TIME))
        .measurement_time(Duration::from_secs(MEASUREMENT_TIME));
    targets =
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
