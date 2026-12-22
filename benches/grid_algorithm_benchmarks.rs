mod common;
use common::*;

fn bench_bfs(c: &mut Criterion) {
    let mut group = c.benchmark_group("GridAlgorithm/bfs");

    for_each_grid!(|name, dims, grid| {
        group.bench_function(BenchmarkId::new(name, &dims), |b| {
            b.iter(|| black_box(&grid).size())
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
        bench_bfs
);
criterion_main!(benches);
