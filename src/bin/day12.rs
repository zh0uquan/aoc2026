use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// Door order: up, down, left, right.
const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// A square grid of room names or wall tiles.
type Grid = Vec<Vec<u8>>;
/// Door-to-door steps inside one room: [from][to], `None` when no path.
///
/// A whole block is treated as one room with 4 doors. In this input every side door away
/// from a block's middle is a dead end (checked for every room and level), so only the
/// middle doors can be on a shortest path.
type Table = [[Option<u64>; 4]; 4];
/// A search state: row, column and the door of the room you are at.
type State = (usize, usize, usize);
type Queue = BinaryHeap<Reverse<(u64, State)>>;

/// One room's recursive map and mundane wall map.
#[derive(Clone, Debug)]
struct Room {
    recursive: Grid,
    mundane: Grid,
}

type Rooms = HashMap<u8, Room>;

/// Part 1 expands `T` eight times, then finds the shortest left-to-right path.
fn solve(input: &str) -> (u64, u64) {
    let rooms = parse(input);
    assert!(rooms.contains_key(&b'T'), "room T is missing");
    (shortest(&rooms, b'T', 8), 0)
}

/// Rooms are blocks of `Room "X":`, a recursive letter grid, then a wall grid. Blank lines
/// separate the pieces. Both grids must be the same odd square size, and every recursive
/// name must be defined somewhere in the input.
fn parse(input: &str) -> Rooms {
    let mut rooms = Rooms::new();
    let mut side = None;
    for (name, lines) in group_lines(input) {
        let room = parse_room(name, &lines);
        let n = room.recursive.len();
        assert!(
            side.is_none_or(|s| s == n),
            "room {} is {n} wide, expected {}",
            name as char,
            side.unwrap()
        );
        side = Some(n);
        assert!(
            rooms.insert(name, room).is_none(),
            "room {} is defined twice",
            name as char
        );
    }
    check_room_names(&rooms);
    rooms
}

/// The diagram lines that follow each `Room "X":` header, blank lines ignored.
fn group_lines(input: &str) -> Vec<(u8, Vec<&str>)> {
    let mut groups: Vec<(u8, Vec<&str>)> = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if line.starts_with("Room ") {
            groups.push((parse_header(line), Vec::new()));
        } else {
            groups
                .last_mut()
                .expect("a diagram row before any room")
                .1
                .push(line);
        }
    }
    groups
}

fn parse_room(name: u8, lines: &[&str]) -> Room {
    let n = lines.iter().map(|l| l.len()).max().unwrap_or(0);
    assert!(
        n >= 3 && n % 2 == 1,
        "room {} side must be odd and at least 3",
        name as char
    );
    assert_eq!(
        lines.len(),
        2 * n,
        "room {} has {} diagram rows, expected {}",
        name as char,
        lines.len(),
        2 * n
    );
    let mut grids = [Grid::new(), Grid::new()];
    for (i, line) in lines.iter().enumerate() {
        assert_eq!(
            line.len(),
            n,
            "room {} row {i} has {} tiles, expected {n}",
            name as char,
            line.len()
        );
        grids[usize::from(i >= n)].push(line.as_bytes().to_vec());
    }
    let [recursive, mundane] = grids;
    for row in &mundane {
        if let Some(c) = row.iter().position(|&t| t != b'#' && t != b'.') {
            panic!(
                "bad tile '{}' in mundane room {}",
                row[c] as char, name as char
            );
        }
    }
    check_doors(name, &mundane);
    Room { recursive, mundane }
}

fn check_room_names(rooms: &Rooms) {
    for (&name, room) in rooms {
        for row in &room.recursive {
            if let Some(&c) = row.iter().find(|&&c| !rooms.contains_key(&c)) {
                panic!("room {} names unknown room '{}'", name as char, c as char);
            }
        }
    }
}

fn parse_header(line: &str) -> u8 {
    let name = line
        .strip_prefix("Room \"")
        .and_then(|s| s.strip_suffix("\":"))
        .unwrap_or_else(|| panic!("bad room header {line:?}"));
    assert!(name.len() == 1, "room name {name:?} is not one character");
    name.as_bytes()[0]
}

