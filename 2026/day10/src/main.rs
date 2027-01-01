use std::{
    collections::{BinaryHeap, HashSet, VecDeque},
    io,
    ops::{Add, Not},
};

type Direction = (isize, isize);

const NORTH: Direction = (-1, 0);
const SOUTH: Direction = (1, 0);
const WEST: Direction = (0, -1);
const EAST: Direction = (0, 1);

const ALL_DIRS: [Direction; 4] = [NORTH, SOUTH, EAST, WEST];

fn reverse_direction(dir: &Direction) -> Direction {
    (-dir.0, -dir.1)
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct Pos {
    row_idx: usize,
    col_idx: usize,
}

impl Add<Direction> for Pos {
    type Output = Pos;

    fn add(self, rhs: Direction) -> Self::Output {
        Self {
            row_idx: self.row_idx.strict_add_signed(rhs.0),
            col_idx: self.col_idx.strict_add_signed(rhs.1),
        }
    }
}

#[derive(Clone)]
struct Tile {
    tile: char,
    instructions_to_end: u64,
    visited: bool,
}

impl Tile {
    fn from(tile: char) -> Self {
        Self {
            tile,
            instructions_to_end: 0,
            visited: false,
        }
    }

    fn is_walkable(&self) -> bool {
        self.tile == '.' || self.is_destination() || self.is_robot()
    }

    fn is_robot(&self) -> bool {
        self.tile == '@'
    }

    fn is_destination(&self) -> bool {
        self.tile == 'S'
    }
}

#[derive(Clone)]
struct Grid {
    grid: Vec<Vec<Tile>>,
}

impl Grid {
    fn at(&self, pos: &Pos) -> &Tile {
        &self.grid[pos.row_idx][pos.col_idx]
    }

    fn at_mut(&mut self, pos: &Pos) -> &mut Tile {
        &mut self.grid[pos.row_idx][pos.col_idx]
    }
}

fn count_min_instructions_to_end(grid: &mut Grid) -> u64 {
    #[derive(Debug)]
    struct BfsState {
        pos: Pos,
        num_instructions: u64,
    }

    // println!(
    //     "{}",
    //     grid.grid
    //         .iter()
    //         .map(|l| l.iter().collect::<String>())
    //         .collect::<Vec<_>>()
    //         .join("\n")
    // );

    let mut robot_search: VecDeque<_> = grid
        .grid
        .iter()
        .enumerate()
        .flat_map(|(row_idx, row)| {
            row.iter().enumerate().filter_map(move |(col_idx, tile)| {
                tile.is_destination().then_some(BfsState {
                    pos: Pos { row_idx, col_idx },
                    num_instructions: 0,
                })
            })
        })
        .collect();

    let mut total_num_instructions = 0u64;
    while let Some(BfsState {
        pos: curr_pos,
        num_instructions,
    }) = robot_search.pop_front()
    {
        if grid.at(&curr_pos).visited {
            continue;
        }

        grid.at_mut(&curr_pos).instructions_to_end = num_instructions;
        grid.at_mut(&curr_pos).visited = true;

        if grid.at(&curr_pos).is_robot() {
            total_num_instructions += num_instructions
        }

        robot_search.extend(ALL_DIRS.iter().filter_map(|dir| {
            let neighbor_pos = curr_pos.clone() + *dir;

            grid.at(&neighbor_pos).is_walkable().then_some(BfsState {
                pos: neighbor_pos,
                num_instructions: num_instructions + 1,
            })
        }));
    }

    // println!("{}", num_instructions);

    total_num_instructions
}

fn part_1(grids: &mut [Grid]) -> u64 {
    grids
        .iter_mut()
        .fold(1u64, |acc, grid| acc * count_min_instructions_to_end(grid))
}

fn count_number_of_instructions_pt2(grid: &Grid) -> u64 {
    fn estimate_move_cost(robot_positions: &[Pos], grid: &Grid) -> u64 {
        let instrs_to_end: Vec<_> = robot_positions
            .iter()
            .map(|pos| &grid.at(pos).instructions_to_end)
            .collect();

        **instrs_to_end.iter().max().unwrap()
    }

    #[derive(Debug, Eq, PartialEq)]
    struct BfsState {
        robot_positions: Vec<Pos>,
        curr_instructions: u64,
        estimated_remaining: u64,
    }

    impl Ord for BfsState {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            (other.curr_instructions + other.estimated_remaining)
                .cmp(&(self.curr_instructions + self.estimated_remaining))
        }
    }

    impl PartialOrd for BfsState {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }

    let robot_positions: Vec<_> = grid
        .grid
        .iter()
        .enumerate()
        .flat_map(|(row_idx, row)| {
            row.iter().enumerate().filter_map(move |(col_idx, tile)| {
                tile.is_robot().then_some(Pos { row_idx, col_idx })
            })
        })
        .collect();

    let shed_positions: Vec<_> = grid
        .grid
        .iter()
        .enumerate()
        .flat_map(|(row_idx, row)| {
            row.iter().enumerate().filter_map(move |(col_idx, tile)| {
                tile.is_destination().then_some(Pos { row_idx, col_idx })
            })
        })
        .collect();

    let initial_state = BfsState {
        robot_positions,
        curr_instructions: 0,
        estimated_remaining: 0,
    };

    let mut bfs = BinaryHeap::from(vec![initial_state]);

    let mut reached_states: HashSet<Vec<Pos>> = HashSet::new();
    while let Some(BfsState {
        robot_positions,
        curr_instructions,
        estimated_remaining: _,
    }) = bfs.pop()
    {
        if reached_states.contains(&robot_positions) {
            continue;
        }

        if robot_positions == shed_positions {
            return curr_instructions;
        }

        // mark tile as visited
        reached_states.insert(robot_positions.clone());

        let next = ALL_DIRS
            .iter()
            .filter_map(|possible_dir| {
                let next_robot_pos_vec: Vec<_> = robot_positions
                    .iter()
                    .filter_map(|robot_pos| {
                        let next_robot_pos = robot_pos.clone() + *possible_dir;

                        grid.at(&next_robot_pos)
                            .is_walkable()
                            .then_some(next_robot_pos)
                            .or(Some(robot_pos.clone()))
                    })
                    .collect();

                let estimaed_cost = estimate_move_cost(&next_robot_pos_vec, grid);

                reached_states
                    .contains(&next_robot_pos_vec)
                    .not()
                    .then_some(BfsState {
                        robot_positions: next_robot_pos_vec,
                        curr_instructions: curr_instructions + 1,
                        estimated_remaining: estimaed_cost,
                    })
            })
            .collect::<Vec<_>>();

        bfs.extend(next);
    }

    panic!("did not find path")
}

fn part_2(grids: &mut [Grid]) -> u64 {
    part_1(grids);

    grids.iter().fold(1u64, |acc, grid| {
        acc * count_number_of_instructions_pt2(grid)
    })
}

fn main() {
    let mut grids = io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .collect::<Vec<_>>()
        .split(|l| l.is_empty())
        .map(|grid| Grid {
            grid: grid
                .iter()
                .map(|line| line.chars().map(Tile::from).collect::<Vec<_>>())
                .collect(),
        })
        .collect::<Vec<_>>();

    println!("part 1: {}", part_1(&mut grids.clone()));
    println!("part2: {}", part_2(&mut grids));
}
