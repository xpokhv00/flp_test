use dungeon_scribe::{
    generate_report, reachable_floor_size, DungeonMap, ParseError, Tile, ValidationError,
};

#[test]
fn parse_crlf_map_works() {
    let input = "#####\r\n#@X.#\r\n#####\r\n";
    let map = DungeonMap::parse(input).unwrap();

    assert_eq!(map.width(), 5);
    assert_eq!(map.height(), 3);
    assert_eq!(map.find_all(Tile::PlayerStart), vec![(1, 1)]);
    assert_eq!(map.find_all(Tile::Exit), vec![(1, 2)]);
}

#[test]
fn validate_multiple_player_starts_reports_all_positions() {
    let map = DungeonMap::parse("#####\n#@.@#\n#..X#\n#####").unwrap();

    assert_eq!(
        map.validate(),
        Err(vec![ValidationError::MultiplePlayerStarts(vec![
            (1, 1),
            (1, 3)
        ])])
    );
}

#[test]
fn reachable_counts_only_players_connected_region() {
    let map = DungeonMap::parse("#########\n#@..#..X#\n#########").unwrap();
    assert_eq!(reachable_floor_size(&map, (1, 1)), 3);
}

#[test]
fn report_lists_tiles_in_canonical_order() {
    let map = DungeonMap::parse("########\n#@.ETX+#\n#.^....#\n########").unwrap();
    let report = generate_report(&map);

    let wall = report.find("Wall:").unwrap();
    let floor = report.find("Floor:").unwrap();
    let player = report.find("PlayerStart:").unwrap();
    let enemy = report.find("Enemy:").unwrap();
    let treasure = report.find("Treasure:").unwrap();
    let exit = report.find("Exit:").unwrap();
    let door = report.find("Door:").unwrap();
    let trap = report.find("Trap:").unwrap();

    assert!(wall < floor);
    assert!(floor < player);
    assert!(player < enemy);
    assert!(enemy < treasure);
    assert!(treasure < exit);
    assert!(exit < door);
    assert!(door < trap);
}

#[test]
fn parse_unknown_tile_reports_exact_position() {
    let input = "#####\n#..?#\n#####";

    assert_eq!(
        DungeonMap::parse(input),
        Err(ParseError::UnknownTile {
            c: '?',
            row: 1,
            col: 3,
        })
    );
}

// ── Tile::is_passable ─────────────────────────────────────────────────────────

#[test]
fn wall_is_not_passable() {
    assert!(!Tile::Wall.is_passable());
}

#[test]
fn all_non_wall_tiles_are_passable() {
    for tile in [
        Tile::Floor,
        Tile::PlayerStart,
        Tile::Enemy,
        Tile::Treasure,
        Tile::Exit,
        Tile::Door,
        Tile::Trap,
    ] {
        assert!(tile.is_passable(), "{tile:?} should be passable");
    }
}

// ── Tile::from_char — all 8 valid characters ──────────────────────────────────

#[test]
fn all_tile_chars_parse_correctly() {
    assert_eq!(Tile::from_char('#'), Ok(Tile::Wall));
    assert_eq!(Tile::from_char('.'), Ok(Tile::Floor));
    assert_eq!(Tile::from_char('@'), Ok(Tile::PlayerStart));
    assert_eq!(Tile::from_char('E'), Ok(Tile::Enemy));
    assert_eq!(Tile::from_char('T'), Ok(Tile::Treasure));
    assert_eq!(Tile::from_char('X'), Ok(Tile::Exit));
    assert_eq!(Tile::from_char('+'), Ok(Tile::Door));
    assert_eq!(Tile::from_char('^'), Ok(Tile::Trap));
}

// ── DungeonMap::get ───────────────────────────────────────────────────────────

#[test]
fn get_returns_correct_tile_in_bounds() {
    let map = DungeonMap::parse("##\n#@").unwrap();
    assert_eq!(map.get((1, 1)), Some(&Tile::PlayerStart));
    assert_eq!(map.get((0, 0)), Some(&Tile::Wall));
}

#[test]
fn get_returns_none_out_of_bounds() {
    let map = DungeonMap::parse("##\n#@").unwrap();
    assert_eq!(map.get((5, 5)), None);
}

// ── Validation: NoFloor ───────────────────────────────────────────────────────

