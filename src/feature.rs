use crate::geometry::Geometry;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FeatureId {
    String(String),
    Number(f64),
}

// TODO: newtype to hide serde export? Probably not worthwhile since ultimately we need to return the serde_json::Value or invent our own parallel type hierarchy.
pub type Map = serde_json::Map<String, serde_json::Value>;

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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Position;
    use crate::geometry::GeometryValue;

    #[test]
    fn test_serialize_geojson_feature() {
        let feature = Feature {
            geometry: Some(Geometry {
                value: GeometryValue::Point {
                    coordinates: Position::from([125.6, 10.1]),
                },
            }),
            properties: Some(
                serde_json::json!({
                    "name": "Dinagat Islands"
                })
                .as_object()
                .unwrap()
                .clone(),
            ),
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
            properties: Some(
                serde_json::json!({
                    "name": "Null Island"
                })
                .as_object()
                .unwrap()
                .clone(),
            ),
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
            }),
            properties: Some(
                serde_json::json!({
                    "name": "Dinagat Islands"
                })
                .as_object()
                .unwrap()
                .clone(),
            ),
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
        assert_eq!(
            feature.id.unwrap(),
            FeatureId::String("feature-1".to_string())
        );
    }

    #[test]
    fn test_serialize_geojson_feature_with_numeric_id() {
        let feature = Feature {
            geometry: Some(Geometry {
                value: GeometryValue::Point {
                    coordinates: Position::from([125.6, 10.1]),
                },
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
                    }),
                    properties: Some(
                        serde_json::json!({
                            "prop0": "value0"
                        })
                        .as_object()
                        .unwrap()
                        .clone(),
                    ),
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
                    }),
                    properties: Some(
                        serde_json::json!({
                            "prop0": "value0",
                            "prop1": 0.0
                        })
                        .as_object()
                        .unwrap()
                        .clone(),
                    ),
                    id: None,
                },
            ],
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

        let fc: FeatureCollection =
            serde_json::from_str(json).expect("Failed to parse FeatureCollection");

        assert_eq!(fc.features.len(), 2);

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
        if let GeometryValue::LineString { coordinates } =
            &feature2.geometry.as_ref().unwrap().value
        {
            assert_eq!(coordinates.len(), 4);
            assert_eq!(coordinates[0].as_slice(), &[102.0, 0.0]);
            assert_eq!(coordinates[3].as_slice(), &[105.0, 1.0]);
        } else {
            panic!("Expected LineString geometry in second feature");
        }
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

        let fc: FeatureCollection =
            serde_json::from_str(json).expect("Failed to parse FeatureCollection");

        assert_eq!(fc.features.len(), 1);
    }

    #[test]
    fn test_serialize_geojson_featurecollection_empty() {
        let feature_collection = FeatureCollection { features: vec![] };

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

        let fc: FeatureCollection =
            serde_json::from_str(json).expect("Failed to parse FeatureCollection");

        assert_eq!(fc.features.len(), 0);
    }
}
