mod feature;
mod geometry;

use serde::{Deserialize, Serialize};
// Re-export public types
pub use feature::{Feature, FeatureCollection, FeatureId, Map};
pub use geometry::{Geometry, Coordinate};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BBox(pub f64, pub f64, pub f64, pub f64);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeoJsonObject {
    #[serde(flatten)]
    value: GeoJsonObjectValue,
    #[serde(skip_serializing_if = "Option::is_none")]
    bbox: Option<BBox>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum GeoJsonObjectValue {
    Geometry(Geometry),
    Feature(Feature),
    FeatureCollection(FeatureCollection),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_geojson_point_with_no_bbox() {
        let json = r#"
            {
                "type": "Point",
                "coordinates": [125.6, 10.1]
            }
            "#;

        let object: GeoJsonObject = serde_json::from_str(json).expect("Failed to parse Geometry");
        let GeoJsonObjectValue::Geometry(Geometry::Point { coordinates }) = object.value else {
            panic!("Expected Coordinates::Point, got {:?}", object.value);
        };
        assert_eq!(coordinates.as_slice(), &[125.6, 10.1]);
        assert_eq!(object.bbox, None);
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

        let object: GeoJsonObject = serde_json::from_str(json).expect("Failed to parse Geometry");
        let GeoJsonObjectValue::Geometry(Geometry::Point { coordinates }) = object.value else {
            panic!("Expected Coordinates::Point, got {:?}", object.value);
        };
        assert_eq!(coordinates.as_slice(), &[125.6, 10.1]);
        assert_eq!(object.bbox, Some(BBox(125.0, 10.0, 126.0, 11.0)));
    }

    #[test]
    fn test_serialize_geojson_point_with_bbox() {
        let geometry = Geometry::Point {
            coordinates: Coordinate::from([125.6, 10.1]),
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "Point",
            "coordinates": [125.6, 10.1],
            "bbox": [125.0, 10.0, 126.0, 11.0]
        });

        assert_eq!(json, expected);
    }
}
