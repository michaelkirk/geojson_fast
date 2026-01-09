use serde::{Deserialize, Serialize};
use tiny_vec::TinyVec;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coordinate(TinyVec<f64, 2>);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Point {
    coordinates: Coordinate,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineString {
    coordinates: Vec<Coordinate>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Polygon {
    coordinates: Vec<Vec<Coordinate>>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultiPoint {
    coordinates: Vec<Coordinate>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultiLineString {
    coordinates: Vec<Vec<Coordinate>>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultiPolygon {
    coordinates: Vec<Vec<Vec<Coordinate>>>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeometryCollection {
    geometries: Vec<Geometry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

impl From<[f64; 2]> for Coordinate {
    fn from(value: [f64; 2]) -> Self {
        Self(TinyVec::from_array(value))
    }
}

impl Coordinate {
    pub fn as_slice(&self) -> &[f64] {
        &self.0
    }
}

impl Point {
    pub fn new(coordinates: Coordinate) -> Self {
        Self { coordinates }
    }

    pub fn coordinates(&self) -> &Coordinate {
        &self.coordinates
    }
}

impl LineString {
    pub fn new(coordinates: Vec<Coordinate>) -> Self {
        Self { coordinates }
    }

    pub fn coordinates(&self) -> &[Coordinate] {
        &self.coordinates
    }
}

impl Polygon {
    pub fn new(coordinates: Vec<Vec<Coordinate>>) -> Self {
        Self { coordinates }
    }

    pub fn coordinates(&self) -> &[Vec<Coordinate>] {
        &self.coordinates
    }
}

impl MultiPoint {
    pub fn new(coordinates: Vec<Coordinate>) -> Self {
        Self { coordinates }
    }

    pub fn coordinates(&self) -> &[Coordinate] {
        &self.coordinates
    }
}

impl MultiLineString {
    pub fn new(coordinates: Vec<Vec<Coordinate>>) -> Self {
        Self { coordinates }
    }

    pub fn coordinates(&self) -> &[Vec<Coordinate>] {
        &self.coordinates
    }
}

impl MultiPolygon {
    pub fn new(coordinates: Vec<Vec<Vec<Coordinate>>>) -> Self {
        Self { coordinates }
    }

    pub fn coordinates(&self) -> &[Vec<Vec<Coordinate>>] {
        &self.coordinates
    }
}

impl GeometryCollection {
    pub fn new(geometries: Vec<Geometry>) -> Self {
        Self { geometries }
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
        assert_eq!(point.coordinates().as_slice(), &[125.6, 10.1]);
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
        assert_eq!(line_string.coordinates()[0].as_slice(), &[100.0, 0.0]);
        assert_eq!(line_string.coordinates()[1].as_slice(), &[101.0, 1.0]);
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
        assert_eq!(polygon.coordinates()[0].len(), 5);
        assert_eq!(polygon.coordinates()[0][0].as_slice(), &[100.0, 0.0]);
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
        assert_eq!(multi_point.coordinates()[0].as_slice(), &[100.0, 0.0]);
        assert_eq!(multi_point.coordinates()[1].as_slice(), &[101.0, 1.0]);
        assert_eq!(multi_point.coordinates()[2].as_slice(), &[102.0, 2.0]);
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
        assert_eq!(multi_line_string.coordinates()[0].len(), 2);
        assert_eq!(
            multi_line_string.coordinates()[0][0].as_slice(),
            &[100.0, 0.0]
        );
        assert_eq!(
            multi_line_string.coordinates()[0][1].as_slice(),
            &[101.0, 1.0]
        );
        assert_eq!(multi_line_string.coordinates()[1].len(), 2);
        assert_eq!(
            multi_line_string.coordinates()[1][0].as_slice(),
            &[102.0, 2.0]
        );
        assert_eq!(
            multi_line_string.coordinates()[1][1].as_slice(),
            &[103.0, 3.0]
        );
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
        assert_eq!(multi_polygon.coordinates()[0].len(), 1);
        assert_eq!(multi_polygon.coordinates()[0][0].len(), 5);
        assert_eq!(
            multi_polygon.coordinates()[0][0][0].as_slice(),
            &[102.0, 2.0]
        );
        assert_eq!(multi_polygon.coordinates()[1].len(), 1);
        assert_eq!(multi_polygon.coordinates()[1][0].len(), 5);
        assert_eq!(
            multi_polygon.coordinates()[1][0][0].as_slice(),
            &[100.0, 0.0]
        );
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

        let Geometry::Point(point) = &geom_collection.geometries()[0] else {
            panic!("Expected first geometry to be Point");
        };
        assert_eq!(point.coordinates().as_slice(), &[100.0, 0.0]);

        let Geometry::LineString(line_string) = &geom_collection.geometries()[1] else {
            panic!("Expected second geometry to be LineString");
        };
        assert_eq!(line_string.coordinates().len(), 2);
        assert_eq!(line_string.coordinates()[0].as_slice(), &[101.0, 0.0]);
        assert_eq!(line_string.coordinates()[1].as_slice(), &[102.0, 1.0]);
    }
}
