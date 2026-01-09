use serde::{Deserialize, Serialize};
use tiny_vec::TinyVec;

#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Coordinate(TinyVec<f64, 2>);

#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Geometry {
    Point {
        coordinates: Coordinate,
    },
    LineString {
        coordinates: Vec<Coordinate>,
    },
    Polygon {
        coordinates: Vec<Vec<Coordinate>>,
    },
    MultiPoint {
        coordinates: Vec<Coordinate>,
    },
    MultiLineString {
        coordinates: Vec<Vec<Coordinate>>,
    },
    MultiPolygon {
        coordinates: Vec<Vec<Vec<Coordinate>>>,
    },
    GeometryCollection {
        geometries: Vec<Geometry>,
    },
}

impl From<[f64; 2]> for Coordinate {
    fn from(value: [f64; 2]) -> Self {
        Self(TinyVec::from_array(value))
    }
}

impl Coordinate {
    pub fn as_slice(&self) -> &[f64] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position() {
        let position = Coordinate::from([1.0, 2.0]);
        assert_eq!(position.as_slice(), &[1.0, 2.0]);
    }

    #[test]
    fn test_position_serialization() {
        let pos = Coordinate::from([125.6, 10.1]);
        let json = serde_json::to_string(&pos).unwrap();
        assert_eq!(json, "[125.6,10.1]");
    }

    #[test]
    fn test_position_deserialization() {
        let json = "[125.6,10.1]";
        let pos: Coordinate = serde_json::from_str(json).unwrap();
        assert_eq!(pos.as_slice(), &[125.6, 10.1]);
    }

