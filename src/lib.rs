use serde::{Deserialize, Serialize};
use tiny_vec::TinyVec;

#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Position(TinyVec<f64, 2>);

pub struct Point(Position);

impl From<[f64; 2]> for Position {
    fn from(value: [f64; 2]) -> Self {
        Self(TinyVec::from_array(value))
    }
}

impl Position {
    pub fn as_slice(&self) -> &[f64] {
        &self.0
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position() {
        let position = Position::from([1.0, 2.0]);
        assert_eq!(position.as_slice(), &[1.0, 2.0]);
    }

    #[test]
    fn test_position_serialization() {
        let pos = Position::from([125.6, 10.1]);
        let json = serde_json::to_string(&pos).unwrap();
        assert_eq!(json, "[125.6,10.1]");
    }

    #[test]
    fn test_position_deserialization() {
        let json = "[125.6,10.1]";
        let pos: Position = serde_json::from_str(json).unwrap();
        assert_eq!(pos.as_slice(), &[125.6, 10.1]);
    }
}
