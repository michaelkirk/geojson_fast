use crate::Error;
use serde::de::{Error as DeError, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt::Formatter;
use std::ops::Index;
use tiny_vec::TinyVec;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", try_from = "RawGeometry")]
pub enum Geometry {
    Point(Point),
    LineString(LineString),
    Polygon(Polygon),
    MultiPoint(MultiPoint),
    MultiLineString(MultiLineString),
    MultiPolygon(MultiPolygon),
    GeometryCollection(GeometryCollection),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawGeometry {
    r#type: GeometryType,
    coordinates: Option<Coordinates>,
    geometries: Option<Vec<Geometry>>,
}

impl TryFrom<RawGeometry> for Geometry {
    type Error = Error;

    fn try_from(value: RawGeometry) -> Result<Self, Self::Error> {
        Ok(match value {
            RawGeometry {
                r#type: GeometryType::Point,
                coordinates: Some(Coordinates::ZeroDimensional(coordinates)),
                geometries: None,
            } => Geometry::Point(Point { coordinates }),
            RawGeometry {
                r#type: GeometryType::LineString,
                coordinates: Some(Coordinates::OneDimensional(coordinates)),
                geometries: None,
            } => Geometry::LineString(LineString { coordinates }),
            RawGeometry {
                r#type: GeometryType::Polygon,
                coordinates: Some(Coordinates::TwoDimensional(coordinates)),
                geometries: None,
            } => Geometry::Polygon(Polygon { coordinates }),
            // Empty coordinates [] deserialize as OneDimensional([])
            RawGeometry {
                r#type: GeometryType::Polygon,
                coordinates: Some(Coordinates::OneDimensional(coords)),
                geometries: None,
            } if coords.is_empty() => Geometry::Polygon(Polygon {
                coordinates: vec![],
            }),
            RawGeometry {
                r#type: GeometryType::MultiPoint,
                coordinates: Some(Coordinates::OneDimensional(coordinates)),
                geometries: None,
            } => Geometry::MultiPoint(MultiPoint { coordinates }),
            RawGeometry {
                r#type: GeometryType::MultiLineString,
                coordinates: Some(Coordinates::TwoDimensional(coordinates)),
                geometries: None,
            } => Geometry::MultiLineString(MultiLineString { coordinates }),
            // Empty coordinates [] deserialize as OneDimensional([])
            RawGeometry {
                r#type: GeometryType::MultiLineString,
                coordinates: Some(Coordinates::OneDimensional(coords)),
                geometries: None,
            } if coords.is_empty() => Geometry::MultiLineString(MultiLineString {
                coordinates: vec![],
            }),
            RawGeometry {
                r#type: GeometryType::MultiPolygon,
                coordinates: Some(Coordinates::ThreeDimensional(coordinates)),
                geometries: None,
            } => Geometry::MultiPolygon(MultiPolygon { coordinates }),
            // Empty coordinates [] deserialize as OneDimensional([])
            RawGeometry {
                r#type: GeometryType::MultiPolygon,
                coordinates: Some(Coordinates::OneDimensional(coords)),
                geometries: None,
            } if coords.is_empty() => Geometry::MultiPolygon(MultiPolygon {
                coordinates: vec![],
            }),
            RawGeometry {
                r#type: GeometryType::GeometryCollection,
                coordinates: None,
                geometries: Some(geometries),
            } => Geometry::GeometryCollection(GeometryCollection { geometries }),
            _ => return Err(Error::InvalidGeometry),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum GeometryType {
    Point,
    LineString,
    Polygon,
    MultiPoint,
    MultiLineString,
    MultiPolygon,
    GeometryCollection,
}

#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub(crate) enum Coordinates {
    ZeroDimensional(Coordinate),
    OneDimensional(Vec<Coordinate>),
    TwoDimensional(Vec<Vec<Coordinate>>),
    ThreeDimensional(Vec<Vec<Vec<Coordinate>>>),
}

/// Intermediate recursive representation for parsing nested coordinate arrays.
/// This separates parsing from dimensionality detection, making the code simpler.
#[derive(Debug, Clone)]
enum ParsedCoords {
    /// A single coordinate: [x, y] or [x, y, z]
    Coord(Coordinate),
    /// A nested array of coordinates or further nested arrays
    Nested(Vec<ParsedCoords>),
}

impl<'de> Deserialize<'de> for ParsedCoords {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ParsedCoordsVisitor;

        impl<'de> Visitor<'de> for ParsedCoordsVisitor {
            type Value = ParsedCoords;

            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                formatter.write_str("a coordinate or nested coordinate array")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                // Peek at first element to determine if this is a coordinate (floats) or nested array
                let Some(first) = seq.next_element::<CoordElement>()? else {
                    // Empty array - treat as empty nested array
                    return Ok(ParsedCoords::Nested(vec![]));
                };

                match first {
                    CoordElement::Float(x) => {
                        // This is a coordinate array [x, y, ...]
                        let mut coords = TinyVec::<f64, 2>::new();
                        coords.push(x);
                        while let Some(CoordElement::Float(v)) = seq.next_element()? {
                            coords.push(v);
                        }
                        Ok(ParsedCoords::Coord(Coordinate::from(coords)))
                    }
                    CoordElement::Nested(first_nested) => {
                        // This is a nested array [[...], [...], ...]
                        let mut children = vec![first_nested];
                        while let Some(child) = seq.next_element()? {
                            children.push(child);
                        }
                        Ok(ParsedCoords::Nested(children))
                    }
                }
            }
        }

        deserializer.deserialize_seq(ParsedCoordsVisitor)
    }
}

/// Helper enum to peek at the first element and determine array type
#[derive(Debug)]
enum CoordElement {
    Float(f64),
    Nested(ParsedCoords),
}

impl<'de> Deserialize<'de> for CoordElement {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CoordElementVisitor;

        impl<'de> Visitor<'de> for CoordElementVisitor {
            type Value = CoordElement;

            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                formatter.write_str("a number or array")
            }

            fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E> {
                Ok(CoordElement::Float(v as f64))
            }

            fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E> {
                Ok(CoordElement::Float(v as f64))
            }

            fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E> {
                Ok(CoordElement::Float(v))
            }

            fn visit_seq<A>(self, seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                // Delegate to ParsedCoords deserializer
                ParsedCoordsVisitor.visit_seq(seq).map(CoordElement::Nested)
            }
        }

        // Re-use the visitor from ParsedCoords
        struct ParsedCoordsVisitor;

        impl<'de> Visitor<'de> for ParsedCoordsVisitor {
            type Value = ParsedCoords;

            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                formatter.write_str("a coordinate or nested coordinate array")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let Some(first) = seq.next_element::<CoordElement>()? else {
                    return Ok(ParsedCoords::Nested(vec![]));
                };

                match first {
                    CoordElement::Float(x) => {
                        let mut coords = TinyVec::<f64, 2>::new();
                        coords.push(x);
                        while let Some(CoordElement::Float(v)) = seq.next_element()? {
                            coords.push(v);
                        }
                        Ok(ParsedCoords::Coord(Coordinate::from(coords)))
                    }
                    CoordElement::Nested(first_nested) => {
                        let mut children = vec![first_nested];
                        while let Some(child) = seq.next_element()? {
                            children.push(child);
                        }
                        Ok(ParsedCoords::Nested(children))
                    }
                }
            }
        }

        deserializer.deserialize_any(CoordElementVisitor)
    }
}