#[test]
fn validate_no_floor_detected() {
    let map = DungeonMap::parse("###\n#@X\n###").unwrap();
    let errs = map.validate().unwrap_err();
    assert!(errs.contains(&ValidationError::NoFloor));
}

#[test]
fn validate_all_walls_accumulates_three_errors() {
    // No PlayerStart, no Exit, no Floor
    let map = DungeonMap::parse("###\n###\n###").unwrap();
    let errs = map.validate().unwrap_err();
    assert!(errs.contains(&ValidationError::MissingPlayerStart));
    assert!(errs.contains(&ValidationError::NoExit));
    assert!(errs.contains(&ValidationError::NoFloor));
    assert_eq!(errs.len(), 3);
}

// ── Reachability: passable non-floor start tiles ──────────────────────────────

#[test]
fn reachable_counts_all_passable_tile_types() {
    // E, T, X, +, ^ are all passable — BFS should traverse them
    let map = DungeonMap::parse("#######\n#@ET+^#\n#######").unwrap();
    // @ E T +
    assert_eq!(reachable_floor_size(&map, (1, 1)), 5);
}

#[test]
fn reachable_from_enemy_tile() {
    let map = DungeonMap::parse("####\n#@E#\n####").unwrap();
    // starting from the Enemy tile — should reach itself and @
    assert_eq!(reachable_floor_size(&map, (1, 2)), 2);
}

// ── Report: reachable floor line ──────────────────────────────────────────────

#[test]
fn report_contains_reachable_floor_line() {
    let map = DungeonMap::parse("#######\n#@...X#\n#######").unwrap();
    let report = generate_report(&map);
    // Player at (1,1), corridor of 5 passable tiles
    assert!(report.contains("Reachable floor from player: 5"));
}

#[test]
fn report_reachable_zero_when_no_player_start() {
    let map = DungeonMap::parse("####\n#..X\n####").unwrap();
    let report = generate_report(&map);
    assert!(report.contains("Reachable floor from player: 0"));
}

// ── Report: tile count right-alignment ───────────────────────────────────────

#[test]
fn report_tile_count_right_aligned_in_field_of_4() {
    // Single-digit count: should have 3 leading spaces before the digit
    let map = DungeonMap::parse("####\n#@X#\n####").unwrap();
    let report = generate_report(&map);
    // Wall count is 10, which is 2 digits; but PlayerStart is 1 → "   1"
    assert!(report.contains("PlayerStart:      1") || report.contains("PlayerStart:    1"));
    // More precisely: label "PlayerStart:" padded to 13 + {:>4} count
    // "  PlayerStart:    1"
    assert!(report.contains("  PlayerStart:    1"));
}

// ── Report: validation error details ─────────────────────────────────────────

#[test]
fn report_shows_no_exit_error() {
    let map = DungeonMap::parse("####\n#@.#\n####").unwrap();
    let report = generate_report(&map);
    assert!(report.contains("  - No Exit found"));
}

#[test]
fn report_shows_no_floor_error() {
    let map = DungeonMap::parse("###\n#@X\n###").unwrap();
    let report = generate_report(&map);
    assert!(report.contains("  - No Floor tiles found"));
}

// ── Parse: single-row and single-column maps ─────────────────────────────────

#[test]
fn parse_single_row_all_walls() {
    let map = DungeonMap::parse("####").unwrap();
    assert_eq!(map.width(), 4);
    assert_eq!(map.height(), 1);
}

#[test]
fn parse_single_column_map() {
    let map = DungeonMap::parse("#\n#\n#").unwrap();
    assert_eq!(map.width(), 1);
    assert_eq!(map.height(), 3);
}

// ── Parse: jagged with first row shorter than later rows ─────────────────────

#[test]
fn parse_jagged_later_row_longer() {
    // Row 0 is 2 wide, row 1 is 3 wide → JaggedMap on row 1
    let result = DungeonMap::parse("##\n###");
    assert_eq!(
        result,
        Err(ParseError::JaggedMap {
            row: 1,
            expected: 2,
            found: 3,
        })
    );
}

// ── count_tiles: floor count ──────────────────────────────────────────────────

#[test]
fn count_tiles_floor_count_correct() {
    // "####\n#@X#\n####" — no floor tiles
    let map = DungeonMap::parse("####\n#@.X\n####").unwrap();
    let counts = map.count_tiles();
    assert_eq!(counts.get(&Tile::Floor), Some(&1));
}
