use crate::{Geometry, Map};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FeatureId {
    String(String),
    Number(f64),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct Feature<G = Geometry> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<FeatureId>,
    pub geometry: Option<G>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<Map>,
    // #[serde(flatten, skip_serializing_if = "Option::is_none")]
    // foreign_members: Option<Map>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct FeatureCollection<G = Geometry> {
    pub features: Vec<Feature<G>>,
    // #[serde(flatten, skip_serializing_if = "Option::is_none")]
    // foreign_members: Option<Map>,
}

impl<'de, G: serde::Deserialize<'de>> FeatureCollection<G> {
    pub fn from_str(geojson_str: &'de str) -> Result<Self, crate::Error> {
        Ok(serde_json::from_str(geojson_str)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_geojson_feature() {
        let feature = Feature {
            geometry: Some(Geometry::new_point([125.6, 10.1])),
            properties: Some(
                serde_json::json!({
                    "name": "Dinagat Islands"
                })
                .as_object()
                .unwrap()
                .clone(),
            ),
            id: None,
            // foreign_members: None,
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
        let geometry = feature.geometry.unwrap();
        let Geometry::Point(point) = geometry else {
            panic!("Expected Point geometry");
        };
        assert_eq!(point.coordinates(), [125.6, 10.1]);

        let properties = feature.properties.unwrap();
        assert_eq!(properties["name"], "Dinagat Islands");
        assert!(feature.id.is_none());
    }

    #[test]
    fn test_serialize_geojson_feature_with_null_geometry() {
        let feature: Feature = Feature {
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
            // foreign_members: None,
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
            geometry: Some(Geometry::new_point([125.6, 10.1])),
            properties: Some(
                serde_json::json!({
                    "name": "Dinagat Islands"
                })
                .as_object()
                .unwrap()
                .clone(),
            ),
            id: Some(FeatureId::String("feature-1".to_string())),
            // foreign_members: None,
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
            geometry: Some(Geometry::new_point([125.6, 10.1])),
            properties: None,
            id: Some(FeatureId::Number(42.0)),
            // foreign_members: None,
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
                    geometry: Some(Geometry::new_point([102.0, 0.5])),
                    properties: Some(
                        serde_json::json!({
                            "prop0": "value0"
                        })
                        .as_object()
                        .unwrap()
                        .clone(),
                    ),
                    id: None,
                    // foreign_members: None,
                },
                Feature {
                    geometry: Some(Geometry::new_linestring(vec![
                        [102.0, 0.0],
                        [103.0, 1.0],
                        [104.0, 0.0],
                        [105.0, 1.0],
                    ])),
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
                    // foreign_members: None,
                },
            ],
            // foreign_members: None,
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
        let Geometry::Point(point) = &feature1.geometry.as_ref().unwrap() else {
            panic!("Expected Point geometry in first feature");
        };
        assert_eq!(point.coordinates(), [102.0, 0.5]);
        assert!(feature1.properties.is_some());
        assert_eq!(feature1.properties.as_ref().unwrap()["prop0"], "value0");

        // Verify second feature
        let feature2 = &fc.features[1];
        assert!(feature2.geometry.is_some());
        let Geometry::LineString(line_string) = &feature2.geometry.as_ref().unwrap() else {
            panic!("Expected LineString geometry in second feature");
        };
        assert_eq!(line_string.coordinates().len(), 4);
        assert_eq!(line_string[0], [102.0, 0.0]);
        assert_eq!(line_string[3], [105.0, 1.0]);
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
        let feature_collection: FeatureCollection = FeatureCollection {
            features: vec![],
            // foreign_members: None,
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

        let fc: FeatureCollection =
            serde_json::from_str(json).expect("Failed to parse FeatureCollection");

        assert_eq!(fc.features.len(), 0);
    }
}
