use std::collections::HashMap;
use serde::{Deserialize, Serialize};

// Must mirror src/world/worldMap.ts WORLD_MAP exactly
pub const WORLD_MAP: &str = "\
BBBBBBBBBBBBB\n\
BGGGGGGGGGGGB\n\
BGGRRRGGGGGGB\n\
BGGGGGWWWGGGB\n\
BGGGGGWWWGGGB\n\
BGGGGGGGGGGGB\n\
BGGGRGGGGGGGB\n\
BGGGGGGGGGGGB\n\
BBBBBBBBBBBBB";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TileType {
    Grass,
    Brick,
    Rock,
    Water,
    Void,
}

impl TileType {
    pub fn is_walkable(&self) -> bool {
        matches!(self, TileType::Grass | TileType::Rock)
    }

    pub fn from_char(c: char) -> Self {
        match c {
            'G' => TileType::Grass,
            'B' => TileType::Brick,
            'R' => TileType::Rock,
            'W' => TileType::Water,
            _ => TileType::Void,
        }
    }
}

pub fn parse_world_map() -> Vec<Vec<TileType>> {
    WORLD_MAP
        .lines()
        .map(|line| line.chars().map(TileType::from_char).collect())
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentState {
    pub id: String,
    pub name: String,
    pub tile_x: i32,
    pub tile_y: i32,
    pub last_say: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub agents: HashMap<String, AgentState>,
    pub map: Vec<Vec<TileType>>,
}

impl WorldState {
    pub fn new() -> Self {
        WorldState {
            agents: HashMap::new(),
            map: parse_world_map(),
        }
    }

    pub fn is_walkable(&self, col: i32, row: i32) -> bool {
        if col < 0 || row < 0 {
            return false;
        }
        self.map
            .get(row as usize)
            .and_then(|r| r.get(col as usize))
            .map(|t| t.is_walkable())
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_world_map_dimensions() {
        let map = parse_world_map();
        assert_eq!(map.len(), 9, "expected 9 rows");
        for (i, row) in map.iter().enumerate() {
            assert_eq!(row.len(), 13, "row {i} expected 13 cols, got {}", row.len());
        }
    }

    #[test]
    fn test_corners_are_brick() {
        let ws = WorldState::new();
        assert_eq!(ws.map[0][0], TileType::Brick);
        assert_eq!(ws.map[0][12], TileType::Brick);
        assert_eq!(ws.map[8][0], TileType::Brick);
        assert_eq!(ws.map[8][12], TileType::Brick);
    }

    #[test]
    fn test_interior_is_grass() {
        let ws = WorldState::new();
        assert_eq!(ws.map[1][1], TileType::Grass);
    }

    #[test]
    fn test_is_walkable_brick() {
        let ws = WorldState::new();
        assert!(!ws.is_walkable(0, 0), "brick should not be walkable");
    }

    #[test]
    fn test_is_walkable_grass() {
        let ws = WorldState::new();
        assert!(ws.is_walkable(1, 1), "grass should be walkable");
    }

    #[test]
    fn test_is_walkable_out_of_bounds() {
        let ws = WorldState::new();
        assert!(!ws.is_walkable(100, 100));
        assert!(!ws.is_walkable(-1, 0));
    }
}