    #[test]
    fn test_serialize_geojson_point() {
        let geometry = Geometry::Point {
            coordinates: Coordinate::from([125.6, 10.1]),
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "Point",
            "coordinates": [125.6, 10.1]
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_point() {
        let json = r#"
            {
                "type": "Point",
                "coordinates": [125.6, 10.1]
            }
            "#;

        let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");

        let Geometry::Point { coordinates: pos } = geometry else {
            panic!("Expected Coordinates::Point, got {:?}", geometry);
        };
        assert_eq!(pos.as_slice(), &[125.6, 10.1]);
    }

    #[test]
    fn test_serialize_geojson_linestring() {
        let geometry = Geometry::LineString {
            coordinates: vec![Coordinate::from([100.0, 0.0]), Coordinate::from([101.0, 1.0])],
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "LineString",
            "coordinates": [
                [100.0, 0.0],
                [101.0, 1.0]
            ]
        });

        assert_eq!(json, expected);
    }
    #[test]
    fn test_parse_geojson_linestring() {
        let json = r#"
            {
                "type": "LineString",
                "coordinates": [
                    [100.0, 0.0],
                    [101.0, 1.0]
                ]
            }
            "#;

        let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");

        let Geometry::LineString { coordinates } = geometry else {
            panic!("Expected Coordinates::LineString, got {:?}", geometry);
        };

        assert_eq!(coordinates.len(), 2);
        assert_eq!(coordinates[0].as_slice(), &[100.0, 0.0]);
        assert_eq!(coordinates[1].as_slice(), &[101.0, 1.0]);
    }

    #[test]
    fn test_serialize_geojson_polygon() {
        let geometry = Geometry::Polygon {
            coordinates: vec![vec![
                Coordinate::from([100.0, 0.0]),
                Coordinate::from([101.0, 0.0]),
                Coordinate::from([101.0, 1.0]),
                Coordinate::from([100.0, 1.0]),
                Coordinate::from([100.0, 0.0]),
            ]],
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "Polygon",
            "coordinates": [
                [[100.0, 0.0], [101.0, 0.0], [101.0, 1.0], [100.0, 1.0], [100.0, 0.0]]
            ]
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_polygon() {
        let json = r#"
            {
                "type": "Polygon",
                "coordinates": [
                    [[100.0, 0.0], [101.0, 0.0], [101.0, 1.0], [100.0, 1.0], [100.0, 0.0]]
                ]
            }
            "#;

        let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");
        let Geometry::Polygon { coordinates } = geometry else {
            panic!("Expected Coordinates::Polygon, got {:?}", geometry);
        };
        assert_eq!(coordinates.len(), 1);
        assert_eq!(coordinates[0].len(), 5);
        assert_eq!(coordinates[0][0].as_slice(), &[100.0, 0.0]);
    }

    #[test]
    fn test_serialize_geojson_multipoint() {
        let geometry = Geometry::MultiPoint {
            coordinates: vec![
                Coordinate::from([100.0, 0.0]),
                Coordinate::from([101.0, 1.0]),
                Coordinate::from([102.0, 2.0]),
            ],
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "MultiPoint",
            "coordinates": [
                [100.0, 0.0],
                [101.0, 1.0],
                [102.0, 2.0]
            ]
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_multipoint() {
        let json = r#"
            {
                "type": "MultiPoint",
                "coordinates": [
                    [100.0, 0.0],
                    [101.0, 1.0],
                    [102.0, 2.0]
                ]
            }
            "#;

        let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");

        let Geometry::MultiPoint { coordinates } = geometry else {
            panic!("Expected GeometryValue::MultiPoint, got {:?}", geometry);
        };

        assert_eq!(coordinates.len(), 3);
        assert_eq!(coordinates[0].as_slice(), &[100.0, 0.0]);
        assert_eq!(coordinates[1].as_slice(), &[101.0, 1.0]);
        assert_eq!(coordinates[2].as_slice(), &[102.0, 2.0]);
    }

    #[test]
    fn test_serialize_geojson_multilinestring() {
        let geometry = Geometry::MultiLineString {
            coordinates: vec![
                vec![Coordinate::from([100.0, 0.0]), Coordinate::from([101.0, 1.0])],
                vec![Coordinate::from([102.0, 2.0]), Coordinate::from([103.0, 3.0])],
            ],
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "MultiLineString",
            "coordinates": [
                [[100.0, 0.0], [101.0, 1.0]],
                [[102.0, 2.0], [103.0, 3.0]]
            ]
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_multilinestring() {
        let json = r#"
            {
                "type": "MultiLineString",
                "coordinates": [
                    [[100.0, 0.0], [101.0, 1.0]],
                    [[102.0, 2.0], [103.0, 3.0]]
                ]
            }
            "#;

        let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");

        let Geometry::MultiLineString { coordinates } = geometry else {
            panic!(
                "Expected GeometryValue::MultiLineString, got {:?}",
                geometry
            );
        };

        assert_eq!(coordinates.len(), 2);
        assert_eq!(coordinates[0].len(), 2);
        assert_eq!(coordinates[0][0].as_slice(), &[100.0, 0.0]);
        assert_eq!(coordinates[0][1].as_slice(), &[101.0, 1.0]);
        assert_eq!(coordinates[1].len(), 2);
        assert_eq!(coordinates[1][0].as_slice(), &[102.0, 2.0]);
        assert_eq!(coordinates[1][1].as_slice(), &[103.0, 3.0]);
    }

    #[test]
    fn test_serialize_geojson_multipolygon() {
        let geometry = Geometry::MultiPolygon {
            coordinates: vec![
                vec![vec![
                    Coordinate::from([102.0, 2.0]),
                    Coordinate::from([103.0, 2.0]),
                    Coordinate::from([103.0, 3.0]),
                    Coordinate::from([102.0, 3.0]),
                    Coordinate::from([102.0, 2.0]),
                ]],
                vec![vec![
                    Coordinate::from([100.0, 0.0]),
                    Coordinate::from([101.0, 0.0]),
                    Coordinate::from([101.0, 1.0]),
                    Coordinate::from([100.0, 1.0]),
                    Coordinate::from([100.0, 0.0]),
                ]],
            ],
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "MultiPolygon",
            "coordinates": [
                [[[102.0, 2.0], [103.0, 2.0], [103.0, 3.0], [102.0, 3.0], [102.0, 2.0]]],
                [[[100.0, 0.0], [101.0, 0.0], [101.0, 1.0], [100.0, 1.0], [100.0, 0.0]]]
            ]
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_multipolygon() {
        let json = r#"
            {
                "type": "MultiPolygon",
                "coordinates": [
                    [[[102.0, 2.0], [103.0, 2.0], [103.0, 3.0], [102.0, 3.0], [102.0, 2.0]]],
                    [[[100.0, 0.0], [101.0, 0.0], [101.0, 1.0], [100.0, 1.0], [100.0, 0.0]]]
                ]
            }
            "#;

        let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");

        let Geometry::MultiPolygon { coordinates } = geometry else {
            panic!("Expected GeometryValue::MultiPolygon, got {:?}", geometry);
        };

        assert_eq!(coordinates.len(), 2);
        assert_eq!(coordinates[0].len(), 1);
        assert_eq!(coordinates[0][0].len(), 5);
        assert_eq!(coordinates[0][0][0].as_slice(), &[102.0, 2.0]);
        assert_eq!(coordinates[1].len(), 1);
        assert_eq!(coordinates[1][0].len(), 5);
        assert_eq!(coordinates[1][0][0].as_slice(), &[100.0, 0.0]);
    }

    #[test]
    fn test_serialize_geojson_geometrycollection() {
        let geometry = Geometry::GeometryCollection {
            geometries: vec![
                Geometry::Point {
                    coordinates: Coordinate::from([100.0, 0.0]),
                },
                Geometry::LineString {
                    coordinates: vec![Coordinate::from([101.0, 0.0]), Coordinate::from([102.0, 1.0])],
                },
            ],
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "GeometryCollection",
            "geometries": [
                {
                    "type": "Point",
                    "coordinates": [100.0, 0.0]
                },
                {
                    "type": "LineString",
                    "coordinates": [[101.0, 0.0], [102.0, 1.0]]
                }
            ]
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_geometrycollection() {
        let json = r#"
            {
                "type": "GeometryCollection",
                "geometries": [
                    {
                        "type": "Point",
                        "coordinates": [100.0, 0.0]
                    },
                    {
                        "type": "LineString",
                        "coordinates": [[101.0, 0.0], [102.0, 1.0]]
                    }
                ]
            }
            "#;

        let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");

        let Geometry::GeometryCollection { geometries } = geometry else {
            panic!(
                "Expected GeometryValue::GeometryCollection, got {:?}",
                geometry
            );
        };

        assert_eq!(geometries.len(), 2);

        let Geometry::Point { coordinates } = &geometries[0] else {
            panic!("Expected first geometry to be Point");
        };
        assert_eq!(coordinates.as_slice(), &[100.0, 0.0]);

        let Geometry::LineString { coordinates } = &geometries[1] else {
            panic!("Expected second geometry to be LineString");
        };
        assert_eq!(coordinates.len(), 2);
        assert_eq!(coordinates[0].as_slice(), &[101.0, 0.0]);
        assert_eq!(coordinates[1].as_slice(), &[102.0, 1.0]);
    }
}
