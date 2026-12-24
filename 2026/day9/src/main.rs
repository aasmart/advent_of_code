use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone)]
enum Neighbor {
    Wall,
    Connection,
    Unknown,
}

type Direction = (isize, isize);
const DOWN: Direction = (1, 0);
const UP: Direction = (-1, 0);
const LEFT: Direction = (0, -1);
const RIGHT: Direction = (0, 1);

const ALL_DIRS: [Direction; 4] = [UP, DOWN, LEFT, RIGHT];

const MOVEMENT_TILES: [char; 6] = ['7', 'L', 'F', 'J', '|', '-'];

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
struct Pos {
    row_idx: usize,
    col_idx: usize,
}

impl Pos {
    fn move_in_dir_within_grid<T>(&self, dir: Direction, grid: &[Vec<T>]) -> Option<Self> {
        let row_idx = self
            .row_idx
            .checked_add_signed(dir.0)
            .filter(|&row_idx| row_idx < grid.len());
        let col_idx = self
            .col_idx
            .checked_add_signed(dir.1)
            .filter(|&col_idx| col_idx < grid[0].len());

        if let Some(row_idx) = row_idx
            && let Some(col_idx) = col_idx
        {
            return Some(Self { row_idx, col_idx });
        }

        None
    }

    fn index_into<'a, T>(&self, grid: &'a [Vec<T>]) -> &'a T {
        &grid[self.row_idx][self.col_idx]
    }

    fn index_into_mut<'a, T>(&self, grid: &'a mut [Vec<T>]) -> &'a mut T {
        &mut grid[self.row_idx][self.col_idx]
    }
}

#[derive(Clone)]
struct Tile {
    typ: char,
    up: Neighbor,
    down: Neighbor,
    left: Neighbor,
    right: Neighbor,
}

fn is_empty(tile: &Tile) -> bool {
    tile.typ == '.'
}

fn reverse_direction(dir: &Direction) -> Direction {
    match *dir {
        LEFT => RIGHT,
        RIGHT => LEFT,
        UP => DOWN,
        DOWN => UP,
        _ => panic!("rip"),
    }
}

fn follow_tile_in_dir(dir: &Direction, tile_typ: char) -> Option<Direction> {
    match tile_typ {
        'F' => match *dir {
            UP => Some(RIGHT),
            LEFT => Some(DOWN),
            _ => None,
        },
        '7' => match *dir {
            UP => Some(LEFT),
            RIGHT => Some(DOWN),
            _ => None,
        },
        'L' => match *dir {
            DOWN => Some(RIGHT),
            LEFT => Some(UP),
            _ => None,
        },
        'J' => match *dir {
            DOWN => Some(LEFT),
            RIGHT => Some(UP),
            _ => None,
        },
        '-' => match *dir {
            LEFT | RIGHT => Some(*dir),
            _ => None,
        },
        '|' => match *dir {
            UP | DOWN => Some(*dir),
            _ => None,
        },
        '#' => None,
        '.' => None,
        _ => panic!("unknown tile"),
    }
}

