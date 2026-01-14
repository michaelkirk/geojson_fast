mod feature;
mod geometry;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt::Formatter;
use std::str::FromStr;
// Re-export public types
use crate::geometry::Coordinates;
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

#[derive(Debug, Clone, PartialEq, Serialize)]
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
            Error::InvalidJson(err) => write!(f, "{}", err),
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

#[derive(Debug, Clone, PartialEq, Serialize)]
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

impl<'de> Deserialize<'de> for GeoJsonObject {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw_geojson_object = RawGeoJsonObject::deserialize(deserializer)?;
        GeoJsonObject::try_from(raw_geojson_object).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum GeoJsonObjectType {
    FeatureCollection,
    Feature,
    Point,
    LineString,
    Polygon,
    MultiPoint,
    MultiLineString,
    MultiPolygon,
    GeometryCollection,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct RawGeoJsonObject {
    r#type: GeoJsonObjectType,

    #[serde(skip_serializing_if = "Option::is_none")]
    bbox: Option<BBox>,

    // non-collection Geometry
    coordinates: Option<Coordinates>,

    // GeometryCollection
    geometries: Option<Vec<Geometry>>,

    // FeatureCollection
    features: Option<Vec<Feature>>,

    // Feature
    id: Option<FeatureId>,
    geometry: Option<Geometry>,
    properties: Option<Map>,
}

impl<'de> Deserialize<'de> for RawGeoJsonObject {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GeoJsonVisitor;
        impl<'de> Visitor<'de> for GeoJsonVisitor {
            type Value = RawGeoJsonObject;

            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                todo!()
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut r#type: Option<GeoJsonObjectType> = None;
                let mut bbox: Option<BBox> = None;

                // non-collection Geometry
                let mut coordinates: Option<Coordinates> = None;

                // GeometryCollection
                let mut geometries: Option<Vec<Geometry>> = None;

                // FeatureCollection
                let mut features: Option<Vec<Feature>> = None;

                // Feature
                let mut id: Option<FeatureId> = None;
                let mut geometry: Option<Geometry> = None;
                let mut properties: Option<Map> = None;

                while let Some(next_key) = map.next_key()? {
                    match next_key {
                        "type" => r#type = Some(map.next_value()?),
                        "bbox" => bbox = Some(map.next_value()?),
                        "coordinates" => coordinates = Some(map.next_value()?),
                        "geometries" => geometries = Some(map.next_value()?),
                        "features" => features = Some(map.next_value()?),
                        "id" => id = Some(map.next_value()?),
                        "geometry" => geometry = Some(map.next_value()?),
                        "properties" => properties = Some(map.next_value()?),
                        _ => todo!("foreign members"),
                    }
                }
                let Some(r#type) = r#type else {
                    todo!("Type is required");
                };

                Ok(RawGeoJsonObject {
                    r#type,
                    bbox,
                    coordinates,
                    geometries,
                    features,
                    id,
                    geometry,
                    properties,
                })
            }
        }

        Ok(deserializer.deserialize_map(GeoJsonVisitor)?)
    }
}

impl TryFrom<RawGeoJsonObject> for GeoJsonObject {
    type Error = Error;

    fn try_from(value: RawGeoJsonObject) -> Result<Self, Self::Error> {
        let geojson_object_value = match value {
            RawGeoJsonObject {
                r#type: GeoJsonObjectType::FeatureCollection,
                coordinates: None,
                geometries: None,
                geometry: None,
                id: None,
                properties: None,
                features: Some(features),
                ..
            } => GeoJsonObjectValue::FeatureCollection(FeatureCollection { features }),
            RawGeoJsonObject {
                r#type: GeoJsonObjectType::Feature,
                coordinates: None,
                geometries: None,
                features: None,
                id,
                geometry,
                properties,
                ..
            } => GeoJsonObjectValue::Feature(Feature {
                id,
                geometry,
                properties,
            }),
            RawGeoJsonObject {
                r#type: GeoJsonObjectType::Point,
                coordinates: Some(Coordinates::ZeroDimensional(coordinates)),
                geometries: None,
                features: None,
                id: None,
                geometry: None,
                properties: None,
                ..
            } => GeoJsonObjectValue::Point(Point::new(coordinates)),
            RawGeoJsonObject {
                r#type: GeoJsonObjectType::LineString,
                coordinates: Some(Coordinates::OneDimensional(coordinates)),
                geometries: None,
                features: None,
                id: None,
                geometry: None,
                properties: None,
                ..
            } => GeoJsonObjectValue::LineString(LineString::new(coordinates)),
            RawGeoJsonObject {
                r#type: GeoJsonObjectType::Polygon,
                coordinates: Some(Coordinates::TwoDimensional(coordinates)),
                geometries: None,
                features: None,
                id: None,
                geometry: None,
                properties: None,
                ..
            } => GeoJsonObjectValue::Polygon(Polygon::new(coordinates)),
            RawGeoJsonObject {
                r#type: GeoJsonObjectType::MultiPoint,
                coordinates: Some(Coordinates::OneDimensional(coordinates)),
                geometries: None,
                features: None,
                id: None,
                geometry: None,
                properties: None,
                ..
            } => GeoJsonObjectValue::MultiPoint(MultiPoint::new(coordinates)),
            RawGeoJsonObject {
                r#type: GeoJsonObjectType::MultiLineString,
                coordinates: Some(Coordinates::TwoDimensional(coordinates)),
                geometries: None,
                features: None,
                id: None,
                geometry: None,
                properties: None,
                ..
            } => GeoJsonObjectValue::MultiLineString(MultiLineString::new(coordinates)),
            RawGeoJsonObject {
                r#type: GeoJsonObjectType::MultiPolygon,
                coordinates: Some(Coordinates::ThreeDimensional(coordinates)),
                geometries: None,
                features: None,
                id: None,
                geometry: None,
                properties: None,
                ..
            } => GeoJsonObjectValue::MultiPolygon(MultiPolygon::new(coordinates)),
            RawGeoJsonObject {
                r#type: GeoJsonObjectType::GeometryCollection,
                coordinates: None,
                geometries: Some(geometries),
                features: None,
                id: None,
                geometry: None,
                properties: None,
                ..
            } => GeoJsonObjectValue::GeometryCollection(GeometryCollection::new(geometries)),
            // TODO: invalid Feature? FeatureCollection?
            _ => return Err(Error::InvalidGeometry),
        };

        Ok(GeoJsonObject {
            value: geojson_object_value,
            bbox: value.bbox,
        })
    }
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
