use geojson_fast::{
    FeatureCollection, GeoJsonObject, GeoJsonObjectValue, Geometry, GeometryCollection,
    MultiPolygon, Polygon,
};

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn parse_feature_collection_benchmark(c: &mut Criterion) {
    let geojson_str = include_str!("../tests/fixtures/countries.geojson");
    c.bench_function(
        "parse struct with known Geometry type (countries.geojson)",
        |b| {
            b.iter(|| {
                let feature_collection =
                    FeatureCollection::<MultiPolygon>::from_str(geojson_str).unwrap();
                // assert_eq!(feature_collection.features.len(), 180);
                assert_eq!(feature_collection.features.len(), 30);
                black_box(feature_collection);
            })
        },
    );
    c.bench_function("parse struct (countries.geojson)", |b| {
        b.iter(|| {
            let feature_collection: FeatureCollection =
                FeatureCollection::from_str(geojson_str).unwrap();
            // assert_eq!(feature_collection.features.len(), 180);
            assert_eq!(feature_collection.features.len(), 30);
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
            // assert_eq!(feature_collection.features.len(), 180);
            assert_eq!(feature_collection.features.len(), 30);
            black_box(feature_collection);
        })
    });

    c.bench_function(
        "parse baseline enum/struct (geojson crate) (countries.geojson)",
        |b| {
            b.iter(|| {
                // Since the geojson crate deserializes to a json::Value in either case,
                // there's no appreciable difference between deserializing to a struct or enum
                let geojson_object: geojson::GeoJson = geojson_str.parse().unwrap();
                let geojson::GeoJson::FeatureCollection(feature_collection) = geojson_object else {
                    panic!("expected FeatureCollection");
                };
                // assert_eq!(feature_collection.features.len(), 180);
                assert_eq!(feature_collection.features.len(), 30);
                black_box(feature_collection);
            })
        },
    );
}

fn parse_geometry_collection_benchmark(c: &mut Criterion) {
    let geojson_str = include_str!("../tests/fixtures/geometry_collection.geojson");
    c.bench_function(
        "parse geometry_collection.geojson as geojson::GeometryCollection",
        |b| {
            b.iter(|| {
                let geometry: geojson::Geometry = geojson_str.parse().unwrap();
                let geojson::Value::GeometryCollection(geometry_collection) = geometry.value else {
                    panic!("expected GeometryCollection");
                };

                assert_eq!(geometry_collection.len(), 32);
            });
        },
    );
    c.bench_function("parse geometry_collection.geojson as Object", |b| {
        b.iter(|| {
            let geojson: GeoJsonObject = geojson_str.parse().unwrap();
            let GeoJsonObjectValue::GeometryCollection(geometry_collection) = geojson.value()
            else {
                panic!("expected GeometryCollection");
            };
            assert_eq!(geometry_collection.geometries().len(), 32);
        });
    });
    c.bench_function("parse geometry_collection.geojson as Geometry", |b| {
        b.iter(|| {
            let geometry: Geometry = geojson_str.parse().unwrap();
            let Geometry::GeometryCollection(geometry_collection) = geometry else {
                panic!("expected GeometryCollection");
            };
            assert_eq!(geometry_collection.geometries().len(), 32);
        });
    });
    c.bench_function(
        "parse geometry_collection.geojson as GeometryCollection",
        |b| {
            b.iter(|| {
                let geometry_collection: GeometryCollection = geojson_str.parse().unwrap();
                assert_eq!(geometry_collection.geometries().len(), 32);
            });
        },
    );
}

fn parse_multi_polygon_benchmark(c: &mut Criterion) {
    let geojson_str = include_str!("../tests/fixtures/argentina.geojson");
    c.bench_function("parse argentina.geojson as geojson::MultiPolygon", |b| {
        b.iter(|| {
            let geometry: geojson::Geometry = geojson_str.parse().unwrap();
            let geojson::Value::MultiPolygon(multi_polygon) = geometry.value else {
                panic!("expected MultiPolygon");
            };

            assert_eq!(multi_polygon.len(), 2);
        });
    });
    c.bench_function("parse argentina.geojson as Object", |b| {
        b.iter(|| {
            let geojson: GeoJsonObject = geojson_str.parse().unwrap();
            let GeoJsonObjectValue::MultiPolygon(multi_polygon) = geojson.value() else {
                panic!("expected MultiPolygon");
            };
            assert_eq!(multi_polygon.coordinates().len(), 2);
        });
    });
    c.bench_function("parse argentina.geojson as Geometry", |b| {
        b.iter(|| {
            let geometry: Geometry = geojson_str.parse().unwrap();
            let Geometry::MultiPolygon(multi_polygon) = geometry else {
                panic!("expected MultiPolygon");
            };
            assert_eq!(multi_polygon.coordinates().len(), 2);
        });
    });
    c.bench_function("parse argentina.geojson as MultiPolygon", |b| {
        b.iter(|| {
            let multi_polygon: MultiPolygon = geojson_str.parse().unwrap();
            assert_eq!(multi_polygon.coordinates().len(), 2);
        });
    });
}

criterion_group!(
    benches,
    parse_feature_collection_benchmark,
    parse_geometry_collection_benchmark,
    parse_multi_polygon_benchmark,
);
criterion_main!(benches);
