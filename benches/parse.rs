use geojson_fast::{
    FeatureCollection, GeoJsonObject, GeoJsonObjectValue, Geometry, GeometryCollection,
};

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn parse_feature_collection_benchmark(c: &mut Criterion) {
    let geojson_str = include_str!("../tests/fixtures/countries.geojson");

    c.bench_function("parse struct (countries.geojson)", |b| {
        b.iter(|| {
            let feature_collection: FeatureCollection = geojson_str.parse().unwrap();
            assert_eq!(feature_collection.features.len(), 180);
            black_box(feature_collection);
        })
    });
    c.bench_function("parse enum (countries.geojson)", |b| {
        b.iter(|| {
            let geojson: GeoJsonObject = geojson_str.parse().unwrap();
            let GeoJsonObjectValue::FeatureCollection(feature_collection) = geojson.value() else {
                panic!("expected FeatureCollection");
            };
            // let feature_collection: FeatureCollection = geojson_str.parse().unwrap();
            assert_eq!(feature_collection.features.len(), 180);
            black_box(feature_collection);
        })
    });

    c.bench_function(
        "parse baseline enum (geojson crate) (countries.geojson)",
        |b| {
            b.iter(|| {
                let geojson_object: geojson::GeoJson = geojson_str.parse().unwrap();
                let geojson::GeoJson::FeatureCollection(feature_collection) = geojson_object else {
                    panic!("expected FeatureCollection");
                };
                assert_eq!(feature_collection.features.len(), 180);
                black_box(feature_collection);
            })
        },
    );

    c.bench_function(
        "parse baseline struct (geojson crate) (countries.geojson)",
        |b| {
            b.iter(|| {
                let feature_collection: geojson::FeatureCollection = geojson_str.parse().unwrap();
                assert_eq!(feature_collection.features.len(), 180);
                black_box(feature_collection);
            })
        },
    );
}

fn parse_geometry_collection_benchmark(c: &mut Criterion) {
    c.bench_function("parse geometry_collection.geojson as Object", |b| {
        let geojson_str = include_str!("../tests/fixtures/geometry_collection.geojson");

        b.iter(|| {
            let geojson: GeoJsonObject = geojson_str.parse().unwrap();
            let GeoJsonObjectValue::GeometryCollection(geometry_collection) = geojson.value()
            else {
                panic!("expected GeometryCollection");
            };
            assert_eq!(geometry_collection.geometries().len(), 123);
        });
    });
    c.bench_function("parse geometry_collection.geojson as Geometry", |b| {
        let geojson_str = include_str!("../tests/fixtures/geometry_collection.geojson");

        b.iter(|| {
            let geometry: Geometry = geojson_str.parse().unwrap();
            let Geometry::GeometryCollection(geometry_collection) = geometry else {
                panic!("expected GeometryCollection");
            };
            assert_eq!(geometry_collection.geometries().len(), 123);
        });
    });
    c.bench_function(
        "parse geometry_collection.geojson as GeometryCollection",
        |b| {
            let geojson_str = include_str!("../tests/fixtures/geometry_collection.geojson");

            b.iter(|| {
                let geometry_collection: GeometryCollection = geojson_str.parse().unwrap();
                assert_eq!(geometry_collection.geometries().len(), 123);
            });
        },
    );
}

criterion_group!(
    benches,
    parse_feature_collection_benchmark,
    parse_geometry_collection_benchmark
);
criterion_main!(benches);
