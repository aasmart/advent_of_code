use core::panic;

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

fn follow_tile_in_direction(dir: &Direction, tile_typ: char) -> Option<Direction> {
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

fn has_connection_in_direction(tile_typ: char, dir: &Direction) -> bool {
    follow_tile_in_direction(&reverse_direction(dir), tile_typ).is_some()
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

/*
 * Determines the set of all tiles that could occupy a given position based
 * on the current state of the grid.
 *
 * A tile is a candidate if it connects to all its neighbors that have available
 * connections to the given position. If there are less than two available connections,
 * a candidate can freely connect to empty spaces
 *
 * Thus, only one candidate exists in the following cases:
 * 1. two neighbors do not have connections to this position
 * 2. two neighbors have connections to this positions
 */
fn get_tile_candidates_for_pos(pos: &Pos, grid: &[Vec<Tile>]) -> Vec<char> {
    // expresses the candidate requirement in a different way than the header.

    MOVEMENT_TILES
        .iter()
        .cloned()
        .filter(|tile_typ_candidate| {
            ALL_DIRS.iter().all(|dir_relative_to_candidate| {
                let neighbor = pos.move_in_dir_within_grid(*dir_relative_to_candidate, grid);
                if has_connection_in_direction(*tile_typ_candidate, dir_relative_to_candidate) {
                    // the neighbor should connect to the candidate,
                    // or be empty
                    neighbor.is_some_and(|neighbor_pos| {
                        let neighbor_tile = neighbor_pos.index_into(grid);
                        is_empty(neighbor_tile)
                            || has_connection_in_direction(
                                neighbor_tile.typ,
                                &reverse_direction(dir_relative_to_candidate),
                            )
                    })
                } else {
                    // neighbor should not connect to the candidate
                    neighbor.is_none_or(|neighbor_pos| {
                        let neighbor_tile = neighbor_pos.index_into(grid);
                        !has_connection_in_direction(
                            neighbor_tile.typ,
                            &reverse_direction(dir_relative_to_candidate),
                        )
                    })
                }
            })
        })
        .collect()
}

fn part_1(grid: &mut Vec<Vec<Tile>>) -> u64 {
    fn dfs(pos: &Pos, grid: &mut Vec<Vec<Tile>>) {
        if !is_empty(pos.index_into(grid)) {
            return;
        }

        let possible_tiles: Vec<char> = get_tile_candidates_for_pos(pos, grid);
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
    segments: im::HashMap<Pos, Pos>,
    num_disjoint_components: usize,
}

impl UnionFind {
    fn new() -> Self {
        Self {
            segments: im::HashMap::new(),
            num_disjoint_components: 0,
        }
    }

    fn add_pos(&mut self, pos_a: &Pos) {
        self.segments.insert(pos_a.clone(), pos_a.clone());
        self.num_disjoint_components += 1;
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

    fn is_disjoint(&mut self, pos_a: &Pos, pos_b: &Pos) -> bool {
        let leader_a = self.find(pos_a);
        leader_a != self.find(pos_b)
    }

    fn merge_segments(&mut self, pos_a: &Pos, pos_b: &Pos) {
        let pos_a_parent = self.find(pos_a);
        let pos_b_parent = self.find(pos_b);

        if pos_a_parent == pos_b_parent {
            return;
        }

        self.num_disjoint_components -= 1;
        self.segments.insert(pos_a_parent, pos_b_parent);
    }
}

/*
 * gets a list of non-empty neighbors that have a connection with the given tile type
 */
fn get_connecting_neighbor_positions(tile_typ: char, pos: &Pos, grid: &[Vec<Tile>]) -> Vec<Pos> {
    ALL_DIRS
        .iter()
        .filter_map(|dir| {
            pos.move_in_dir_within_grid(*dir, grid)
                .filter(|neighbor_pos| {
                    has_connection_in_direction(tile_typ, dir)
                        && has_connection_in_direction(
                            neighbor_pos.index_into(grid).typ,
                            &reverse_direction(dir),
                        )
                })
        })
        .collect()
}

/*
 * Uses backtracking to fill in tiles of the grid that have exactly one tile that can
 * be placed into that position.
 *
 *  This algorithm only performs backtracking in a local empty area up to some max depth. In
 *  other words, it does not attempt to follow traces. While this means it cannot determine
 *  some tiles, it's much faster as it does not have to backtrack through the full trace
 *
 * If this function returns false, then based on the grid, it forced the creation of a cycle,
 * or there was no candidate tile for a position. In other words, the input is bad
 *
 * updated_positions maintains a list of positions that were mutated by this backtracking
 * call
 */
fn fill_valid_tiles(
    pos: &Pos,
    grid: &mut [Vec<Tile>],
    uf: &mut UnionFind,
    max_depth: usize,
    updated_positions: &mut Vec<Pos>,
) -> bool {
    if max_depth == 0 {
        return true;
    }

    if !is_empty(pos.index_into(grid)) {
        return true;
    }

    // possible tiles is an upperbound on what tiles can be placed on this given positions
    // if a tile is in this set, then it may or may not be a tile that can actually be placed
    // in this position
    //
    // however, if a tile is *NOT* in this set, then that tile can never be placed in this position
    //
    // further, if possible tiles is empty, then that means the grid, as it is, is invalid. Each
    // empty cell in the grid must have some valid tile to fill it
    //
    // That leads to the following consequences:
    // 1. if there is 1 possible tile, then that tile must be the only tile that can be placed on the
    //    current position given the current grid
    // 2. if empty, then the grid is invalid
    //
    // A candidate tile is then invalid if it introduces a cycle, or forces the introduction
    // of a cycle elsewhere.
    let possible_tiles: Vec<_> = get_tile_candidates_for_pos(pos, grid)
        .into_iter()
        .filter(|tile_typ| {
            // assume that this tile is the one we place
            pos.index_into_mut(grid).typ = *tile_typ;

            // the tile candidate first needs to merge with its neighbors
            let connecting_neighbors_positions =
                get_connecting_neighbor_positions(*tile_typ, pos, grid);

            // if this tile introduces a cycle (with the exception of it being the last
            // tile placed), then it is not a valid candidate
            if uf.num_disjoint_components > 2
                && connecting_neighbors_positions.len() == 2
                && !uf.is_disjoint(
                    &connecting_neighbors_positions[0],
                    &connecting_neighbors_positions[1],
                )
            {
                return false;
            }

            // if the tile doesn't introduce a cycle, let's merge it with its neighbors
            let mut uf = uf.clone();
            connecting_neighbors_positions
                .iter()
                .for_each(|n| uf.merge_segments(n, pos));

            // now for each tile adjacent to the current tile, we want to make
            // sure our tile choice is a valid one as well. We'll do this by
            // backtracking on this function
            let valid_neighbor_positions: Vec<_> = ALL_DIRS
                .iter()
                .filter_map(|dir| pos.move_in_dir_within_grid(*dir, grid))
                .collect();

            // store the size of updated_positions beforehand so we know
            // what the recursive calls changed

            let checkpoint = updated_positions.len();
            let ok = valid_neighbor_positions.iter().all(|neighbor_pos| {
                fill_valid_tiles(
                    neighbor_pos,
                    grid,
                    &mut uf,
                    max_depth - 1,
                    updated_positions,
                )
            });

            // revert any changes made by this backtrack
            updated_positions.drain(checkpoint..).for_each(|pos| {
                pos.index_into_mut(grid).typ = '.';
            });

            ok
        })
        .collect();

    if possible_tiles.len() == 1 {
        // if there's only one possible tile for this position,
        // update the grid with it, and then see
        // if any of the neighbors can now have their tiles
        // determined

        let tile_typ = possible_tiles.first().unwrap();
        let tile = pos.index_into_mut(grid);
        tile.typ = *tile_typ;

        get_connecting_neighbor_positions(*tile_typ, pos, grid)
            .iter()
            .for_each(|n| uf.merge_segments(n, pos));

        let valid_dirs: Vec<_> = ALL_DIRS
            .iter()
            .filter_map(|dir| pos.move_in_dir_within_grid(*dir, grid))
            .collect();
        let ok = valid_dirs.iter().all(|neighbor_pos| {
            fill_valid_tiles(neighbor_pos, grid, uf, max_depth, updated_positions)
        });

        updated_positions.push(pos.clone());

        ok
    } else {
        pos.index_into_mut(grid).typ = '.';
        !possible_tiles.is_empty()
    }
}

/*
 * walks the trace at a given position, going in the given direction.
 *
 * Assumes no cycle
 *
 * Returns the first empty square reached
 */
fn follow_trace(pos: Pos, dir: Direction, grid: &[Vec<Tile>]) -> (Pos, Direction) {
    if !pos.index_into(grid).is_empty() {
        let mut tile = pos.index_into(grid);
        let mut pos = pos;
        let mut dir = dir;
        while let Some(new_dir) = follow_tile_in_direction(&dir, tile.typ) {
            let new_pos = pos
                .move_in_dir_within_grid(new_dir, grid)
                .expect("walked off the board");

            (pos, dir) = (new_pos.to_owned(), new_dir);
            tile = pos.index_into(grid);
        }
        (pos, dir)
    } else {
        (pos, dir.to_owned())
    }
}

/*
 * Performs a single backtrack along some initial trace. Attempts to fill in damaged (empty)
 * traces with a candidate tile
 *
 * Returns true if the backtrack eventually reaches a point where it joins exactly
 * two disjoint segments into one
 */
fn backtrack_complete_loop(
    pos: Pos,
    dir: &Direction,
    backtrack_grid: &mut Vec<Vec<Tile>>,
    uf: &mut UnionFind,
) -> bool {
    // if the current position is not empty, then we want to follow the trace until we
    // reach an empty space
    let (curr_pos, curr_dir) = follow_trace(pos, *dir, backtrack_grid);

    let did_complete_loop = get_tile_candidates_for_pos(&curr_pos, backtrack_grid)
        .into_iter()
        .any(|tile_candidate| {
            curr_pos.index_into_mut(backtrack_grid).typ = tile_candidate;

            let connecting_neighbors =
                get_connecting_neighbor_positions(tile_candidate, &curr_pos, backtrack_grid);

            if connecting_neighbors.len() == 2 {
                if uf.num_disjoint_components == 2 {
                    // if we are connecting two segments, and these are the last two segments,
                    // then this MUST close the loop. Thus, we have found our solution
                    // and can finish the traversal
                    return true;
                } else if !uf.is_disjoint(&connecting_neighbors[0], &connecting_neighbors[1]) {
                    return false;
                }
            }

            // now that we've confirmed it doesn't introduce a cycle, connect the
            // candidate to its neighbors
            let mut uf = uf.clone();

            connecting_neighbors
                .iter()
                .for_each(|n| uf.merge_segments(n, &curr_pos));

            // move to the next empty trace by following the trace
            // we just placed down. Then, backtrack on that position
            let new_dir = follow_tile_in_direction(&curr_dir, tile_candidate).unwrap();
            curr_pos
                .move_in_dir_within_grid(new_dir, backtrack_grid)
                .map(|new_pos| {
                    backtrack_complete_loop(new_pos.clone(), &new_dir, backtrack_grid, &mut uf)
                })
                .is_some_and(|v| v)
        });

    if !did_complete_loop {
        curr_pos.index_into_mut(backtrack_grid).typ = '.';
    }

    did_complete_loop
}

fn part_2(grid: &mut Vec<Vec<Tile>>) -> u64 {
    // first update the grid to have all tiles that can be trivially determined
    part_1(grid);

    // add all traversable positions to disjoint set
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

    // neighboring segments that connect are merged
    // in the disjoint set
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid_width {
            let pos = Pos { row_idx, col_idx };

            let tile_typ = pos.index_into(grid).typ;
            get_connecting_neighbor_positions(tile_typ, &pos, grid)
                .iter()
                .for_each(|neighbor| uf.merge_segments(&pos, neighbor))
        }
    }

    // now try to fill in as many tiles as we can inside the local pockets
    // of the trace (look at the output of part1)
    //
    // this step is crucial to greatly cut down on the set of states the closed-loop backtracking
    // needs to explore.
    let mut changed_tiles: Vec<Pos> = vec![];
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid_width {
            let pos = Pos { row_idx, col_idx };
            fill_valid_tiles(&pos, grid, &mut uf, 2, &mut changed_tiles);
        }
    }

    if grid
        .iter()
        .any(|row| row.iter().any(|tile| tile.is_empty()))
    {
        // only perform closed loop backtracking if there are empty spaces left
        // this step is necessary because the previous fill step is not able
        // to handle loops that span multiple pockets in the grid

        let pos = Pos {
            row_idx: 0,
            col_idx: 0,
        };

        let tile = pos.index_into(grid);
        let initial_direction = ALL_DIRS
            .iter()
            .find(|dir| follow_tile_in_direction(dir, tile.typ).is_some())
            .unwrap();

        assert!(backtrack_complete_loop(
            pos.clone(),
            initial_direction,
            grid,
            &mut uf
        ));
    }

    let grid_view = grid
        .iter()
        .map(|row| row.iter().map(|tile| tile.typ).collect())
        .collect::<Vec<String>>()
        .join("\n");

    println!("{}", grid_view);

    compute_total_fabrication_time(grid)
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

    println!("printing cost: {}", part_2(&mut grid));
}
