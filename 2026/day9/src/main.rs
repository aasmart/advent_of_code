enum Neighbor {
    Wall,
    Connection,
    Unknown,
}

enum Dir {
    Up,
    Down,
    Left,
    Right,
}

struct Tile {
    typ: char,
    up: Neighbor,
    down: Neighbor,
    left: Neighbor,
    right: Neighbor,
}

fn has_down_connection(tile: &Tile) -> bool {
    matches!(tile.typ, 'F' | '7' | '|')
}

fn has_up_connection(tile: &Tile) -> bool {
    matches!(tile.typ, 'L' | 'J' | '|')
}

fn has_right_connection(tile: &Tile) -> bool {
    matches!(tile.typ, 'L' | '-' | 'F')
}

fn has_left_connection(tile: &Tile) -> bool {
    matches!(tile.typ, 'J' | '-' | '7')
}

fn is_empty(tile: &Tile) -> bool {
    tile.typ == '.'
}

fn get_neighbor_connection(my_dir: Dir, tile: &Tile) -> Neighbor {
    if is_empty(tile) {
        return Neighbor::Unknown;
    }

    let can_connect = match my_dir {
        Dir::Up => has_down_connection(tile),
        Dir::Down => has_up_connection(tile),
        Dir::Left => has_right_connection(tile),
        Dir::Right => has_left_connection(tile),
    };

    if can_connect {
        Neighbor::Connection
    } else {
        Neighbor::Wall
    }
}

// conversion table
// F :: up, left = WALL || bottom right = CONN
// J :: down, right = WALL || up, left = CONN
// 7 :: up, right = WALL || down, left = CONN
// L :: down, left = WALL || up, right = CONN
// - :: up, down = WALL || left, right = CONN
// | :: left, right = WALL || up, down = CONN
fn determine_tile_type(tile: &Tile) -> Option<char> {
    assert!(tile.typ == '.');

    match (&tile.up, &tile.down, &tile.right, &tile.left) {
        (Neighbor::Wall, _, _, Neighbor::Wall)
        | (_, Neighbor::Connection, Neighbor::Connection, _) => Some('F'),
        (_, Neighbor::Wall, Neighbor::Wall, _)
        | (Neighbor::Connection, _, _, Neighbor::Connection) => Some('J'),
        (Neighbor::Wall, _, Neighbor::Wall, _)
        | (_, Neighbor::Connection, _, Neighbor::Connection) => Some('7'),
        (_, Neighbor::Wall, _, Neighbor::Wall)
        | (Neighbor::Connection, _, Neighbor::Connection, _) => Some('L'),
        (Neighbor::Wall, Neighbor::Wall, _, _)
        | (_, _, Neighbor::Connection, Neighbor::Connection) => Some('-'),
        (_, _, Neighbor::Wall, Neighbor::Wall)
        | (Neighbor::Connection, Neighbor::Connection, _, _) => Some('|'),
        _ => None,
    }
}

fn tile_typ_fabricate_time(c: char) -> u64 {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        '#' | '.' => 0,
        _ => panic!("invalid char"),
    }
}

fn update_tile(row_idx: usize, col_idx: usize, grid: &mut [Vec<Tile>]) {
    let down_neighbor = grid.get(row_idx + 1).map_or(Neighbor::Wall, |neighbor| {
        get_neighbor_connection(Dir::Down, neighbor.get(col_idx).unwrap())
    });
    let up_neighbor = row_idx
        .checked_sub(1)
        .map_or(Neighbor::Wall, |up_neighbor_idx| {
            get_neighbor_connection(Dir::Up, &grid[up_neighbor_idx][col_idx])
        });
    let left_neighbor = col_idx
        .checked_sub(1)
        .map_or(Neighbor::Wall, |left_neighbor_idx| {
            get_neighbor_connection(Dir::Left, &grid[row_idx][left_neighbor_idx])
        });
    let right_neighbor = grid[row_idx]
        .get(col_idx + 1)
        .map_or(Neighbor::Wall, |neighbor| {
            get_neighbor_connection(Dir::Right, neighbor)
        });

    let curr_tile = &mut grid[row_idx][col_idx];
    curr_tile.down = down_neighbor;
    curr_tile.up = up_neighbor;
    curr_tile.left = left_neighbor;
    curr_tile.right = right_neighbor;
}

fn dfs(row_idx: usize, col_idx: usize, grid: &mut Vec<Vec<Tile>>) {
    if !is_empty(&grid[row_idx][col_idx]) {
        return;
    }

    update_tile(row_idx, col_idx, grid);

    let tile = &mut grid[row_idx][col_idx];
    if let Some(new_type) = determine_tile_type(tile) {
        tile.typ = new_type;

        if let Some(row_idx) = row_idx.checked_sub(1) {
            dfs(row_idx, col_idx, grid)
        }
        if grid.get(row_idx + 1).is_some() {
            dfs(row_idx + 1, col_idx, grid)
        }
        if let Some(col_idx) = col_idx.checked_sub(1) {
            dfs(row_idx, col_idx, grid)
        }
        if grid[row_idx].get(col_idx + 1).is_some() {
            dfs(row_idx, col_idx + 1, grid)
        }
    }
}

fn part_1(input: &str) {
    let mut grid = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| Tile {
                    typ: c,
                    up: Neighbor::Unknown,
                    down: Neighbor::Unknown,
                    left: Neighbor::Unknown,
                    right: Neighbor::Unknown,
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<Vec<Tile>>>();

    let grid_width = grid[0].len();
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid_width {
            dfs(row_idx, col_idx, &mut grid);
        }
    }

    let mut total_score = 0;
    for (row_idx, row) in grid.iter().enumerate() {
        for (col_idx, tile) in row.iter().enumerate() {
            total_score += tile_typ_fabricate_time(tile.typ)
                * (1 + (row_idx as u64) + (1000 * (col_idx as u64)));
        }
    }

    println!("{}", total_score);
}

fn main() {
    let lines = std::io::stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<String>>()
        .join("\n");

    part_1(&lines);
}
