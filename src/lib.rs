use serde::{Deserialize, Serialize};
use tiny_vec::TinyVec;

#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Position(TinyVec<f64, 2>);

#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct BBox(f64, f64, f64, f64);

#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(tag = "type")]
enum GeometryValue {
    Point {
        coordinates: Position,
    },
    LineString {
        coordinates: Vec<Position>,
    },
    Polygon {
        coordinates: Vec<Vec<Position>>,
    },
    MultiPoint {
        coordinates: Vec<Position>,
    },
    MultiLineString {
        coordinates: Vec<Vec<Position>>,
    },
    MultiPolygon {
        coordinates: Vec<Vec<Vec<Position>>>,
    },
    GeometryCollection {
        geometries: Vec<Geometry>,
    },
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Geometry {
    #[serde(flatten)]
    value: GeometryValue,
    #[serde(skip_serializing_if = "Option::is_none")]
    bbox: Option<BBox>,
}

impl From<[f64; 2]> for Position {
    fn from(value: [f64; 2]) -> Self {
        Self(TinyVec::from_array(value))
    }
}

impl Position {
    pub fn as_slice(&self) -> &[f64] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position() {
        let position = Position::from([1.0, 2.0]);
        assert_eq!(position.as_slice(), &[1.0, 2.0]);
    }

    #[test]
    fn test_position_serialization() {
        let pos = Position::from([125.6, 10.1]);
        let json = serde_json::to_string(&pos).unwrap();
        assert_eq!(json, "[125.6,10.1]");
    }

    #[test]
    fn test_position_deserialization() {
        let json = "[125.6,10.1]";
        let pos: Position = serde_json::from_str(json).unwrap();
        assert_eq!(pos.as_slice(), &[125.6, 10.1]);
    }

