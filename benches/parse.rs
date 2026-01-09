use geojson_fast::GeoJsonObject;

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn parse_feature_collection_benchmark(c: &mut Criterion) {
    let geojson_str = include_str!("../tests/fixtures/countries.geojson");

    c.bench_function("parse (countries.geojson)", |b| {
        b.iter(|| {
            let geojson: GeoJsonObject = serde_json::from_str(geojson_str).unwrap();
            black_box(geojson)
        })
    });
}

fn parse_geometry_collection_benchmark(c: &mut Criterion) {
    c.bench_function("parse (geometry_collection.geojson)", |b| {
        let geojson_str = include_str!("../tests/fixtures/geometry_collection.geojson");

        b.iter(|| {
            let geojson: GeoJsonObject = serde_json::from_str(geojson_str).unwrap();
            black_box(geojson)
        });
    });
}

criterion_group!(
    benches,
    parse_feature_collection_benchmark,
    parse_geometry_collection_benchmark
);
criterion_main!(benches);