/// Every mundane room has exactly 4 edge openings, one in the middle of each side.
fn check_doors(name: u8, walls: &Grid) {
    let n = walls.len();
    let edge = |r: usize, c: usize| r == 0 || c == 0 || r == n - 1 || c == n - 1;
    let count = (0..n)
        .flat_map(|r| (0..n).map(move |c| (r, c)))
        .filter(|&(r, c)| edge(r, c) && walls[r][c] == b'.')
        .count();
    assert_eq!(
        count, 4,
        "room {} has {count} doors, expected 4",
        name as char
    );
    let middle = (0..4)
        .map(|p| port_pos(n, p))
        .all(|(r, c)| walls[r][c] == b'.');
    assert!(
        middle,
        "room {} doors are not in the middle of its sides",
        name as char
    );
}

/// The middle tile of side `port`, in up, down, left, right order.
fn port_pos(n: usize, port: usize) -> (usize, usize) {
    let mid = n / 2;
    [(0, mid), (n - 1, mid), (mid, 0), (mid, n - 1)][port]
}

/// One search from each mundane door to every other door.
fn mundane_table(walls: &Grid) -> Table {
    let n = walls.len();
    let mut table = [[None; 4]; 4];
    for (from, row) in table.iter_mut().enumerate() {
        let start = port_pos(n, from);
        let mut dist: Vec<Vec<Option<u64>>> = vec![vec![None; n]; n];
        dist[start.0][start.1] = Some(0);
        let mut queue = VecDeque::from([start]);
        while let Some((r, c)) = queue.pop_front() {
            let d = dist[r][c].expect("queued tiles have a distance");
            for (dr, dc) in DIRS {
                let (nr, nc) = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
                if nr < n && nc < n && walls[nr][nc] == b'.' && dist[nr][nc].is_none() {
                    dist[nr][nc] = Some(d.checked_add(1).expect("path length overflows u64"));
                    queue.push_back((nr, nc));
                }
            }
        }
        for (to, cell) in row.iter_mut().enumerate() {
            let (r, c) = port_pos(n, to);
            *cell = dist[r][c];
        }
    }
    table
}

/// Every room's table one level up: search its recursive grid of the level below.
fn next_tables(rooms: &Rooms, level: &[Option<Table>]) -> Vec<Option<Table>> {
    let mut next = vec![None; 256];
    for (&name, room) in rooms {
        let n = room.recursive.len();
        let mut table = [[None; 4]; 4];
        for (from, row) in table.iter_mut().enumerate() {
            let (r, c) = port_pos(n, from);
            let dist = walk(&room.recursive, level, &[(r, c, from, 0)]);
            for (to, cell) in row.iter_mut().enumerate() {
                let (tr, tc) = port_pos(n, to);
                *cell = dist[(tr * n + tc) * 4 + to];
            }
        }
        next[name as usize] = Some(table);
    }
    next
}

/// Dijkstra over states (row, column, door) on a grid of rooms.
///
/// Inside a room, door `p` reaches door `q` at the cost its table gives. Crossing door `p`
/// enters the neighbor through its opposite door for 1 step.
fn walk(
    cells: &Grid,
    tables: &[Option<Table>],
    starts: &[(usize, usize, usize, u64)],
) -> Vec<Option<u64>> {
    let n = cells.len();
    let mut best = vec![None; n * n * 4];
    let mut queue = BinaryHeap::new();
    for &(r, c, p, d) in starts {
        best[(r * n + c) * 4 + p] = Some(d);
        queue.push(Reverse((d, (r, c, p))));
    }
    while let Some(Reverse((d, (r, c, p)))) = queue.pop() {
        if best[(r * n + c) * 4 + p] != Some(d) {
            continue;
        }
        let table = tables[cells[r][c] as usize]
            .unwrap_or_else(|| panic!("no table for room {}", cells[r][c] as char));
        for (q, &w) in table[p].iter().enumerate() {
            if let Some(w) = w {
                offer(n, &mut best, &mut queue, (r, c, q), d, w);
            }
        }
        let (dr, dc) = DIRS[p];
        let (nr, nc) = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
        if nr < n && nc < n {
            offer(n, &mut best, &mut queue, (nr, nc, p ^ 1), d, 1);
        }
    }
    best
}

