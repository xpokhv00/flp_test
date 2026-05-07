// ============================================================
// dungeon-scribe — DungeonMap and Position
//
// The struct definition and all method signatures are provided.
// You must implement every method body that contains `todo!()`.
//
// You may add private helper methods freely.
// Do not change any public signature.
// ============================================================

use std::collections::HashMap;

use crate::error::{ParseError, ValidationError};
use crate::tile::Tile;

/// A position in the dungeon map, represented as `(row, col)`.
///
/// Both `row` and `col` are 0-based.
pub type Position = (usize, usize);

/// A successfully parsed dungeon map.
///
/// The grid is stored as a `Vec` of rows, each row being a `Vec<Tile>`.
/// `width` is the number of columns; `height` is the number of rows.
#[derive(Debug, PartialEq)]
pub struct DungeonMap {
    tiles: Vec<Vec<Tile>>,
    width: usize,
    height: usize,
}

impl DungeonMap {
    pub fn parse(input: &str) -> Result<DungeonMap, ParseError> {
        if input.trim().is_empty() {
            return Err(ParseError::EmptyInput);
        }

        let lines: Vec<&str> = input
            .lines()
            .map(|line| line.trim_end_matches('\r'))
            .collect();

        let expected_width = lines
            .first()
            .map(|line| line.chars().count())
            .ok_or(ParseError::EmptyInput)?;

        for (row, line) in lines.iter().enumerate() {
            let found = line.chars().count();
            if found != expected_width {
                return Err(ParseError::JaggedMap {
                    row,
                    expected: expected_width,
                    found,
                });
            }
        }

        let tiles: Result<Vec<Vec<Tile>>, ParseError> = lines
            .iter()
            .enumerate()
            .map(|(row, line)| {
                line.chars()
                    .enumerate()
                    .map(|(col, c)| {
                        Tile::from_char(c).map_err(|err| match err {
                            ParseError::UnknownTile { c, .. } => {
                                ParseError::UnknownTile { c, row, col }
                            }
                            other => other,
                        })
                    })
                    .collect()
            })
            .collect();

        let tiles = tiles?;
        let height = tiles.len();

        Ok(DungeonMap {
            tiles,
            width: expected_width,
            height,
        })
    }

    pub fn get(&self, pos: Position) -> Option<&Tile> {
        let (row, col) = pos;
        self.tiles.get(row).and_then(|line| line.get(col))
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn rows(&self) -> impl Iterator<Item = &Vec<Tile>> {
        self.tiles.iter()
    }

    pub fn count_tiles(&self) -> HashMap<Tile, usize> {
        let mut counts = HashMap::new();

        for tile in self.rows().flat_map(|row| row.iter()) {
            *counts.entry(*tile).or_insert(0) += 1;
        }

        counts
    }

    pub fn find_all(&self, tile: Tile) -> Vec<Position> {
        self.rows()
            .enumerate()
            .flat_map(|(row, tiles)| {
                tiles
                    .iter()
                    .enumerate()
                    .filter_map(move |(col, current)| (*current == tile).then_some((row, col)))
            })
            .collect()
    }

    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();

        let player_starts = self.find_all(Tile::PlayerStart);
        if player_starts.is_empty() {
            errors.push(ValidationError::MissingPlayerStart);
        } else if player_starts.len() > 1 {
            errors.push(ValidationError::MultiplePlayerStarts(player_starts));
        }

        if self.find_all(Tile::Exit).is_empty() {
            errors.push(ValidationError::NoExit);
        }

        if self.find_all(Tile::Floor).is_empty() {
            errors.push(ValidationError::NoFloor);
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_empty_input_returns_error() {
        assert!(DungeonMap::parse("").is_err());
    }

    #[test]
    fn parse_single_row_map() {
        let map = DungeonMap::parse("###").unwrap();
        assert_eq!(map.width(), 3);
        assert_eq!(map.height(), 1);
    }
}
