Implemented parsing with strict rectangular validation and exact error positions. For empty input, I used `input.trim().is_empty()` only to detect the special “all whitespace / newlines” case; individual lines are not otherwise trimmed, so spaces inside the map still correctly fail as `UnknownTile`.

For CRLF support, parsing strips only trailing `\r` from each line via `trim_end_matches('\r')`.

`validate()` accumulates all structural errors in one `Vec<ValidationError>` instead of returning early. The checks are performed in this order: missing/multiple `PlayerStart`, missing `Exit`, missing `Floor`.

`reachable_floor_size()` uses BFS with `VecDeque` and a `HashSet<Position>` for visited tiles. Neighbor generation explicitly guards `row > 0` and `col > 0` before subtraction to avoid `usize` underflow at map edges.

`generate_report()` builds a vector of lines and joins them with `"\n"` at the end. This keeps formatting deterministic and avoids accidentally adding a trailing newline. Tile lines are emitted only for tiles that actually appear, in the canonical order from the assignment.

If multiple `PlayerStart` tiles exist, the report uses the first one in row-major order for the reachable-area number. If no `PlayerStart` exists, the reachable-area number is `0`.