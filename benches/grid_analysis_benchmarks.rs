// cargo bench --bench grid_analysis_benchmarks

mod common;
use common::*;

fn bench_count_matches(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridAnalysis/count_matches");

    for_each_grid!(bool, Random, |name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).count_matches(|v, _| *v))
        });
    });

    group.finish();
}

fn bench_extract_matches(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridAnalysis/extract_matches");

    for_each_grid!(bool, Random, |name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).extract_matches(|v, _| *v))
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
);

criterion_main!(benches);
