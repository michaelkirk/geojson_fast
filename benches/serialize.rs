use criterion::{Criterion, criterion_group, criterion_main};
use geojson_fast::{FeatureCollection, GeoJsonObject, Geometry, GeometryCollection, MultiPolygon};
use std::hint::black_box;

fn serialize_feature_collection_benchmark(c: &mut Criterion) {
    let geojson_str_1 = include_str!("../tests/fixtures/countries.geojson");
    let geojson_str_2 = include_str!("../tests/fixtures/states.geojson");
    let mut c = c.benchmark_group("serialize FeatureCollection countries.geojson");

    c.bench_function("baseline (geojson crate)", |b| {
        let feature_collection_1: geojson::FeatureCollection = geojson_str_1.parse().unwrap();
        let feature_collection_2: geojson::FeatureCollection = geojson_str_2.parse().unwrap();
        b.iter(|| {
            let s1 = serde_json::to_string(&feature_collection_1).unwrap();
            let s2 = serde_json::to_string(&feature_collection_2).unwrap();
            black_box((s1, s2));
        })
    });

    c.bench_function("FeatureCollection struct", |b| {
        let feature_collection_1: FeatureCollection = geojson_str_1.parse().unwrap();
        let feature_collection_2: FeatureCollection = geojson_str_2.parse().unwrap();
        b.iter(|| {
            let s1 = serde_json::to_string(&feature_collection_1).unwrap();
            let s2 = serde_json::to_string(&feature_collection_2).unwrap();
            black_box((s1, s2));
        })
    });

    c.bench_function("GeoJsonObject enum", |b| {
        let geojson_object_enum_1: GeoJsonObject = geojson_str_1.parse().unwrap();
        let geojson_object_enum_2: GeoJsonObject = geojson_str_2.parse().unwrap();
        b.iter(|| {
            let s1 = serde_json::to_string(&geojson_object_enum_1).unwrap();
            let s2 = serde_json::to_string(&geojson_object_enum_2).unwrap();
            black_box((s1, s2));
        })
    });

    c.finish();
}

fn serialize_geometry_collection_benchmark(c: &mut Criterion) {
    let geojson_str = include_str!("../tests/fixtures/geometry_collection.geojson");
    let mut c = c.benchmark_group("serialize geometry_collection.geojson");

    c.bench_function("baseline (geojson crate)", |b| {
        let geojson_geom: geojson::Geometry = geojson_str.parse().unwrap();
        b.iter(|| {
            let s = serde_json::to_string(&geojson_geom).unwrap();
            black_box(s);
        });
    });

    c.bench_function("GeoJsonObject enum", |b| {
        let geojson_object_enum: GeoJsonObject = geojson_str.parse().unwrap();
        b.iter(|| {
            let s = serde_json::to_string(&geojson_object_enum).unwrap();
            black_box(s);
        });
    });

    c.bench_function("Geometry enum", |b| {
        let geometry_enum: Geometry = geojson_str.parse().unwrap();
        b.iter(|| {
            let s = serde_json::to_string(&geometry_enum).unwrap();
            black_box(s);
        });
    });

    c.bench_function("GeometryCollection", |b| {
        let geometry_collection: GeometryCollection = geojson_str.parse().unwrap();
        b.iter(|| {
            let s = serde_json::to_string(&geometry_collection).unwrap();
            black_box(s);
        });
    });

    c.finish();
}

fn serialize_multi_polygon_benchmark(c: &mut Criterion) {
    let geojson_str = include_str!("../tests/fixtures/argentina.geojson");
    let mut c = c.benchmark_group("serialize argentina.geojson MultiPolygon");

    c.bench_function("baseline (geojson crate)", |b| {
        let geojson_geom: geojson::Geometry = geojson_str.parse().unwrap();
        b.iter(|| {
            let s = serde_json::to_string(&geojson_geom).unwrap();
            black_box(s);
        });
    });

    c.bench_function("GeoJsonObject enum", |b| {
        let geojson_object_enum: GeoJsonObject = geojson_str.parse().unwrap();
        b.iter(|| {
            let s = serde_json::to_string(&geojson_object_enum).unwrap();
            black_box(s);
        });
    });

    c.bench_function("Geometry enum", |b| {
        let geometry_enum: Geometry = geojson_str.parse().unwrap();
        b.iter(|| {
            let s = serde_json::to_string(&geometry_enum).unwrap();
            black_box(s);
        });
    });

    c.bench_function("MultiPolygon", |b| {
        let multi_polygon: MultiPolygon = geojson_str.parse().unwrap();
        b.iter(|| {
            let s = serde_json::to_string(&multi_polygon).unwrap();
            black_box(s);
        });
    });

    c.finish();
}

criterion_group!(
    benches,
    serialize_feature_collection_benchmark,
    serialize_geometry_collection_benchmark,
    serialize_multi_polygon_benchmark,
);
criterion_main!(benches);
