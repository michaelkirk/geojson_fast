mod feature;
mod geometry;

use serde::{Deserialize, Serialize};
use std::fmt::Formatter;
use std::str::FromStr;
// Re-export public types
use crate::Error::InvalidJson;
pub use crate::geometry::{
    Coordinate, Geometry, GeometryCollection, LineString, MultiLineString, MultiPoint,
    MultiPolygon, Point, Polygon,
};
pub use feature::{Feature, FeatureCollection, FeatureId};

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
}
impl GeoJsonObject {
    pub fn value(&self) -> &GeoJsonObjectValue {
        &self.value
    }
}

#[derive(Debug)]
pub enum Error {
    InvalidJson(serde_json::Error),
    InvalidGeometry,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            InvalidJson(err) => write!(f, "{}", err),
            // TODO: break down this error case into something more fine grained
            Error::InvalidGeometry => write!(
                f,
                "Invalid geometry. Either the coordinate dimensions didn't match the geometry type or the geometries array was either missing or unexpectedly found."
            ),
        }
    }
}
impl std::error::Error for Error {}

impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Error::InvalidJson(err)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum GeoJsonObjectValue {
    FeatureCollection(FeatureCollection),
    Feature(Feature),
    Point(Point),
    LineString(LineString),
    Polygon(Polygon),
    MultiPoint(MultiPoint),
    MultiLineString(MultiLineString),
    MultiPolygon(MultiPolygon),
    GeometryCollection(GeometryCollection),
}

macro_rules! from_str_serde_json_impl {
    ($($for:ty),+) => {$(
     impl FromStr for $for {
            type Err = Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                serde_json::from_str(s).map_err(Error::InvalidJson)
            }
      }
    )+}
}
from_str_serde_json_impl!(
    Point,
    LineString,
    Polygon,
    MultiPoint,
    MultiLineString,
    MultiPolygon,
    GeometryCollection,
    Geometry,
    Feature,
    FeatureCollection,
    GeoJsonObject
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enum_parsing() {
        let geojson_str = include_str!("../tests/fixtures/countries.geojson");
        let geojson: GeoJsonObject = geojson_str.parse().unwrap();
        let GeoJsonObjectValue::FeatureCollection(feature_collection) = geojson.value() else {
            panic!("expected FeatureCollection");
        };
        assert_eq!(feature_collection.features.len(), 180);
    }
    #[test]
    fn test_struct_parsing() {
        let geojson_str = include_str!("../tests/fixtures/countries.geojson");
        let feature_collection: FeatureCollection = geojson_str.parse().unwrap();
        assert_eq!(feature_collection.features.len(), 180);
    }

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
        assert_eq!(point.coordinates(), [125.6, 10.1]);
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
        assert_eq!(point.coordinates(), [125.6, 10.1]);
        assert_eq!(object.bbox, Some(BBox(125.0, 10.0, 126.0, 11.0)));
    }

    #[test]
    fn test_serialize_geojson_point_with_bbox() {
        let object = GeoJsonObject {
            value: GeoJsonObjectValue::Point(Point::new(Coordinate::from([125.6, 10.1]))),
            bbox: Some(BBox(125.0, 10.0, 126.0, 11.0)),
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
