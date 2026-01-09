mod feature;
mod geometry;

use serde::{Deserialize, Serialize};
// Re-export public types
pub use feature::{Feature, FeatureCollection, FeatureId, Map};
pub use geometry::{Geometry, Position};

#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct BBox(pub f64, pub f64, pub f64, pub f64);

#[cfg(test)]
mod tests {
    // TODO
    /*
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
    fn test_serialize_geojson_point_with_bbox() {
        let geometry = Geometry {
            value: GeometryValue::Point {
                coordinates: Position::from([125.6, 10.1]),
            }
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
    fn test_serialize_geojson_point_with_bbox() {
        let geometry = Geometry {
            value: GeometryValue::Point {
                coordinates: Position::from([125.6, 10.1]),
            }
        };

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "Point",
            "coordinates": [125.6, 10.1],
            "bbox": [125.0, 10.0, 126.0, 11.0]
        });

        assert_eq!(json, expected);
    }
    */
}