/// Record `state` if reaching it in `d + step` is shorter than before.
fn offer(
    n: usize,
    best: &mut [Option<u64>],
    queue: &mut Queue,
    state: (usize, usize, usize),
    d: u64,
    step: u64,
) {
    let (r, c, p) = state;
    let nd = d.checked_add(step).expect("path length overflows u64");
    let slot = &mut best[(r * n + c) * 4 + p];
    if slot.is_none_or(|old| nd < old) {
        *slot = Some(nd);
        queue.push(Reverse((nd, state)));
    }
}

/// The shortest path across `top` after `expansions` levels of blocks.
fn shortest(rooms: &Rooms, top: u8, expansions: usize) -> u64 {
    assert!(rooms.contains_key(&top), "room {} is missing", top as char);
    let mut level = vec![None; 256];
    for (&name, room) in rooms {
        level[name as usize] = Some(mundane_table(&room.mundane));
    }
    for _ in 0..expansions {
        level = next_tables(rooms, &level);
    }
    let cells = &rooms[&top].recursive;
    let n = cells.len();
    let starts: Vec<_> = (0..n).map(|r| (r, 0, 2, 0)).collect();
    let dist = walk(cells, &level, &starts);
    (0..n)
        .filter_map(|r| dist[(r * n + n - 1) * 4 + 3])
        .min()
        .expect("no path from left to right")
}

fn main() {
    aoc2026::run(solve);
}

#[cfg(test)]
mod tests {
    use super::{DIRS, Grid, Rooms, mundane_table, parse, port_pos, shortest, solve};
    use std::collections::VecDeque;

    const EXAMPLE: &str = include_str!("../../tests/day12_example.txt");
    const TINY: &str = "Room \"T\":\n\nTTT\nTTT\nTTT\n\n#.#\n...\n#.#\n";
    const UNEVEN: &str = "Room \"T\":\n\nTTT\nTXT\nTTT\n\n#.#\n...\n#.#\n\nRoom \"X\":\n\nXXX\nXXX\nXXX\n\n#.#\n.#.\n#.#\n";

    fn rooms() -> Rooms {
        parse(EXAMPLE)
    }

    fn expanded_map(rooms: &Rooms, top: u8, expansions: usize) -> Grid {
        let mut cells = rooms[&top].recursive.clone();
        for _ in 0..expansions {
            let n = cells[0].len();
            let sub = rooms[&cells[0][0]].recursive.len();
            let mut next = vec![Vec::new(); n * sub];
            for (r, row) in cells.iter().enumerate() {
                for &name in row {
                    for (i, line) in rooms[&name].recursive.iter().enumerate() {
                        next[r * sub + i].extend_from_slice(line);
                    }
                }
            }
            cells = next;
        }
        let sub = rooms[&cells[0][0]].mundane.len();
        let mut map = vec![Vec::new(); cells.len() * sub];
        for (r, row) in cells.iter().enumerate() {
            for &name in row {
                for (i, line) in rooms[&name].mundane.iter().enumerate() {
                    map[r * sub + i].extend_from_slice(line);
                }
            }
        }
        map
    }

