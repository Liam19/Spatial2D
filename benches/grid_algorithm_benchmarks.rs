mod common;
use common::*;

fn bench_count_matches(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridAlgorithm/count_matches");

    for_each_grid!(bool, Random, |name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).count_matches(|v, _| *v))
        });
    });

    group.finish();
}

fn bench_count_matches_f(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridAlgorithm/count_matches_f");

    for_each_grid!(bool, Random, |name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).count_matches_f(|v, _| *v))
        });
    });

    group.finish();
}

criterion_group!(
    name = benches;
    config = Criterion::default()
        .sample_size(32)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(3));
    targets =
        bench_count_matches,
        bench_count_matches_f,
);
criterion_main!(benches);
