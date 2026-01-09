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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FeatureId {
    String(String),
    Number(f64),
}

// TODO: newtype to hide serde export? Probably not worthwhile since ultimately we need to return the serde_json::Value or invent our own parallel type hierarchy.
type Map = serde_json::Map<String, serde_json::Value>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct Feature {
    pub geometry: Option<Geometry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<Map>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<FeatureId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct FeatureCollection {
    pub features: Vec<Feature>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbox: Option<BBox>,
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

    #[test]
    fn test_serialize_geojson_feature() {
        let feature = Feature {
            geometry: Some(Geometry {
                value: GeometryValue::Point {
                    coordinates: Position::from([125.6, 10.1]),
                },
                bbox: None,
            }),
            properties: Some(serde_json::json!({
                "name": "Dinagat Islands"
            }).as_object().unwrap().clone()),
            id: None,
        };

        let json = serde_json::to_value(&feature).unwrap();
        let expected = serde_json::json!({
            "type": "Feature",
            "geometry": {
                "type": "Point",
                "coordinates": [125.6, 10.1]
            },
            "properties": {
                "name": "Dinagat Islands"
            }
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_feature() {
        let json = r#"
            {
                "type": "Feature",
                "geometry": {
                    "type": "Point",
                    "coordinates": [125.6, 10.1]
                },
                "properties": {
                    "name": "Dinagat Islands"
                }
            }
            "#;

        let feature: Feature = serde_json::from_str(json).expect("Failed to parse Feature");

        assert!(feature.geometry.is_some());

        let geometry = feature.geometry.unwrap();
        if let GeometryValue::Point { coordinates } = geometry.value {
            assert_eq!(coordinates.as_slice(), &[125.6, 10.1]);
        } else {
            panic!("Expected Point geometry");
        }

        assert!(feature.properties.is_some());
        let properties = feature.properties.unwrap();
        assert_eq!(properties["name"], "Dinagat Islands");
        assert!(feature.id.is_none());
    }

    #[test]
    fn test_serialize_geojson_feature_with_null_geometry() {
        let feature = Feature {
            geometry: None,
            properties: Some(serde_json::json!({
                "name": "Null Island"
            }).as_object().unwrap().clone()),
            id: None,
        };

        let json = serde_json::to_value(&feature).unwrap();
        let expected = serde_json::json!({
            "type": "Feature",
            "geometry": null,
            "properties": {
                "name": "Null Island"
            }
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_feature_with_null_geometry() {
        let json = r#"
            {
                "type": "Feature",
                "geometry": null,
                "properties": {
                    "name": "Null Island"
                }
            }
            "#;

        let feature: Feature = serde_json::from_str(json).expect("Failed to parse Feature");

        assert!(feature.geometry.is_none());
        assert!(feature.properties.is_some());
        let properties = feature.properties.unwrap();
        assert_eq!(properties["name"], "Null Island");
    }

    #[test]
    fn test_serialize_geojson_feature_with_id() {
        let feature = Feature {
            geometry: Some(Geometry {
                value: GeometryValue::Point {
                    coordinates: Position::from([125.6, 10.1]),
                },
                bbox: None,
            }),
            properties: Some(serde_json::json!({
                "name": "Dinagat Islands"
            }).as_object().unwrap().clone()),
            id: Some(FeatureId::String("feature-1".to_string())),
        };

        let json = serde_json::to_value(&feature).unwrap();
        let expected = serde_json::json!({
            "type": "Feature",
            "geometry": {
                "type": "Point",
                "coordinates": [125.6, 10.1]
            },
            "properties": {
                "name": "Dinagat Islands"
            },
            "id": "feature-1"
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_feature_with_id() {
        let json = r#"
            {
                "type": "Feature",
                "id": "feature-1",
                "geometry": {
                    "type": "Point",
                    "coordinates": [125.6, 10.1]
                },
                "properties": {
                    "name": "Dinagat Islands"
                }
            }
            "#;

        let feature: Feature = serde_json::from_str(json).expect("Failed to parse Feature");

        assert!(feature.id.is_some());
        assert_eq!(feature.id.unwrap(), FeatureId::String("feature-1".to_string()));
    }

    #[test]
    fn test_serialize_geojson_feature_with_numeric_id() {
        let feature = Feature {
            geometry: Some(Geometry {
                value: GeometryValue::Point {
                    coordinates: Position::from([125.6, 10.1]),
                },
                bbox: None,
            }),
            properties: None,
            id: Some(FeatureId::Number(42.0)),
        };

        let json = serde_json::to_value(&feature).unwrap();
        let expected = serde_json::json!({
            "type": "Feature",
            "geometry": {
                "type": "Point",
                "coordinates": [125.6, 10.1]
            },
            "id": 42.0
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_feature_with_numeric_id() {
        let json = r#"
            {
                "type": "Feature",
                "id": 42,
                "geometry": {
                    "type": "Point",
                    "coordinates": [125.6, 10.1]
                },
                "properties": null
            }
            "#;

        let feature: Feature = serde_json::from_str(json).expect("Failed to parse Feature");

        assert!(feature.id.is_some());
        assert_eq!(feature.id.unwrap(), FeatureId::Number(42.0));
        assert!(feature.properties.is_none());
    }

    #[test]
    fn test_serialize_geojson_featurecollection() {
        let feature_collection = FeatureCollection {
            features: vec![
                Feature {
                    geometry: Some(Geometry {
                        value: GeometryValue::Point {
                            coordinates: Position::from([102.0, 0.5]),
                        },
                        bbox: None,
                    }),
                    properties: Some(serde_json::json!({
                        "prop0": "value0"
                    }).as_object().unwrap().clone()),
                    id: None,
                },
                Feature {
                    geometry: Some(Geometry {
                        value: GeometryValue::LineString {
                            coordinates: vec![
                                Position::from([102.0, 0.0]),
                                Position::from([103.0, 1.0]),
                                Position::from([104.0, 0.0]),
                                Position::from([105.0, 1.0]),
                            ],
                        },
                        bbox: None,
                    }),
                    properties: Some(serde_json::json!({
                        "prop0": "value0",
                        "prop1": 0.0
                    }).as_object().unwrap().clone()),
                    id: None,
                },
            ],
            bbox: None,
        };

        let json = serde_json::to_value(&feature_collection).unwrap();
        let expected = serde_json::json!({
            "type": "FeatureCollection",
            "features": [
                {
                    "type": "Feature",
                    "geometry": {
                        "type": "Point",
                        "coordinates": [102.0, 0.5]
                    },
                    "properties": {
                        "prop0": "value0"
                    }
                },
                {
                    "type": "Feature",
                    "geometry": {
                        "type": "LineString",
                        "coordinates": [
                            [102.0, 0.0],
                            [103.0, 1.0],
                            [104.0, 0.0],
                            [105.0, 1.0]
                        ]
                    },
                    "properties": {
                        "prop0": "value0",
                        "prop1": 0.0
                    }
                }
            ]
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_featurecollection() {
        let json = r#"
            {
                "type": "FeatureCollection",
                "features": [
                    {
                        "type": "Feature",
                        "geometry": {
                            "type": "Point",
                            "coordinates": [102.0, 0.5]
                        },
                        "properties": {
                            "prop0": "value0"
                        }
                    },
                    {
                        "type": "Feature",
                        "geometry": {
                            "type": "LineString",
                            "coordinates": [
                                [102.0, 0.0],
                                [103.0, 1.0],
                                [104.0, 0.0],
                                [105.0, 1.0]
                            ]
                        },
                        "properties": {
                            "prop0": "value0",
                            "prop1": 0.0
                        }
                    }
                ]
            }
            "#;

        let fc: FeatureCollection = serde_json::from_str(json).expect("Failed to parse FeatureCollection");

        assert_eq!(fc.features.len(), 2);
        assert!(fc.bbox.is_none());

        // Verify first feature
        let feature1 = &fc.features[0];
        assert!(feature1.geometry.is_some());
        if let GeometryValue::Point { coordinates } = &feature1.geometry.as_ref().unwrap().value {
            assert_eq!(coordinates.as_slice(), &[102.0, 0.5]);
        } else {
            panic!("Expected Point geometry in first feature");
        }
        assert!(feature1.properties.is_some());
        assert_eq!(feature1.properties.as_ref().unwrap()["prop0"], "value0");

        // Verify second feature
        let feature2 = &fc.features[1];
        assert!(feature2.geometry.is_some());
        if let GeometryValue::LineString { coordinates } = &feature2.geometry.as_ref().unwrap().value {
            assert_eq!(coordinates.len(), 4);
            assert_eq!(coordinates[0].as_slice(), &[102.0, 0.0]);
            assert_eq!(coordinates[3].as_slice(), &[105.0, 1.0]);
        } else {
            panic!("Expected LineString geometry in second feature");
        }
    }

    #[test]
    fn test_serialize_geojson_featurecollection_with_bbox() {
        let feature_collection = FeatureCollection {
            features: vec![
                Feature {
                    geometry: Some(Geometry {
                        value: GeometryValue::Point {
                            coordinates: Position::from([100.0, 0.0]),
                        },
                        bbox: None,
                    }),
                    properties: None,
                    id: None,
                },
            ],
            bbox: Some(BBox(100.0, 0.0, 105.0, 1.0)),
        };

        let json = serde_json::to_value(&feature_collection).unwrap();
        let expected = serde_json::json!({
            "type": "FeatureCollection",
            "features": [
                {
                    "type": "Feature",
                    "geometry": {
                        "type": "Point",
                        "coordinates": [100.0, 0.0]
                    }
                }
            ],
            "bbox": [100.0, 0.0, 105.0, 1.0]
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_featurecollection_with_bbox() {
        let json = r#"
            {
                "type": "FeatureCollection",
                "bbox": [100.0, 0.0, 105.0, 1.0],
                "features": [
                    {
                        "type": "Feature",
                        "geometry": {
                            "type": "Point",
                            "coordinates": [100.0, 0.0]
                        }
                    }
                ]
            }
            "#;

        let fc: FeatureCollection = serde_json::from_str(json).expect("Failed to parse FeatureCollection");

        assert_eq!(fc.features.len(), 1);
        assert!(fc.bbox.is_some());
        assert_eq!(fc.bbox.unwrap(), BBox(100.0, 0.0, 105.0, 1.0));
    }

    #[test]
    fn test_serialize_geojson_featurecollection_empty() {
        let feature_collection = FeatureCollection {
            features: vec![],
            bbox: None,
        };

        let json = serde_json::to_value(&feature_collection).unwrap();
        let expected = serde_json::json!({
            "type": "FeatureCollection",
            "features": []
        });

        assert_eq!(json, expected);
    }

    #[test]
    fn test_parse_geojson_featurecollection_empty() {
        let json = r#"
            {
                "type": "FeatureCollection",
                "features": []
            }
            "#;

        let fc: FeatureCollection = serde_json::from_str(json).expect("Failed to parse FeatureCollection");

        assert_eq!(fc.features.len(), 0);
        assert!(fc.bbox.is_none());
    }
}