fn get_neighbor_connection(my_dir: Direction, tile: &Tile) -> Neighbor {
    if is_empty(tile) {
        return Neighbor::Unknown;
    }

    let can_connect = follow_tile_in_dir(&my_dir, tile.typ).is_some();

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
fn try_determine_tile_type(tile: &Tile) -> Option<char> {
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

fn update_tile(pos: &Pos, grid: &mut [Vec<Tile>]) {
    let down_neighbor = pos
        .move_in_dir_within_grid(DOWN, grid)
        .map_or(Neighbor::Wall, |down| {
            get_neighbor_connection(DOWN, down.index_into(grid))
        });

    let up_neighbor = pos
        .move_in_dir_within_grid(UP, grid)
        .map_or(Neighbor::Wall, |up| {
            get_neighbor_connection(UP, up.index_into(grid))
        });
    let left_neighbor = pos
        .move_in_dir_within_grid(LEFT, grid)
        .map_or(Neighbor::Wall, |left| {
            get_neighbor_connection(LEFT, left.index_into(grid))
        });
    let right_neighbor = pos
        .move_in_dir_within_grid(RIGHT, grid)
        .map_or(Neighbor::Wall, |right| {
            get_neighbor_connection(RIGHT, right.index_into(grid))
        });

    let curr_tile = pos.index_into_mut(grid);
    curr_tile.down = down_neighbor;
    curr_tile.up = up_neighbor;
    curr_tile.left = left_neighbor;
    curr_tile.right = right_neighbor;
}

fn dfs(pos: &Pos, grid: &mut Vec<Vec<Tile>>) {
    if !is_empty(pos.index_into(grid)) {
        return;
    }

    update_tile(pos, grid);

    let tile = pos.index_into_mut(grid);
    if let Some(new_type) = try_determine_tile_type(tile) {
        tile.typ = new_type;

        let valid_dirs: Vec<_> = ALL_DIRS
            .iter()
            .filter_map(|dir| pos.move_in_dir_within_grid(*dir, grid))
            .collect();

        valid_dirs.iter().for_each(|new_pos| dfs(new_pos, grid));
    }
}

fn compute_total_fabrication_time(grid: &[Vec<Tile>]) -> u64 {
    let mut total_score = 0;
    for (row_idx, row) in grid.iter().enumerate() {
        for (col_idx, tile) in row.iter().enumerate() {
            total_score += tile_typ_fabricate_time(tile.typ)
                * (1 + (row_idx as u64) + (1000 * (col_idx as u64)));
        }
    }

    total_score
}

fn part_1(grid: &mut Vec<Vec<Tile>>) -> u64 {
    let grid_width = grid[0].len();
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid_width {
            dfs(&Pos { row_idx, col_idx }, grid);
        }
    }

    compute_total_fabrication_time(grid)
}

fn dfs_specualitve(
    pos: Pos,
    dir: &Direction,
    grid: &mut Vec<Vec<Tile>>,
    num_empty_space: usize,
    segments: &HashMap<(Pos, Direction), (Pos, Direction)>,
) -> Option<u64> {
    if num_empty_space == 0 {
        let view = grid
            .iter()
            .map(|row| row.iter().map(|tile| tile.typ).collect())
            .collect::<Vec<String>>()
            .join("\n");

        println!("{}", view);
        return Some(compute_total_fabrication_time(grid));
    }

    let (pos, dir) = if !is_empty(pos.index_into(grid)) {
        if let Some((next_pos, next_dir)) = segments.get(&(pos, *dir))
            && let Some(next_pos) = next_pos
                .move_in_dir_within_grid(*next_dir, grid)
                .filter(|v| is_empty(v.index_into(grid)))
        {
            (next_pos, next_dir)
        } else {
            return None;
        }
    } else {
        (pos, dir)
    };

    println!("{:?} {:?}", pos, dir);

    update_tile(&pos, grid);

    let tile = pos.index_into_mut(grid);
    let possible_tiles = if let Some(new_type) = try_determine_tile_type(tile) {
        vec![new_type]
    } else {
        MOVEMENT_TILES
            .iter()
            .cloned()
            .filter(|tile_typ| follow_tile_in_dir(dir, *tile_typ).is_some())
            .collect()
    };

    let num_empty_space = num_empty_space - 1;

    for new_tile_typ in possible_tiles {
        pos.index_into_mut(grid).typ = new_tile_typ;

        if let Some(res) = follow_tile_in_dir(dir, new_tile_typ).and_then(|next_dir| {
            pos.move_in_dir_within_grid(next_dir, grid)
                .and_then(|next_pos| {
                    dfs_specualitve(next_pos, &next_dir, grid, num_empty_space, segments)
                })
        }) {
            return Some(res);
        }
    }

    pos.index_into_mut(grid).typ = '.';

    // visited.remove(&pos);

    None
}

fn part_2(grid: &mut Vec<Vec<Tile>>) -> u64 {
    println!("{}", part_1(grid));

    let view = grid
        .iter()
        .map(|row| row.iter().map(|tile| tile.typ).collect())
        .collect::<Vec<String>>()
        .join("\n");

    println!("{}", view);
    //
    // let mut segment_ends: HashMap<(Pos, Direction), (Pos, Direction)> = HashMap::new();
    //
    // let mut visited: HashSet<Pos> = HashSet::new();
    // let grid_width = grid[0].len();
    // for row_idx in 0..grid.len() {
    //     for col_idx in 0..grid_width {
    //         let pos = Pos { row_idx, col_idx };
    //
    //         if visited.contains(&pos) {
    //             continue;
    //         }
    //
    //         let tile_typ = pos.index_into(grid).typ;
    //         let segment = ALL_DIRS
    //             .iter()
    //             .filter(|dir| follow_tile_in_dir(dir, tile_typ).is_some())
    //             .cloned()
    //             .map(|mut dir| {
    //                 let mut prev_pos = pos.clone();
    //                 let mut pos = prev_pos.clone();
    //                 while let Some((next_pos, next_dir)) =
    //                     follow_tile_in_dir(&dir, pos.index_into(grid).typ).and_then(|next_dir| {
    //                         pos.move_in_dir_within_grid(next_dir, grid)
    //                             .map(|next_pos| (next_pos, next_dir))
    //                     })
    //                 {
    //                     // so it cannot be re-traversed by any other segment scan
    //                     visited.insert(pos.clone());
    //
    //                     prev_pos = pos;
    //                     (pos, dir) = (next_pos, next_dir);
    //                 }
    //
    //                 (prev_pos, dir)
    //             })
    //             .collect::<Vec<_>>();
    //
    //         assert!(segment.len() == 2 || segment.is_empty());
    //
    //         if !segment.is_empty() {
    //             segment_ends.insert(
    //                 (segment[0].0.clone(), reverse_direction(&segment[0].1)),
    //                 segment[1].clone(),
    //             );
    //             segment_ends.insert(
    //                 (segment[1].0.clone(), reverse_direction(&segment[1].1)),
    //                 segment[0].clone(),
    //             );
    //         }
    //     }
    // }
    //
    // println!("searching...");
    //
    // let num_empty_spaces = grid
    //     .iter()
    //     .flat_map(|row| row.iter().filter(|tile| is_empty(tile)))
    //     .count();
    //
    // println!("{}", num_empty_spaces);
    //
    // let (pos, dir) = segment_ends.iter().next().unwrap().1;
    //
    // if let Some(res) = dfs_specualitve(
    //     pos.move_in_dir_within_grid(*dir, grid).unwrap(),
    //     dir,
    //     grid,
    //     num_empty_spaces,
    //     &segment_ends,
    // ) {
    //     return res;
    // }
    //
    panic!("rip");
}

fn main() {
    let lines = std::io::stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<String>>()
        .join("\n");

    let mut grid = lines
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

    // println!("{}", part_1(&mut grid));

    println!("{}", part_2(&mut grid));
}
