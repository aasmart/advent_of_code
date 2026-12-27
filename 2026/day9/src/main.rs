use core::panic;
use std::{
    collections::{HashMap, HashSet},
    iter::Cycle,
    thread::sleep,
    time::Duration,
};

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
}

fn is_empty(tile: &Tile) -> bool {
    tile.typ == '.'
}

impl Tile {
    fn is_empty(&self) -> bool {
        is_empty(self)
    }
}

fn reverse_direction(dir: &Direction) -> Direction {
    match *dir {
        LEFT => RIGHT,
        RIGHT => LEFT,
        UP => DOWN,
        DOWN => UP,
        (0, 0) => (0, 0),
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

fn dfs(pos: &Pos, grid: &mut Vec<Vec<Tile>>) {
    if !is_empty(pos.index_into(grid)) {
        return;
    }

    let possible_tiles: Vec<char> = get_valid_tiles_for_pos(pos, grid);
    if possible_tiles.len() != 1 {
        return;
    }

    let tile = pos.index_into_mut(grid);
    if let Some(new_type) = possible_tiles.first() {
        tile.typ = *new_type;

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

#[derive(Debug, Clone)]
struct UnionFind {
    segments: HashMap<Pos, Pos>,
    num_components: usize,
}

impl UnionFind {
    fn new() -> Self {
        Self {
            segments: HashMap::new(),
            num_components: 0,
        }
    }

    fn add_pos(&mut self, pos_a: &Pos) {
        self.segments.insert(pos_a.clone(), pos_a.clone());
        self.num_components += 1;
    }

    fn find(&mut self, pos: &Pos) -> Pos {
        let leader_id = self.segments[pos].clone();
        if pos == &leader_id {
            return leader_id;
        }

        let leader_id = self.find(&leader_id);

        self.segments.insert(pos.clone(), leader_id);
        self.segments[pos].clone()
    }

    fn merge_segments(&mut self, pos_a: &Pos, pos_b: &Pos) {
        let pos_a_parent = self.find(pos_a);
        let pos_b_parent = self.find(pos_b);

        if pos_a_parent == pos_b_parent {
            return;
        }

        self.num_components -= 1;
        self.segments.insert(pos_a_parent, pos_b_parent);
    }
}

fn get_valid_tiles_for_pos(pos: &Pos, grid: &[Vec<Tile>]) -> Vec<char> {
    MOVEMENT_TILES
        .iter()
        .cloned()
        .filter(|tile_typ_candidate| {
            ALL_DIRS.iter().all(|dir| {
                let neighbor = pos.move_in_dir_within_grid(*dir, grid);
                if follow_tile_in_dir(&reverse_direction(dir), *tile_typ_candidate).is_some() {
                    neighbor.is_some_and(|neighbor_pos| {
                        let neighbor_tile = neighbor_pos.index_into(grid);
                        is_empty(neighbor_tile)
                            || follow_tile_in_dir(dir, neighbor_tile.typ).is_some()
                    })
                } else {
                    neighbor.is_none_or(|neighbor_pos| {
                        let neighbor_tile = neighbor_pos.index_into(grid);
                        follow_tile_in_dir(dir, neighbor_tile.typ).is_none()
                    })
                }
            })

            // F
        })
        .collect()
}

fn dfs_pt2(pos: &Pos, grid: &mut [Vec<Tile>], uf: &mut UnionFind) {
    if !is_empty(pos.index_into(grid)) {
        return;
    }

    let possible_tiles: Vec<_> = get_valid_tiles_for_pos(pos, grid)
        .into_iter()
        .filter(|tile_typ| {
            pos.index_into_mut(grid).typ = *tile_typ;

            let mut uf = uf.clone();
            let connecting_neighbors: Vec<_> = ALL_DIRS
                .iter()
                .filter_map(|dir| {
                    pos.move_in_dir_within_grid(*dir, grid).filter(|pos| {
                        follow_tile_in_dir(&reverse_direction(dir), *tile_typ).is_some()
                            && follow_tile_in_dir(dir, pos.index_into(grid).typ).is_some()
                    })
                })
                .collect();

            if uf.num_components > 2
                && connecting_neighbors.len() == 2
                && uf.find(&connecting_neighbors[0]) == uf.find(&connecting_neighbors[1])
            {
                return false;
            }

            connecting_neighbors
                .iter()
                .for_each(|n| uf.merge_segments(n, pos));

            ALL_DIRS
                .iter()
                .filter_map(|dir| pos.move_in_dir_within_grid(*dir, grid))
                .all(|neighbor_pos| {
                    if !neighbor_pos.index_into(grid).is_empty() {
                        return true;
                    }

                    get_valid_tiles_for_pos(&neighbor_pos, grid)
                        .iter()
                        .all(|neighbor_tile| {
                            let connecting_neighbors: Vec<_> = ALL_DIRS
                                .iter()
                                .filter_map(|dir| {
                                    neighbor_pos.move_in_dir_within_grid(*dir, grid).filter(
                                        |neighbor_neighbor_pos| {
                                            follow_tile_in_dir(
                                                &reverse_direction(dir),
                                                *neighbor_tile,
                                            )
                                            .is_some()
                                                && follow_tile_in_dir(
                                                    dir,
                                                    neighbor_neighbor_pos.index_into(grid).typ,
                                                )
                                                .is_some()
                                        },
                                    )
                                })
                                .collect();

                            if uf.num_components > 2
                                && connecting_neighbors.len() == 2
                                && uf.find(&connecting_neighbors[0])
                                    == uf.find(&connecting_neighbors[1])
                            {
                                return false;
                            }

                            if get_valid_tiles_for_pos(&neighbor_pos, grid).is_empty() {
                                return false;
                            }

                            true
                        })
                })
        })
        .collect();

    if possible_tiles.len() == 1 {
        let tile = pos.index_into_mut(grid);
        let tile_typ = possible_tiles.first().unwrap();
        tile.typ = *tile_typ;

        let connecting_neighbors: Vec<_> = ALL_DIRS
            .iter()
            .filter_map(|dir| {
                pos.move_in_dir_within_grid(*dir, grid).filter(|pos| {
                    follow_tile_in_dir(&reverse_direction(dir), *tile_typ).is_some()
                        && follow_tile_in_dir(dir, pos.index_into(grid).typ).is_some()
                })
            })
            .collect();

        connecting_neighbors
            .iter()
            .for_each(|n| uf.merge_segments(n, pos));

        let valid_dirs: Vec<_> = ALL_DIRS
            .iter()
            .filter_map(|dir| pos.move_in_dir_within_grid(*dir, grid))
            .collect();
        valid_dirs
            .iter()
            .for_each(|neighbor| dfs_pt2(neighbor, grid, uf));
    } else {
        pos.index_into_mut(grid).typ = '.';
    }

    assert!(!possible_tiles.is_empty());
}

fn dfs_specualitve(
    pos: Pos,
    dir: &Direction,
    grid: &mut Vec<Vec<Tile>>,
    final_grid: &mut Vec<Vec<Tile>>,
    uf: &mut UnionFind,
) -> bool {
    let (pos, dir) = if !pos.index_into(grid).is_empty() {
        let mut tile = pos.index_into(grid);
        let mut pos = pos;
        let mut dir = dir.to_owned();
        while let Some(new_dir) = follow_tile_in_dir(&dir, tile.typ) {
            let new_pos = pos.move_in_dir_within_grid(new_dir, grid);

            if new_pos.is_none() {
                return false;
            }

            (pos, dir) = (new_pos.unwrap(), new_dir);
            tile = pos.index_into(grid);
        }
        (pos, dir)
    } else {
        (pos, dir.to_owned())
    };

    let possible_tiles: Vec<char> = get_valid_tiles_for_pos(&pos, grid);

    for new_tile_typ in possible_tiles {
        pos.index_into_mut(grid).typ = new_tile_typ;
        pos.index_into_mut(final_grid).typ = new_tile_typ;

        let neighbors_have_valid_placements = ALL_DIRS.iter().all(|dir| {
            pos.move_in_dir_within_grid(*dir, grid)
                .map(|neighbor| {
                    !neighbor.index_into(grid).is_empty()
                        || !get_valid_tiles_for_pos(&neighbor, grid).is_empty()
                })
                .is_none_or(|v| v)
        });
        if !neighbors_have_valid_placements {
            continue;
        }

        let connecting_neighbors: Vec<_> = ALL_DIRS
            .iter()
            .filter_map(|dir| {
                pos.move_in_dir_within_grid(*dir, grid).filter(|pos| {
                    follow_tile_in_dir(&reverse_direction(dir), new_tile_typ).is_some()
                        && follow_tile_in_dir(dir, pos.index_into(grid).typ).is_some()
                })
            })
            .collect();

        if uf.num_components == 2 {
            pos.index_into_mut(grid).typ = '.';
            return true;
        } else if connecting_neighbors.len() == 2
            && uf.find(&connecting_neighbors[0]) == uf.find(&connecting_neighbors[1])
        {
            pos.index_into_mut(grid).typ = '.';
            continue;
        }

        // actually copy now
        let mut uf = uf.clone();

        connecting_neighbors
            .iter()
            .for_each(|n| uf.merge_segments(n, &pos));

        let new_dir = follow_tile_in_dir(&dir, new_tile_typ).unwrap();
        if pos
            .move_in_dir_within_grid(new_dir, grid)
            .map(|new_pos| dfs_specualitve(new_pos.clone(), &new_dir, grid, final_grid, &mut uf))
            .is_some_and(|v| v)
        {
            pos.index_into_mut(grid).typ = '.';
            return true;
        };
    }

    pos.index_into_mut(grid).typ = '.';

    // visited.remove(&pos);
    false
}

fn part_2(grid: &mut Vec<Vec<Tile>>) -> u64 {
    part_1(grid);

    let grid_width = grid[0].len();
    let mut uf = UnionFind::new();
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid_width {
            let pos = Pos { row_idx, col_idx };
            if pos.index_into(grid).typ == '#' {
                continue;
            }
            uf.add_pos(&pos);
        }
    }

    let mut visited: HashSet<Pos> = HashSet::new();
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid_width {
            let pos = Pos { row_idx, col_idx };

            if visited.contains(&pos) {
                continue;
            }

            let tile_typ = pos.index_into(grid).typ;
            ALL_DIRS
                .iter()
                .filter(|dir| follow_tile_in_dir(dir, tile_typ).is_some())
                .cloned()
                .for_each(|mut dir| {
                    let mut prev_pos = pos.clone();
                    let mut pos = prev_pos.clone();
                    while let Some((next_pos, next_dir)) =
                        follow_tile_in_dir(&dir, pos.index_into(grid).typ).and_then(|next_dir| {
                            pos.move_in_dir_within_grid(next_dir, grid)
                                .map(|next_pos| (next_pos, next_dir))
                        })
                    {
                        // so it cannot be re-traversed by any other segment scan
                        visited.insert(pos.clone());

                        prev_pos = pos;
                        (pos, dir) = (next_pos, next_dir);

                        if !is_empty(pos.index_into(grid)) {
                            uf.merge_segments(&prev_pos, &pos);
                        }
                    }
                });
        }
    }

    for row_idx in 0..grid.len() {
        for col_idx in 0..grid_width {
            let pos = Pos { row_idx, col_idx };
            dfs_pt2(&pos, grid, &mut uf);
        }
    }

    let view = grid
        .iter()
        .map(|row| row.iter().map(|tile| tile.typ).collect())
        .collect::<Vec<String>>()
        .join("\n");

    println!("{}", view);

    println!("searching...");

    let mut final_grid = grid.to_vec();
    'outer: for row_idx in 0..grid.len() {
        for col_idx in 0..grid_width {
            let pos = Pos { row_idx, col_idx };

            let tile = pos.index_into(grid);
            let dirs = ALL_DIRS
                .iter()
                .filter(|dir| follow_tile_in_dir(dir, tile.typ).is_some())
                .collect::<Vec<_>>();

            if dirs.is_empty() {
                continue;
            }

            if dfs_specualitve(pos.clone(), dirs[0], grid, &mut final_grid, &mut uf) {
                break 'outer;
            }
        }
    }

    let view = final_grid
        .iter()
        .map(|row| row.iter().map(|tile| tile.typ).collect())
        .collect::<Vec<String>>()
        .join("\n");

    println!("{}", view);

    compute_total_fabrication_time(&final_grid)

    // let (pos, dir) = segment_ends.iter().next().unwrap().1;

    // if let dfs_specualitve(
    //     pos.move_in_dir_within_grid(*dir, grid).unwrap(),
    //     dir,
    //     grid,
    //     num_empty_spaces,
    //     &mut uf,
    // ) {
    //     return res;
    // }
}

fn main() {
    let lines = std::io::stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<String>>()
        .join("\n");

    let mut grid = lines
        .lines()
        .map(|line| line.chars().map(|c| Tile { typ: c }).collect::<Vec<_>>())
        .collect::<Vec<Vec<Tile>>>();

    // println!("{}", part_1(&mut grid));

    println!("{}", part_2(&mut grid));
}