impl TryFrom<ParsedCoords> for Coordinates {
    type Error = Error;

    fn try_from(parsed: ParsedCoords) -> Result<Self, Self::Error> {
        match parsed {
            // [x, y] -> ZeroDimensional (Point)
            ParsedCoords::Coord(c) => Ok(Coordinates::ZeroDimensional(c)),

            ParsedCoords::Nested(arr) => {
                if arr.is_empty() {
                    // Empty array [] -> default to OneDimensional
                    // TryFrom<RawGeometry> handles type-specific empty conversions
                    return Ok(Coordinates::OneDimensional(vec![]));
                }

                // Check first element to determine structure
                match &arr[0] {
                    // [[x,y], [x,y], ...] -> OneDimensional (LineString)
                    ParsedCoords::Coord(_) => {
                        let coords: Result<Vec<_>, _> = arr
                            .into_iter()
                            .map(|p| match p {
                                ParsedCoords::Coord(c) => Ok(c),
                                ParsedCoords::Nested(_) => Err(Error::InvalidGeometry),
                            })
                            .collect();
                        Ok(Coordinates::OneDimensional(coords?))
                    }

                    // [[[x,y], ...], ...] or [[[[x,y], ...], ...], ...]
                    ParsedCoords::Nested(inner) => {
                        if inner.is_empty() || matches!(inner[0], ParsedCoords::Coord(_)) {
                            // [[[x,y], ...], ...] -> TwoDimensional (Polygon)
                            let rings: Result<Vec<Vec<_>>, _> = arr
                                .into_iter()
                                .map(|ring| match ring {
                                    ParsedCoords::Nested(coords) => coords
                                        .into_iter()
                                        .map(|p| match p {
                                            ParsedCoords::Coord(c) => Ok(c),
                                            ParsedCoords::Nested(_) => Err(Error::InvalidGeometry),
                                        })
                                        .collect(),
                                    ParsedCoords::Coord(_) => Err(Error::InvalidGeometry),
                                })
                                .collect();
                            Ok(Coordinates::TwoDimensional(rings?))
                        } else {
                            // [[[[x,y], ...], ...], ...] -> ThreeDimensional (MultiPolygon)
                            let polygons: Result<Vec<Vec<Vec<_>>>, _> = arr
                                .into_iter()
                                .map(|polygon| match polygon {
                                    ParsedCoords::Nested(rings) => rings
                                        .into_iter()
                                        .map(|ring| match ring {
                                            ParsedCoords::Nested(coords) => coords
                                                .into_iter()
                                                .map(|p| match p {
                                                    ParsedCoords::Coord(c) => Ok(c),
                                                    ParsedCoords::Nested(_) => {
                                                        Err(Error::InvalidGeometry)
                                                    }
                                                })
                                                .collect(),
                                            ParsedCoords::Coord(_) => Err(Error::InvalidGeometry),
                                        })
                                        .collect(),
                                    ParsedCoords::Coord(_) => Err(Error::InvalidGeometry),
                                })
                                .collect();
                            Ok(Coordinates::ThreeDimensional(polygons?))
                        }
                    }
                }
            }
        }
    }
}