    #[test]
    fn test_serialize_geojson_point() {
        let geometry = Geometry {
            value: GeometryValue::Point {
                coordinates: Position::from([125.6, 10.1]),
            },
            bbox: None,
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "Point",
            "coordinates": [125.6, 10.1]
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_serialize_geojson_point_with_bbox() {
        let geometry = Geometry {
            value: GeometryValue::Point {
                coordinates: Position::from([125.6, 10.1]),
            },
            bbox: Some(BBox(125.0, 10.0, 126.0, 11.0)),
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "Point",
            "coordinates": [125.6, 10.1],
            "bbox": [125.0, 10.0, 126.0, 11.0]
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_point_with_bbox() {
        let json = r#"
            {
                "type": "Point",
                "coordinates": [125.6, 10.1],
                "bbox": [125.0, 10.0, 126.0, 11.0]
            }
            "#;

        let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");

        if let GeometryValue::Point { coordinates: pos } = geometry.value {
            assert_eq!(pos.as_slice(), &[125.6, 10.1]);
        } else {
            panic!("Expected Coordinates::Point, got {:?}", geometry.value);
        }

        assert_eq!(geometry.bbox, Some(BBox(125.0, 10.0, 126.0, 11.0)));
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

        if let GeometryValue::Point { coordinates: pos } = geometry.value {
            assert_eq!(pos.as_slice(), &[125.6, 10.1]);
        } else {
            panic!("Expected Coordinates::Point, got {:?}", geometry.value);
        }
    }

    #[test]
    fn test_serialize_geojson_linestring() {
        let geometry = Geometry {
            value: GeometryValue::LineString {
                coordinates: vec![Position::from([100.0, 0.0]), Position::from([101.0, 1.0])],
            },
            bbox: None,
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

        let GeometryValue::LineString {
            coordinates: coords,
        } = geometry.value
        else {
            panic!("Expected Coordinates::LineString, got {:?}", geometry.value);
        };

        assert_eq!(coords.len(), 2);
        assert_eq!(coords[0].as_slice(), &[100.0, 0.0]);
        assert_eq!(coords[1].as_slice(), &[101.0, 1.0]);
    }

    #[test]
    fn test_serialize_geojson_polygon() {
        let geometry = Geometry {
            value: GeometryValue::Polygon {
                coordinates: vec![vec![
                    Position::from([100.0, 0.0]),
                    Position::from([101.0, 0.0]),
                    Position::from([101.0, 1.0]),
                    Position::from([100.0, 1.0]),
                    Position::from([100.0, 0.0]),
                ]],
            },
            bbox: None,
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
        let GeometryValue::Polygon { coordinates: rings } = geometry.value else {
            panic!("Expected Coordinates::Polygon, got {:?}", geometry.value);
        };
        assert_eq!(rings.len(), 1);
        assert_eq!(rings[0].len(), 5);
        assert_eq!(rings[0][0].as_slice(), &[100.0, 0.0]);
    }

    #[test]
    fn test_serialize_geojson_multipoint() {
        let geometry = Geometry {
            value: GeometryValue::MultiPoint {
                coordinates: vec![
                    Position::from([100.0, 0.0]),
                    Position::from([101.0, 1.0]),
                    Position::from([102.0, 2.0]),
                ],
            },
            bbox: None,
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

        let GeometryValue::MultiPoint {
            coordinates: coords,
        } = geometry.value
        else {
            panic!(
                "Expected GeometryValue::MultiPoint, got {:?}",
                geometry.value
            );
        };

        assert_eq!(coords.len(), 3);
        assert_eq!(coords[0].as_slice(), &[100.0, 0.0]);
        assert_eq!(coords[1].as_slice(), &[101.0, 1.0]);
        assert_eq!(coords[2].as_slice(), &[102.0, 2.0]);
    }

    #[test]
    fn test_serialize_geojson_multilinestring() {
        let geometry = Geometry {
            value: GeometryValue::MultiLineString {
                coordinates: vec![
                    vec![Position::from([100.0, 0.0]), Position::from([101.0, 1.0])],
                    vec![Position::from([102.0, 2.0]), Position::from([103.0, 3.0])],
                ],
            },
            bbox: None,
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

        let GeometryValue::MultiLineString { coordinates: lines } = geometry.value else {
            panic!(
                "Expected GeometryValue::MultiLineString, got {:?}",
                geometry.value
            );
        };

        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].len(), 2);
        assert_eq!(lines[0][0].as_slice(), &[100.0, 0.0]);
        assert_eq!(lines[0][1].as_slice(), &[101.0, 1.0]);
        assert_eq!(lines[1].len(), 2);
        assert_eq!(lines[1][0].as_slice(), &[102.0, 2.0]);
        assert_eq!(lines[1][1].as_slice(), &[103.0, 3.0]);
    }

    #[test]
    fn test_serialize_geojson_multipolygon() {
        let geometry = Geometry {
            value: GeometryValue::MultiPolygon {
                coordinates: vec![
                    vec![vec![
                        Position::from([102.0, 2.0]),
                        Position::from([103.0, 2.0]),
                        Position::from([103.0, 3.0]),
                        Position::from([102.0, 3.0]),
                        Position::from([102.0, 2.0]),
                    ]],
                    vec![vec![
                        Position::from([100.0, 0.0]),
                        Position::from([101.0, 0.0]),
                        Position::from([101.0, 1.0]),
                        Position::from([100.0, 1.0]),
                        Position::from([100.0, 0.0]),
                    ]],
                ],
            },
            bbox: None,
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

        let GeometryValue::MultiPolygon {
            coordinates: polygons,
        } = geometry.value
        else {
            panic!(
                "Expected GeometryValue::MultiPolygon, got {:?}",
                geometry.value
            );
        };

        assert_eq!(polygons.len(), 2);
        assert_eq!(polygons[0].len(), 1);
        assert_eq!(polygons[0][0].len(), 5);
        assert_eq!(polygons[0][0][0].as_slice(), &[102.0, 2.0]);
        assert_eq!(polygons[1].len(), 1);
        assert_eq!(polygons[1][0].len(), 5);
        assert_eq!(polygons[1][0][0].as_slice(), &[100.0, 0.0]);
    }

    #[test]
    fn test_serialize_geojson_geometrycollection() {
        let geometry = Geometry {
            value: GeometryValue::GeometryCollection {
                geometries: vec![
                    Geometry {
                        value: GeometryValue::Point {
                            coordinates: Position::from([100.0, 0.0]),
                        },
                        bbox: None,
                    },
                    Geometry {
                        value: GeometryValue::LineString {
                            coordinates: vec![
                                Position::from([101.0, 0.0]),
                                Position::from([102.0, 1.0]),
                            ],
                        },
                        bbox: None,
                    },
                ],
            },
            bbox: None,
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

        let GeometryValue::GeometryCollection { geometries } = geometry.value else {
            panic!(
                "Expected GeometryValue::GeometryCollection, got {:?}",
                geometry.value
            );
        };

        assert_eq!(geometries.len(), 2);

        let GeometryValue::Point { coordinates } = &geometries[0].value else {
            panic!("Expected first geometry to be Point");
        };
        assert_eq!(coordinates.as_slice(), &[100.0, 0.0]);

        let GeometryValue::LineString { coordinates } = &geometries[1].value  else {
            panic!("Expected second geometry to be LineString");
        };
        assert_eq!(coordinates.len(), 2);
        assert_eq!(coordinates[0].as_slice(), &[101.0, 0.0]);
        assert_eq!(coordinates[1].as_slice(), &[102.0, 1.0]);
    }
}
