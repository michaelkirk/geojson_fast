use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;
use std::fmt::Formatter;
use std::ops::Index;
use std::str::FromStr;
use tiny_vec::TinyVec;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type")]
pub enum Geometry {
    Point(Point),
    LineString(LineString),
    Polygon(Polygon),
    MultiPoint(MultiPoint),
    MultiLineString(MultiLineString),
    MultiPolygon(MultiPolygon),
    GeometryCollection(GeometryCollection),
}

impl<'de> Deserialize<'de> for Geometry {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let unparsed_geometry = RawGeometry::deserialize(deserializer)?;
        unparsed_geometry.try_into().map_err(D::Error::custom)
    }
}

#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) enum Coordinates {
    ZeroDimensional(Coordinate),
    OneDimensional(Vec<Coordinate>),
    TwoDimensional(Vec<Vec<Coordinate>>),
    ThreeDimensional(Vec<Vec<Vec<Coordinate>>>),
}

impl TryFrom<RawCoordinates<'_>> for Coordinates {
    type Error = crate::Error;

    fn try_from(value: RawCoordinates) -> Result<Self, Self::Error> {
        let Some(dimensions) = value.dimensions() else {
            return Err(crate::Error::InvalidGeometry);
        };

        Ok(match dimensions {
            0 => {
                let mut input = value.get();
                let coords = parse_coordinate(&mut input)?;
                Coordinates::ZeroDimensional(coords)
            }
            1 => {
                let mut input = value.get();
                let coords = parse_1d_coordinates(&mut input)?;
                Coordinates::OneDimensional(coords)
            }
            2 => {
                let mut input = value.get();
                let coords = parse_2d_coordinates(&mut input)?;
                Coordinates::TwoDimensional(coords)
            }
            3 => {
                let mut input = value.get();
                let coords = parse_3d_coordinates(&mut input)?;
                Coordinates::ThreeDimensional(coords)
            }
            _ => return Err(crate::Error::InvalidGeometry),
        })
    }
}
impl<'de> Deserialize<'de> for Coordinates {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw_coordinates = RawCoordinates::deserialize(deserializer)?;
        raw_coordinates.try_into().map_err(D::Error::custom)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct RawGeometry {
    r#type: GeometryType,
    coordinates: Option<Coordinates>,
    geometries: Option<Vec<Geometry>>,
}

impl<'de> Deserialize<'de> for RawGeometry {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RawGeometryVisitor;
        impl<'de> Visitor<'de> for RawGeometryVisitor {
            type Value = RawGeometry;

            fn expecting(&self, _formatter: &mut Formatter) -> std::fmt::Result {
                todo!()
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut r#type: Option<GeometryType> = None;
                // non-collection Geometry
                let mut coordinates: Option<Coordinates> = None;

                // GeometryCollection
                let mut geometries: Option<Vec<Geometry>> = None;

                while let Some(next_key) = map.next_key()? {
                    match next_key {
                        "type" => r#type = Some(map.next_value()?),
                        "coordinates" => coordinates = Some(map.next_value()?),
                        "geometries" => geometries = Some(map.next_value()?),
                        _ => todo!("foreign members"),
                    }
                }
                let Some(r#type) = r#type else {
                    todo!("Type is required");
                };

                Ok(RawGeometry {
                    r#type,
                    coordinates,
                    geometries,
                })
            }
        }

        deserializer.deserialize_map(RawGeometryVisitor)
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

impl TryFrom<RawGeometry> for Geometry {
    type Error = crate::Error;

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
            RawGeometry {
                r#type: GeometryType::MultiPolygon,
                coordinates: Some(Coordinates::ThreeDimensional(coordinates)),
                geometries: None,
            } => Geometry::MultiPolygon(MultiPolygon { coordinates }),
            RawGeometry {
                r#type: GeometryType::GeometryCollection,
                coordinates: None,
                geometries: Some(geometries),
            } => Geometry::GeometryCollection(GeometryCollection { geometries }),
            _ => return Err(crate::Error::InvalidGeometry),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RawCoordinates<'a>(#[serde(borrow)] &'a RawValue);

impl RawCoordinates<'_> {
    fn get(&self) -> &str {
        self.0.get()
    }

