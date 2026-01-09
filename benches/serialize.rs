use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn serialize_feature_collection_benchmark(c: &mut Criterion) {
    let geojson_str = include_str!("../tests/fixtures/countries.geojson");

    c.bench_function(
        "serialize geojson_fast::GeoJsonObject (countries.geojson)",
        |b| {
            let geojson: geojson_fast::GeoJsonObject = serde_json::from_str(geojson_str).unwrap();

            b.iter(|| {
                let geojson_string = serde_json::to_string(&geojson).unwrap();
                // Sanity check that we serialized a long string of some kind.
                assert_eq!(geojson_string.len(), 256890);
                black_box(geojson_string);
            });
        },
    );
}

criterion_group!(benches, serialize_feature_collection_benchmark);
criterion_main!(benches);
