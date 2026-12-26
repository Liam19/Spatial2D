// cargo bench --bench grid_algo_benchmarks

mod common;
use common::*;

fn bench_bfs(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridAlgo/bfs");

    for_each_grid!(bool, Random, |name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).count_matches(|v, _| *v))
        });
    });

    group.finish();

    // todo!()
}

criterion_group!(
    name = benches;
    config = Criterion::default()
        .sample_size(SAMPLE_SIZE)
        .warm_up_time(Duration::from_secs(WARM_UP_TIME))
        .measurement_time(Duration::from_secs(MEASUREMENT_TIME));
    targets =
        bench_bfs,
);

criterion_main!(benches);
