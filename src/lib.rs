mod feature;
mod geometry;

use serde::{Deserialize, Serialize};
// Re-export public types
use crate::geometry::{
    GeometryCollection, LineString, MultiLineString, MultiPoint, MultiPolygon, Point, Polygon,
};
pub use feature::{Feature, FeatureCollection, FeatureId};
pub use geometry::{Coordinate, Geometry};

// TODO: newtype to hide serde export? Probably not worthwhile since ultimately we need to return the serde_json::Value or invent our own parallel type hierarchy.
pub type Map = serde_json::Map<String, serde_json::Value>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BBox(
    pub(crate) f64,
    pub(crate) f64,
    pub(crate) f64,
    pub(crate) f64,
);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeoJsonObject {
    #[serde(flatten)]
    value: GeoJsonObjectValue,
    #[serde(skip_serializing_if = "Option::is_none")]
    bbox: Option<BBox>,

    #[serde(flatten)]
    foreign_members: Option<Map>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum GeoJsonObjectValue {
    Feature(Feature),
    FeatureCollection(FeatureCollection),
    Point(Point),
    LineString(LineString),
    Polygon(Polygon),
    MultiPoint(MultiPoint),
    MultiLineString(MultiLineString),
    MultiPolygon(MultiPolygon),
    GeometryCollection(GeometryCollection),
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
        let GeoJsonObjectValue::Point(point) = object.value else {
            panic!("Expected Point, got {:?}", object.value);
        };
        assert_eq!(point.coordinates().as_slice(), &[125.6, 10.1]);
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
        let GeoJsonObjectValue::Point(point) = object.value else {
            panic!("Expected Point, got {:?}", object.value);
        };
        assert_eq!(point.coordinates().as_slice(), &[125.6, 10.1]);
        assert_eq!(object.bbox, Some(BBox(125.0, 10.0, 126.0, 11.0)));
    }

    #[test]
    fn test_serialize_geojson_point_with_bbox() {
        let object = GeoJsonObject {
            value: GeoJsonObjectValue::Point(Point::new(Coordinate::from([125.6, 10.1]))),
            bbox: Some(BBox(125.0, 10.0, 126.0, 11.0)),
            foreign_members: None,
        };
        let json = serde_json::to_value(&object).unwrap();

        let expected = serde_json::json!({
            "type": "Point",
            "coordinates": [125.6, 10.1],
            "bbox": [125.0, 10.0, 126.0, 11.0]
        });
        assert_eq!(json, expected);
    }

    #[test]
    fn test_serialize_geojson_point_without_bbox() {
        let object = GeoJsonObject {
            value: GeoJsonObjectValue::Point(Point::new(Coordinate::from([125.6, 10.1]))),
            bbox: None,
            foreign_members: None,
        };
        let json = serde_json::to_value(&object).unwrap();

        let expected = serde_json::json!({
            "type": "Point",
            "coordinates": [125.6, 10.1]
        });
        assert_eq!(json, expected);
    }

    //     #[test]
    //     fn test_point_with_foreign_members() {
    //         let geometry = Geometry::Point {
    //             coordinates: Coordinate::from([125.6, 10.1]),
    //         };
    //
    //         let json = serde_json::to_value(&geometry).unwrap();
    //         let expected = serde_json::json!({
    //             "type": "Point",
    //             "coordinates": [125.6, 10.1],
    //             "bbox": [125.0, 10.0, 126.0, 11.0]
    //         });
    //
    //         assert_eq!(json, expected);
    //     }
}