impl<'de> Deserialize<'de> for Coordinates {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let parsed = ParsedCoords::deserialize(deserializer)?;
        parsed.try_into().map_err(DeError::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coordinate(TinyVec<f64, 2>);

impl Index<usize> for Coordinate {
    type Output = f64;
    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl From<[f64; 2]> for Coordinate {
    fn from(value: [f64; 2]) -> Self {
        let result = Self(value.into());
        debug_assert!(result.0.lives_on_stack());
        debug_assert_eq!(result.0.capacity(), 2);
        result
    }
}

impl From<TinyVec<f64, 2>> for Coordinate {
    fn from(value: TinyVec<f64, 2>) -> Self {
        let result = Self(value);
        debug_assert!(result.0.lives_on_stack());
        debug_assert_eq!(result.0.capacity(), 2);
        result
    }
}

impl PartialEq<&[f64]> for Coordinate {
    fn eq(&self, other: &&[f64]) -> bool {
        self.0 == *other
    }
}

impl<const N: usize> PartialEq<[f64; N]> for Coordinate {
    fn eq(&self, other: &[f64; N]) -> bool {
        if N != 2 {
            return false;
        }
        self.0[0] == other[0] && self.0[1] == other[1]
    }
}

impl<const N: usize> PartialEq<[f64; N]> for &Coordinate {
    fn eq(&self, other: &[f64; N]) -> bool {
        *self == other
    }
}

impl Coordinate {
    pub fn as_slice(&self) -> &[f64] {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct Point {
    coordinates: Coordinate,
    // #[serde(flatten, skip_serializing_if = "Option::is_none")]
    // foreign_members: Option<Map>,
}

impl Index<usize> for Point {
    type Output = f64;
    fn index(&self, index: usize) -> &Self::Output {
        &self.coordinates[index]
    }
}

impl Point {
    pub fn new(coordinates: Coordinate) -> Self {
        Self {
            coordinates,
            // foreign_members: None,
        }
    }

    pub fn coordinates(&self) -> &Coordinate {
        &self.coordinates
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct LineString {
    coordinates: Vec<Coordinate>,
    // #[serde(flatten, skip_serializing_if = "Option::is_none")]
    // foreign_members: Option<Map>,
}

impl Index<usize> for LineString {
    type Output = Coordinate;
    fn index(&self, index: usize) -> &Self::Output {
        self.coordinates.index(index)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct Polygon {
    coordinates: Vec<Vec<Coordinate>>,
    // #[serde(flatten, skip_serializing_if = "Option::is_none")]
    // foreign_members: Option<Map>,
}

impl Index<usize> for Polygon {
    type Output = Vec<Coordinate>;
    fn index(&self, index: usize) -> &Self::Output {
        self.coordinates.index(index)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct MultiPoint {
    coordinates: Vec<Coordinate>,
    // #[serde(flatten, skip_serializing_if = "Option::is_none")]
    // foreign_members: Option<Map>,
}

impl Index<usize> for MultiPoint {
    type Output = Coordinate;
    fn index(&self, index: usize) -> &Self::Output {
        self.coordinates.index(index)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct MultiLineString {
    coordinates: Vec<Vec<Coordinate>>,
    // #[serde(flatten, skip_serializing_if = "Option::is_none")]
    // foreign_members: Option<Map>,
}

impl Index<usize> for MultiLineString {
    type Output = Vec<Coordinate>;
    fn index(&self, index: usize) -> &Self::Output {
        self.coordinates.index(index)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct MultiPolygon {
    coordinates: Vec<Vec<Vec<Coordinate>>>,
    // #[serde(flatten, skip_serializing_if = "Option::is_none")]
    // foreign_members: Option<Map>,
}

impl Index<usize> for MultiPolygon {
    type Output = Vec<Vec<Coordinate>>;
    fn index(&self, index: usize) -> &Self::Output {
        self.coordinates.index(index)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub struct GeometryCollection {
    geometries: Vec<Geometry>,
    // #[serde(flatten, skip_serializing_if = "Option::is_none")]
    // foreign_members: Option<Map>,
}

impl Index<usize> for GeometryCollection {
    type Output = Geometry;
    fn index(&self, index: usize) -> &Self::Output {
        self.geometries.index(index)
    }
}

impl LineString {
    pub fn new(coordinates: Vec<Coordinate>) -> Self {
        Self {
            coordinates,
            // foreign_members: None,
        }
    }

    pub fn coordinates(&self) -> &[Coordinate] {
        &self.coordinates
    }
}

impl Polygon {
    pub fn new(coordinates: Vec<Vec<Coordinate>>) -> Self {
        Self {
            coordinates,
            // foreign_members: None,
        }
    }

    pub fn coordinates(&self) -> &[Vec<Coordinate>] {
        &self.coordinates
    }
}

impl MultiPoint {
    pub fn new(coordinates: Vec<Coordinate>) -> Self {
        Self {
            coordinates,
            // foreign_members: None,
        }
    }

    pub fn coordinates(&self) -> &[Coordinate] {
        &self.coordinates
    }
}

impl MultiLineString {
    pub fn new(coordinates: Vec<Vec<Coordinate>>) -> Self {
        Self {
            coordinates,
            // foreign_members: None,
        }
    }

    pub fn coordinates(&self) -> &[Vec<Coordinate>] {
        &self.coordinates
    }
}

impl MultiPolygon {
    pub fn new(coordinates: Vec<Vec<Vec<Coordinate>>>) -> Self {
        Self {
            coordinates,
            // foreign_members: None,
        }
    }

    pub fn coordinates(&self) -> &[Vec<Vec<Coordinate>>] {
        &self.coordinates
    }
}

impl GeometryCollection {
    pub fn new(geometries: Vec<Geometry>) -> Self {
        Self {
            geometries,
            // foreign_members: None,
        }
    }

    pub fn geometries(&self) -> &[Geometry] {
        &self.geometries
    }
}

impl Geometry {
    pub fn new_point(coordinates: [f64; 2]) -> Self {
        Self::Point(Point::new(Coordinate::from(coordinates)))
    }

    pub fn new_line_string(coordinates: Vec<[f64; 2]>) -> Self {
        Self::LineString(LineString::new(
            coordinates.into_iter().map(Coordinate::from).collect(),
        ))
    }

    pub fn new_polygon(coordinates: Vec<Vec<[f64; 2]>>) -> Self {
        Self::Polygon(Polygon::new(
            coordinates
                .into_iter()
                .map(|ring| ring.into_iter().map(Coordinate::from).collect())
                .collect(),
        ))
    }

    pub fn new_multi_point(coordinates: Vec<[f64; 2]>) -> Self {
        Self::MultiPoint(MultiPoint::new(
            coordinates.into_iter().map(Coordinate::from).collect(),
        ))
    }

    pub fn new_multi_line_string(coordinates: Vec<Vec<[f64; 2]>>) -> Self {
        Self::MultiLineString(MultiLineString::new(
            coordinates
                .into_iter()
                .map(|line| line.into_iter().map(Coordinate::from).collect())
                .collect(),
        ))
    }

    pub fn new_multipolygon(coordinates: Vec<Vec<Vec<[f64; 2]>>>) -> Self {
        Self::MultiPolygon(MultiPolygon::new(
            coordinates
                .into_iter()
                .map(|polygon| {
                    polygon
                        .into_iter()
                        .map(|ring| ring.into_iter().map(Coordinate::from).collect())
                        .collect()
                })
                .collect(),
        ))
    }

    pub fn new_geometrycollection(geometries: Vec<Geometry>) -> Self {
        Self::GeometryCollection(GeometryCollection::new(geometries))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod unparsed_geometry {
        use super::*;

        #[test]
        fn test_parse_geojson_point() {
            let json = r#"
            {
                "type": "Point",
                "coordinates": [125.6,      10.1]
            }
            "#;

            let geometry: RawGeometry =
                serde_json::from_str(json).expect("Failed to parse Geometry");

            assert_eq!(geometry.r#type, GeometryType::Point);
            assert_eq!(
                geometry.coordinates,
                Some(Coordinates::ZeroDimensional(Coordinate::from([
                    125.6, 10.1
                ])))
            );
        }

        #[test]
        fn test_parse_geojson_line_string() {
            let json = r#"
            {
                "type": "LineString",
                "coordinates": [
                    [100.0, 0.0],
                    [101.0, 1.0]
                ]
            }
            "#;

            let geometry: RawGeometry =
                serde_json::from_str(json).expect("Failed to parse Geometry");

            assert_eq!(geometry.r#type, GeometryType::LineString);
            let expected = vec![
                Coordinate::from([100.0, 0.0]),
                Coordinate::from([101.0, 1.0]),
            ];
            assert_eq!(
                geometry.coordinates,
                Some(Coordinates::OneDimensional(expected))
            );
        }
    }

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
        let expected = serde_json::json!({
            "type": "Point",
            "coordinates": [125.6, 10.1]
        });
        let point = Point::new(Coordinate::from([125.6, 10.1]));
        assert_eq!(serde_json::to_value(&point).unwrap(), expected);

        let geometry = Geometry::Point(point);
        assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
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

        let Geometry::Point(point) = geometry else {
            panic!("Expected Coordinates::Point, got {:?}", geometry);
        };
        // assert!(point.coordinates.0.lives_on_stack());
        assert_eq!(point.coordinates(), [125.6, 10.1]);
    }

    #[test]
    fn test_serialize_geojson_line_string() {
        let expected = serde_json::json!({
            "type": "LineString",
            "coordinates": [
                [100.0, 0.0],
                [101.0, 1.0]
            ]
        });
        let line_string = LineString::new(vec![
            Coordinate::from([100.0, 0.0]),
            Coordinate::from([101.0, 1.0]),
        ]);
        assert_eq!(serde_json::to_value(&line_string).unwrap(), expected);

        let geometry = Geometry::LineString(line_string);
        assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
    }
    #[test]
    fn test_parse_geojson_line_string() {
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

        let Geometry::LineString(line_string) = geometry else {
            panic!("Expected Coordinates::LineString, got {:?}", geometry);
        };

        assert_eq!(line_string.coordinates().len(), 2);
        assert_eq!(line_string[0], [100.0, 0.0]);
        assert_eq!(line_string[1], [101.0, 1.0]);
    }

    #[test]
    fn test_serialize_geojson_polygon() {
        let expected = serde_json::json!({
            "type": "Polygon",
            "coordinates": [
                [[100.0, 0.0], [101.0, 0.0], [101.0, 1.0], [100.0, 1.0], [100.0, 0.0]]
            ]
        });
        let polygon = Polygon::new(vec![vec![
            Coordinate::from([100.0, 0.0]),
            Coordinate::from([101.0, 0.0]),
            Coordinate::from([101.0, 1.0]),
            Coordinate::from([100.0, 1.0]),
            Coordinate::from([100.0, 0.0]),
        ]]);
        assert_eq!(serde_json::to_value(&polygon).unwrap(), expected);

        let geometry = Geometry::Polygon(polygon);
        assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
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
        let Geometry::Polygon(polygon) = geometry else {
            panic!("Expected Coordinates::Polygon, got {:?}", geometry);
        };
        assert_eq!(polygon.coordinates().len(), 1);
        assert_eq!(polygon[0].len(), 5);
        assert_eq!(polygon[0][0], [100.0, 0.0]);
    }

    #[test]
    fn test_serialize_geojson_multi_point() {
        let expected = serde_json::json!({
            "type": "MultiPoint",
            "coordinates": [
                [100.0, 0.0],
                [101.0, 1.0],
                [102.0, 2.0]
            ]
        });
        let multi_point = MultiPoint::new(vec![
            Coordinate::from([100.0, 0.0]),
            Coordinate::from([101.0, 1.0]),
            Coordinate::from([102.0, 2.0]),
        ]);
        assert_eq!(serde_json::to_value(&multi_point).unwrap(), expected);

        let geometry = Geometry::MultiPoint(multi_point);
        assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
    }

    #[test]
    fn test_parse_geojson_multi_point() {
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

        let Geometry::MultiPoint(multi_point) = geometry else {
            panic!("Expected GeometryValue::MultiPoint, got {:?}", geometry);
        };

        assert_eq!(multi_point.coordinates().len(), 3);
        assert_eq!(multi_point[0], [100.0, 0.0]);
        assert_eq!(multi_point[1], [101.0, 1.0]);
        assert_eq!(multi_point[2], [102.0, 2.0]);
    }

    #[test]
    fn test_serialize_geojson_multi_line_string() {
        let expected = serde_json::json!({
            "type": "MultiLineString",
            "coordinates": [
                [[100.0, 0.0], [101.0, 1.0]],
                [[102.0, 2.0], [103.0, 3.0]]
            ]
        });
        let multi_line_string = MultiLineString::new(vec![
            vec![
                Coordinate::from([100.0, 0.0]),
                Coordinate::from([101.0, 1.0]),
            ],
            vec![
                Coordinate::from([102.0, 2.0]),
                Coordinate::from([103.0, 3.0]),
            ],
        ]);
        assert_eq!(serde_json::to_value(&multi_line_string).unwrap(), expected);

        let geometry = Geometry::MultiLineString(multi_line_string);
        assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
    }

    #[test]
    fn test_parse_geojson_multi_line_string() {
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

        let Geometry::MultiLineString(multi_line_string) = geometry else {
            panic!(
                "Expected GeometryValue::MultiLineString, got {:?}",
                geometry
            );
        };

        assert_eq!(multi_line_string.coordinates().len(), 2);
        assert_eq!(multi_line_string[0].len(), 2);
        assert_eq!(multi_line_string[0][0], [100.0, 0.0]);
        assert_eq!(multi_line_string[0][1], [101.0, 1.0]);
        assert_eq!(multi_line_string[1].len(), 2);
        assert_eq!(multi_line_string[1][0], [102.0, 2.0]);
        assert_eq!(multi_line_string[1][1], [103.0, 3.0]);
    }

    #[test]
    fn test_serialize_geojson_multipolygon() {
        let expected = serde_json::json!({
            "type": "MultiPolygon",
            "coordinates": [
                [[[102.0, 2.0], [103.0, 2.0], [103.0, 3.0], [102.0, 3.0], [102.0, 2.0]]],
                [[[100.0, 0.0], [101.0, 0.0], [101.0, 1.0], [100.0, 1.0], [100.0, 0.0]]]
            ]
        });
        let multi_polygon = MultiPolygon::new(vec![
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
        ]);
        assert_eq!(serde_json::to_value(&multi_polygon).unwrap(), expected);

        let geometry = Geometry::MultiPolygon(multi_polygon);
        assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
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

        let Geometry::MultiPolygon(multi_polygon) = geometry else {
            panic!("Expected GeometryValue::MultiPolygon, got {:?}", geometry);
        };

        assert_eq!(multi_polygon.coordinates().len(), 2);
        assert_eq!(multi_polygon[0].len(), 1);
        assert_eq!(multi_polygon[0][0].len(), 5);
        assert_eq!(multi_polygon[0][0][0], [102.0, 2.0]);
        assert_eq!(multi_polygon[1].len(), 1);
        assert_eq!(multi_polygon[1][0].len(), 5);
        assert_eq!(multi_polygon[1][0][0], [100.0, 0.0]);
    }

    #[test]
    fn test_serialize_geojson_geometrycollection() {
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
        let geom_collection = GeometryCollection::new(vec![
            Geometry::new_point([100.0, 0.0]),
            Geometry::new_line_string(vec![[101.0, 0.0], [102.0, 1.0]]),
        ]);
        assert_eq!(serde_json::to_value(&geom_collection).unwrap(), expected);

        let geometry = Geometry::GeometryCollection(geom_collection);
        assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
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

        let Geometry::GeometryCollection(geom_collection) = geometry else {
            panic!(
                "Expected GeometryValue::GeometryCollection, got {:?}",
                geometry
            );
        };

        assert_eq!(geom_collection.geometries().len(), 2);

        let Geometry::Point(point) = &geom_collection[0] else {
            panic!("Expected first geometry to be Point");
        };
        assert_eq!(point.coordinates(), [100.0, 0.0]);

        let Geometry::LineString(line_string) = &geom_collection[1] else {
            panic!("Expected second geometry to be LineString");
        };
        assert_eq!(line_string.coordinates().len(), 2);
        assert_eq!(line_string[0], [101.0, 0.0]);
        assert_eq!(line_string[1], [102.0, 1.0]);
    }

    #[test]
    fn test_point_construction() {
        let Geometry::Point(pt_2d) = Geometry::new_point([0.0, 1.0]) else {
            panic!("Expected Point geometry");
        };
        assert_eq!(*pt_2d.coordinates(), [0.0, 1.0]);
    }

    mod empty_geometries {
        use super::*;

        #[test]
        fn test_parse_empty_line_string() {
            let json = r#"{"type": "LineString", "coordinates": []}"#;
            let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");
            let Geometry::LineString(line_string) = geometry else {
                panic!("Expected LineString, got {:?}", geometry);
            };
            assert!(line_string.coordinates().is_empty());
        }

        #[test]
        fn test_parse_empty_polygon() {
            let json = r#"{"type": "Polygon", "coordinates": []}"#;
            let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");
            let Geometry::Polygon(polygon) = geometry else {
                panic!("Expected Polygon, got {:?}", geometry);
            };
            assert!(polygon.coordinates().is_empty());
        }

        #[test]
        fn test_parse_empty_multi_point() {
            let json = r#"{"type": "MultiPoint", "coordinates": []}"#;
            let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");
            let Geometry::MultiPoint(multi_point) = geometry else {
                panic!("Expected MultiPoint, got {:?}", geometry);
            };
            assert!(multi_point.coordinates().is_empty());
        }

        #[test]
        fn test_parse_empty_multi_line_string() {
            let json = r#"{"type": "MultiLineString", "coordinates": []}"#;
            let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");
            let Geometry::MultiLineString(multi_line_string) = geometry else {
                panic!("Expected MultiLineString, got {:?}", geometry);
            };
            assert!(multi_line_string.coordinates().is_empty());
        }

        #[test]
        fn test_parse_empty_multi_polygon() {
            let json = r#"{"type": "MultiPolygon", "coordinates": []}"#;
            let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");
            let Geometry::MultiPolygon(multi_polygon) = geometry else {
                panic!("Expected MultiPolygon, got {:?}", geometry);
            };
            assert!(multi_polygon.coordinates().is_empty());
        }

        #[test]
        fn test_parse_empty_geometry_collection() {
            let json = r#"{"type": "GeometryCollection", "geometries": []}"#;
            let geometry: Geometry = serde_json::from_str(json).expect("Failed to parse Geometry");
            let Geometry::GeometryCollection(geom_collection) = geometry else {
                panic!("Expected GeometryCollection, got {:?}", geometry);
            };
            assert!(geom_collection.geometries().is_empty());
        }

        #[test]
        fn test_serialize_empty_line_string() {
            let expected = serde_json::json!({"type": "LineString", "coordinates": []});
            let line_string = LineString::new(vec![]);
            assert_eq!(serde_json::to_value(&line_string).unwrap(), expected);

            let geometry = Geometry::LineString(line_string);
            assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
        }

        #[test]
        fn test_serialize_empty_polygon() {
            let expected = serde_json::json!({"type": "Polygon", "coordinates": []});
            let polygon = Polygon::new(vec![]);
            assert_eq!(serde_json::to_value(&polygon).unwrap(), expected);

            let geometry = Geometry::Polygon(polygon);
            assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
        }

        #[test]
        fn test_serialize_empty_multi_point() {
            let expected = serde_json::json!({"type": "MultiPoint", "coordinates": []});
            let multi_point = MultiPoint::new(vec![]);
            assert_eq!(serde_json::to_value(&multi_point).unwrap(), expected);

            let geometry = Geometry::MultiPoint(multi_point);
            assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
        }

        #[test]
        fn test_serialize_empty_multi_line_string() {
            let expected = serde_json::json!({"type": "MultiLineString", "coordinates": []});
            let multi_line_string = MultiLineString::new(vec![]);
            assert_eq!(serde_json::to_value(&multi_line_string).unwrap(), expected);

            let geometry = Geometry::MultiLineString(multi_line_string);
            assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
        }

        #[test]
        fn test_serialize_empty_multi_polygon() {
            let expected = serde_json::json!({"type": "MultiPolygon", "coordinates": []});
            let multi_polygon = MultiPolygon::new(vec![]);
            assert_eq!(serde_json::to_value(&multi_polygon).unwrap(), expected);

            let geometry = Geometry::MultiPolygon(multi_polygon);
            assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
        }

        #[test]
        fn test_serialize_empty_geometry_collection() {
            let expected = serde_json::json!({"type": "GeometryCollection", "geometries": []});
            let geom_collection = GeometryCollection::new(vec![]);
            assert_eq!(serde_json::to_value(&geom_collection).unwrap(), expected);

            let geometry = Geometry::GeometryCollection(geom_collection);
            assert_eq!(serde_json::to_value(&geometry).unwrap(), expected);
        }
    }
}
