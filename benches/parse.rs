use geojson_fast::{
    FeatureCollection, GeoJsonObject, GeoJsonObjectValue, Geometry, GeometryCollection,
    MultiPolygon,
};

use criterion::{Criterion, criterion_group, criterion_main};

fn parse_feature_collection_benchmark(c: &mut Criterion) {
    let geojson_str_1 = include_str!("../tests/fixtures/countries.geojson");
    let geojson_str_2 = include_str!("../tests/fixtures/states.geojson");
    let mut c = c.benchmark_group("parse FeatureCollection countries.geojson");
    c.bench_function("baseline (geojson crate)", |b| {
        b.iter(|| {
            // Since the geojson crate deserializes to a json::Value in either case,
            // there's no appreciable difference between deserializing to a struct or enum
            let feature_collection: geojson::FeatureCollection = geojson_str_1.parse().unwrap();
            assert_eq!(feature_collection.features.len(), 180);

            let feature_collection: geojson::FeatureCollection = geojson_str_2.parse().unwrap();
            assert_eq!(feature_collection.features.len(), 49);
        })
    });
    c.bench_function("FeatureCollection struct", |b| {
        b.iter(|| {
            let feature_collection: FeatureCollection = geojson_str_1.parse().unwrap();
            assert_eq!(feature_collection.features.len(), 180);

            let feature_collection: FeatureCollection = geojson_str_2.parse().unwrap();
            assert_eq!(feature_collection.features.len(), 49);
        })
    });
    c.bench_function("GeoJSONObject enum", |b| {
        b.iter(|| {
            let geojson: GeoJsonObject = geojson_str_1.parse().unwrap();
            let GeoJsonObjectValue::FeatureCollection(feature_collection) = geojson.value() else {
                panic!("expected FeatureCollection");
            };
            assert_eq!(feature_collection.features.len(), 180);
            let geojson: GeoJsonObject = geojson_str_2.parse().unwrap();
            let GeoJsonObjectValue::FeatureCollection(feature_collection) = geojson.value() else {
                panic!("expected FeatureCollection");
            };
            assert_eq!(feature_collection.features.len(), 49);
        })
    });
}

fn parse_geometry_collection_benchmark(c: &mut Criterion) {
    let geojson_str = include_str!("../tests/fixtures/geometry_collection.geojson");
    let mut c = c.benchmark_group("parse geometry_collection.geojson");
    c.bench_function("baseline (geojson crate)", |b| {
        b.iter(|| {
            let geometry: geojson::Geometry = geojson_str.parse().unwrap();
            let geojson::Value::GeometryCollection(geometry_collection) = geometry.value else {
                panic!("expected GeometryCollection");
            };

            assert_eq!(geometry_collection.len(), 32);
        });
    });
    c.bench_function("GeoJSONObject enum", |b| {
        b.iter(|| {
            let geojson: GeoJsonObject = geojson_str.parse().unwrap();
            let GeoJsonObjectValue::GeometryCollection(geometry_collection) = geojson.value()
            else {
                panic!("expected GeometryCollection");
            };
            assert_eq!(geometry_collection.geometries().len(), 32);
        });
    });
    c.bench_function("Geometry enum", |b| {
        b.iter(|| {
            let geometry: Geometry = geojson_str.parse().unwrap();
            let Geometry::GeometryCollection(geometry_collection) = geometry else {
                panic!("expected GeometryCollection");
            };
            assert_eq!(geometry_collection.geometries().len(), 32);
        });
    });
    c.bench_function("GeometryCollection", |b| {
        b.iter(|| {
            let geometry_collection: GeometryCollection = geojson_str.parse().unwrap();
            assert_eq!(geometry_collection.geometries().len(), 32);
        });
    });
}

fn parse_multi_polygon_benchmark(c: &mut Criterion) {
    let geojson_str = include_str!("../tests/fixtures/argentina.geojson");
    let mut c = c.benchmark_group("parse argentina.geojson MultiPolygon");

    c.bench_function("baseline (geojson crate)", |b| {
        b.iter(|| {
            let geometry: geojson::Geometry = geojson_str.parse().unwrap();
            let geojson::Value::MultiPolygon(multi_polygon) = geometry.value else {
                panic!("expected MultiPolygon");
            };

            assert_eq!(multi_polygon.len(), 2);
        });
    });
    c.bench_function("GeoJsonObject enum", |b| {
        b.iter(|| {
            let geojson: GeoJsonObject = geojson_str.parse().unwrap();
            let GeoJsonObjectValue::MultiPolygon(multi_polygon) = geojson.value() else {
                panic!("expected MultiPolygon");
            };
            assert_eq!(multi_polygon.coordinates().len(), 2);
        });
    });
    c.bench_function("Geometry enum", |b| {
        b.iter(|| {
            let geometry: Geometry = geojson_str.parse().unwrap();
            let Geometry::MultiPolygon(multi_polygon) = geometry else {
                panic!("expected MultiPolygon");
            };
            assert_eq!(multi_polygon.coordinates().len(), 2);
        });
    });
    c.bench_function("MultiPolygon", |b| {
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