    fn dimensions(&self) -> Option<usize> {
        let mut arrays = 0;
        for char in self.0.get().chars() {
            if char.is_whitespace() {
                continue;
            }
            if char == '[' {
                arrays += 1
            } else {
                break;
            }
        }
        if arrays == 0 { None } else { Some(arrays - 1) }
    }
}

// DFA states for parsing a coordinate "[num, num]"
#[derive(Debug, Clone, Copy, PartialEq)]
enum CoordState {
    Start,           // Expecting '[' or whitespace
    BeforeFirstNum,  // After '[', expecting first number or whitespace
    InFirstNum,      // Consuming first number
    AfterFirstNum,   // After first number, expecting ',' or whitespace
    BeforeSecondNum, // After ',', expecting second number or whitespace
    InSecondNum,     // Consuming second number
    AfterSecondNum,  // After second number, expecting ']' or whitespace
    Done,            // Successfully parsed
}

// Parse a single coordinate from input like "[125.6, 10.1]" using a DFA
// Advances the input pointer past the consumed coordinate
fn parse_coordinate(input: &mut &str) -> Result<Coordinate, crate::Error> {
    let bytes = input.as_bytes();
    let mut state = CoordState::Start;
    let mut pos = 0;

    // Track number boundaries
    let mut first_num_start = 0;
    let mut first_num_end = 0;
    let mut second_num_start = 0;
    let mut second_num_end = 0;

    while pos < bytes.len() && state != CoordState::Done {
        let b = bytes[pos];

        state = match (state, b) {
            // Start: skip whitespace, expect '['
            (CoordState::Start, b' ' | b'\t' | b'\n' | b'\r') => CoordState::Start,
            (CoordState::Start, b'[') => CoordState::BeforeFirstNum,

            // BeforeFirstNum: skip whitespace, then start number
            (CoordState::BeforeFirstNum, b' ' | b'\t' | b'\n' | b'\r') => {
                CoordState::BeforeFirstNum
            }
            (CoordState::BeforeFirstNum, b'-' | b'0'..=b'9') => {
                first_num_start = pos;
                CoordState::InFirstNum
            }

            // InFirstNum: consume number chars (digits, '.', 'e', 'E', '+', '-')
            (CoordState::InFirstNum, b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') => {
                CoordState::InFirstNum
            }
            (CoordState::InFirstNum, b' ' | b'\t' | b'\n' | b'\r') => {
                first_num_end = pos;
                CoordState::AfterFirstNum
            }
            (CoordState::InFirstNum, b',') => {
                first_num_end = pos;
                CoordState::BeforeSecondNum
            }

            // AfterFirstNum: skip whitespace, expect ','
            (CoordState::AfterFirstNum, b' ' | b'\t' | b'\n' | b'\r') => CoordState::AfterFirstNum,
            (CoordState::AfterFirstNum, b',') => CoordState::BeforeSecondNum,

            // BeforeSecondNum: skip whitespace, then start number
            (CoordState::BeforeSecondNum, b' ' | b'\t' | b'\n' | b'\r') => {
                CoordState::BeforeSecondNum
            }
            (CoordState::BeforeSecondNum, b'-' | b'0'..=b'9') => {
                second_num_start = pos;
                CoordState::InSecondNum
            }

            // InSecondNum: consume number chars
            (CoordState::InSecondNum, b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') => {
                CoordState::InSecondNum
            }
            (CoordState::InSecondNum, b' ' | b'\t' | b'\n' | b'\r') => {
                second_num_end = pos;
                CoordState::AfterSecondNum
            }
            (CoordState::InSecondNum, b']') => {
                second_num_end = pos;
                CoordState::Done
            }

            // AfterSecondNum: skip whitespace, expect ']'
            (CoordState::AfterSecondNum, b' ' | b'\t' | b'\n' | b'\r') => {
                CoordState::AfterSecondNum
            }
            (CoordState::AfterSecondNum, b']') => CoordState::Done,

            _ => return Err(crate::Error::InvalidGeometry),
        };

        pos += 1;
    }

    if state != CoordState::Done {
        return Err(crate::Error::InvalidGeometry);
    }

    // Parse the extracted number strings
    let first_num_str = &input[first_num_start..first_num_end];
    let second_num_str = &input[second_num_start..second_num_end];

    let x = f64::from_str(first_num_str).map_err(|_| crate::Error::InvalidGeometry)?;
    let y = f64::from_str(second_num_str).map_err(|_| crate::Error::InvalidGeometry)?;

    // Advance input past the consumed coordinate
    *input = &input[pos..];

    Ok(Coordinate(TinyVec::from([x, y])))
}

// Parse 1D coordinates like [[x1,y1],[x2,y2],...]
fn parse_1d_coordinates(input: &mut &str) -> Result<Vec<Coordinate>, crate::Error> {
    *input = input.trim_start();
    debug_assert!(input.starts_with('['), "TODO: handle invalid coords");
    *input = &input[1..]; // Remove opening bracket

    let mut coords = Vec::new();
    loop {
        coords.push(parse_coordinate(input)?);

        *input = input.trim_start();
        if input.starts_with(',') {
            *input = &input[1..]; // Skip comma, continue to next coordinate
        } else if input.starts_with(']') {
            *input = &input[1..]; // Remove closing bracket
            break;
        } else {
            panic!("TODO: handle invalid coords");
        }
    }
    Ok(coords)
}

// Parse 2D coordinates like [[[x1,y1],[x2,y2]],[[x3,y3],[x4,y4]],...]
fn parse_2d_coordinates(input: &mut &str) -> Result<Vec<Vec<Coordinate>>, crate::Error> {
    *input = input.trim_start();
    debug_assert!(input.starts_with('['), "TODO: handle invalid coords");
    *input = &input[1..]; // Remove opening bracket

    let mut coords = Vec::new();
    loop {
        coords.push(parse_1d_coordinates(input)?);

        *input = input.trim_start();
        if input.starts_with(',') {
            *input = &input[1..]; // Skip comma, continue to next 1D array
        } else if input.starts_with(']') {
            *input = &input[1..]; // Remove closing bracket
            break;
        } else {
            panic!("TODO: handle invalid coords");
        }
    }
    Ok(coords)
}

// Parse 3D coordinates like [[[[x1,y1],[x2,y2]],[[x3,y3],[x4,y4]]],[...],...]
fn parse_3d_coordinates(input: &mut &str) -> Result<Vec<Vec<Vec<Coordinate>>>, crate::Error> {
    *input = input.trim_start();
    debug_assert!(input.starts_with('['), "TODO: handle invalid coords");
    *input = &input[1..]; // Remove opening bracket

    let mut coords = Vec::new();
    loop {
        coords.push(parse_2d_coordinates(input)?);

        *input = input.trim_start();
        if input.starts_with(',') {
            *input = &input[1..]; // Skip comma, continue to next 2D array
        } else if input.starts_with(']') {
            *input = &input[1..]; // Remove closing bracket
            break;
        } else {
            panic!("TODO: handle invalid coords");
        }
    }
    Ok(coords)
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

    pub fn new_linestring(coordinates: Vec<[f64; 2]>) -> Self {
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

    pub fn new_multipoint(coordinates: Vec<[f64; 2]>) -> Self {
        Self::MultiPoint(MultiPoint::new(
            coordinates.into_iter().map(Coordinate::from).collect(),
        ))
    }

    pub fn new_multilinestring(coordinates: Vec<Vec<[f64; 2]>>) -> Self {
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
        let geometry = Geometry::new_point([125.6, 10.1]);

        let json = serde_json::to_value(&geometry).unwrap();
        let expected = serde_json::json!({
            "type": "Point",
            "coordinates": [125.6, 10.1]
        });

        assert_eq!(json, expected);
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
    fn test_serialize_geojson_linestring() {
        let geometry = Geometry::new_linestring(vec![[100.0, 0.0], [101.0, 1.0]]);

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

        let Geometry::LineString(line_string) = geometry else {
            panic!("Expected Coordinates::LineString, got {:?}", geometry);
        };

        assert_eq!(line_string.coordinates().len(), 2);
        assert_eq!(line_string[0], [100.0, 0.0]);
        assert_eq!(line_string[1], [101.0, 1.0]);
    }

    #[test]
    fn test_serialize_geojson_polygon() {
        let geometry = Geometry::new_polygon(vec![vec![
            [100.0, 0.0],
            [101.0, 0.0],
            [101.0, 1.0],
            [100.0, 1.0],
            [100.0, 0.0],
        ]]);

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
        let Geometry::Polygon(polygon) = geometry else {
            panic!("Expected Coordinates::Polygon, got {:?}", geometry);
        };
        assert_eq!(polygon.coordinates().len(), 1);
        assert_eq!(polygon[0].len(), 5);
        assert_eq!(polygon[0][0], [100.0, 0.0]);
    }

    #[test]
    fn test_serialize_geojson_multipoint() {
        let geometry = Geometry::new_multipoint(vec![[100.0, 0.0], [101.0, 1.0], [102.0, 2.0]]);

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

        let Geometry::MultiPoint(multi_point) = geometry else {
            panic!("Expected GeometryValue::MultiPoint, got {:?}", geometry);
        };

        assert_eq!(multi_point.coordinates().len(), 3);
        assert_eq!(multi_point[0], [100.0, 0.0]);
        assert_eq!(multi_point[1], [101.0, 1.0]);
        assert_eq!(multi_point[2], [102.0, 2.0]);
    }

    #[test]
    fn test_serialize_geojson_multilinestring() {
        let geometry = Geometry::new_multilinestring(vec![
            vec![[100.0, 0.0], [101.0, 1.0]],
            vec![[102.0, 2.0], [103.0, 3.0]],
        ]);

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
        let geometry = Geometry::new_multipolygon(vec![
            vec![vec![
                [102.0, 2.0],
                [103.0, 2.0],
                [103.0, 3.0],
                [102.0, 3.0],
                [102.0, 2.0],
            ]],
            vec![vec![
                [100.0, 0.0],
                [101.0, 0.0],
                [101.0, 1.0],
                [100.0, 1.0],
                [100.0, 0.0],
            ]],
        ]);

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
        let geometry = Geometry::new_geometrycollection(vec![
            Geometry::new_point([100.0, 0.0]),
            Geometry::new_linestring(vec![[101.0, 0.0], [102.0, 1.0]]),
        ]);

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
}