    fn full_bfs(map: &Grid) -> u64 {
        let (rows, cols) = (map.len(), map[0].len());
        let mut dist = vec![vec![u64::MAX; cols]; rows];
        let mut queue = VecDeque::new();
        for r in 0..rows {
            if map[r][0] == b'.' {
                dist[r][0] = 0;
                queue.push_back((r, 0));
            }
        }
        while let Some((r, c)) = queue.pop_front() {
            if c == cols - 1 {
                return dist[r][c];
            }
            for (dr, dc) in DIRS {
                let (nr, nc) = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
                if nr < rows && nc < cols && map[nr][nc] == b'.' && dist[nr][nc] == u64::MAX {
                    dist[nr][nc] = dist[r][c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
        panic!("no path")
    }

    #[test]
    fn three_by_three_rooms_are_allowed() {
        assert_eq!(parse(TINY)[&b'T'].recursive.len(), 3);
    }

    #[test]
    fn the_closest_right_door_wins() {
        let rooms = parse(UNEVEN);
        let map = expanded_map(&rooms, b'T', 0);
        assert_eq!(full_bfs(&map), 8);
        assert_eq!(shortest(&rooms, b'T', 0), 8);
    }

    #[test]
    fn example_with_no_expansion_takes_40() {
        assert_eq!(shortest(&rooms(), b'T', 0), 40);
    }

    #[test]
    fn example_with_8_expansions_takes_19472200() {
        assert_eq!(shortest(&rooms(), b'T', 8), 19_472_200);
    }

    #[test]
    fn example_solve_matches_part_1() {
        assert_eq!(solve(EXAMPLE).0, 19_472_200);
    }

    #[test]
    fn block_tables_match_full_maps_for_0_to_2_expansions() {
        let rooms = rooms();
        for level in 0..=2 {
            let map = expanded_map(&rooms, b'T', level);
            assert_eq!(
                shortest(&rooms, b'T', level),
                full_bfs(&map),
                "level {level}"
            );
        }
    }

    #[test]
    fn example_expands_to_the_sizes_in_the_puzzle() {
        let rooms = rooms();
        for (level, side) in [(0, 25), (1, 125), (2, 625)] {
            let map = expanded_map(&rooms, b'T', level);
            assert_eq!(map.len(), side);
            assert!(map.iter().all(|row| row.len() == side));
        }
    }

    #[test]
    fn port_positions_are_the_middle_of_each_side() {
        assert_eq!(port_pos(5, 0), (0, 2));
        assert_eq!(port_pos(5, 1), (4, 2));
        assert_eq!(port_pos(5, 2), (2, 0));
        assert_eq!(port_pos(5, 3), (2, 4));
    }

    #[test]
    #[should_panic(expected = "room T is missing")]
    fn missing_t_is_rejected() {
        let mut rooms = rooms();
        rooms.remove(&b'T');
        shortest(&rooms, b'T', 0);
    }

    #[test]
    #[should_panic(expected = "room T row 0 has 4 tiles, expected 5")]
    fn ragged_recursive_rows_are_rejected() {
        solve(&EXAMPLE.replacen("92tt9", "92t9", 1));
    }

    #[test]
    #[should_panic(expected = "room T row 5 has 4 tiles, expected 5")]
    fn ragged_mundane_rows_are_rejected() {
        solve(&EXAMPLE.replacen("##.##", "##.#", 1));
    }

    #[test]
    #[should_panic(expected = "room T has 11 diagram rows, expected 10")]
    fn wrong_row_count_is_rejected() {
        solve(&EXAMPLE.replacen("99t9t\n\n##.##", "99t9t\n99t9t\n\n##.##", 1));
    }

    #[test]
    #[should_panic(expected = "room T names unknown room 'x'")]
    fn unknown_room_name_is_rejected() {
        solve(&EXAMPLE.replacen("92tt9", "92tx9", 1));
    }

    #[test]
    #[should_panic(expected = "room T has 5 doors, expected 4")]
    fn an_extra_edge_door_is_rejected() {
        solve(&EXAMPLE.replacen("##.##", "#.#.#", 1));
    }

    #[test]
    #[should_panic(expected = "room T has 3 doors, expected 4")]
    fn a_missing_edge_door_is_rejected() {
        solve(&EXAMPLE.replacen("##.##", "#####", 1));
    }

    #[test]
    #[should_panic(expected = "room T doors are not in the middle of its sides")]
    fn an_off_centre_door_is_rejected() {
        solve(&EXAMPLE.replacen("##.##", "#.###", 1));
    }

    #[test]
    #[should_panic(expected = "bad tile 'x' in mundane room T")]
    fn bad_wall_tile_is_rejected() {
        solve(&EXAMPLE.replacen("..#..", "..x..", 1));
    }

    #[test]
    #[should_panic(expected = "room T is defined twice")]
    fn duplicate_room_is_rejected() {
        let first = EXAMPLE.split("\n\n\n").next().unwrap();
        solve(&format!("{EXAMPLE}\n\n{first}"));
    }

    #[test]
    fn mundane_tables_are_door_to_door_steps() {
        let t = mundane_table(&rooms()[&b'T'].mundane);
        assert_eq!(t[0], [Some(0), Some(6), Some(8), Some(4)]);
        assert_eq!(t[1], [Some(6), Some(0), Some(4), Some(4)]);
        assert_eq!(t[2], [Some(8), Some(4), Some(0), Some(6)]);
        assert_eq!(t[3], [Some(4), Some(4), Some(6), Some(0)]);
    }
}
