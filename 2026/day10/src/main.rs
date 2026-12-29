use std::{collections::VecDeque, io, ops::Add};

type Direction = (isize, isize);

const NORTH: Direction = (-1, 0);
const SOUTH: Direction = (1, 0);
const WEST: Direction = (0, -1);
const EAST: Direction = (0, 1);

const ALL_DIRS: [Direction; 4] = [NORTH, SOUTH, EAST, WEST];

#[derive(Debug, Clone)]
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
struct Grid {
    grid: Vec<Vec<char>>,
}

impl Grid {
    fn at(&self, pos: &Pos) -> &char {
        &self.grid[pos.row_idx][pos.col_idx]
    }

    fn at_mut(&mut self, pos: &Pos) -> &mut char {
        &mut self.grid[pos.row_idx][pos.col_idx]
    }
}

fn is_walkable(tile: &char) -> bool {
    *tile == '.' || is_destination(tile)
}

fn is_robot(tile: &char) -> bool {
    *tile == '@'
}

fn is_destination(tile: &char) -> bool {
    *tile == 'S'
}

fn count_number_of_instructions(mut grid: Grid) -> u64 {
    #[derive(Debug)]
    struct BfsState {
        pos: Pos,
        depth: u64,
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
                is_robot(tile).then_some(BfsState {
                    pos: Pos { row_idx, col_idx },
                    depth: 0,
                })
            })
        })
        .collect();

    // let num_robots = robot_search.len();

    let mut num_instructions = 0u64;
    while let Some(BfsState {
        pos: robot_pos,
        depth,
    }) = robot_search.pop_front()
    {
        if is_destination(grid.at(&robot_pos)) {
            num_instructions += depth;
            continue;
        }

        // mark tile as visited
        *grid.at_mut(&robot_pos) = '#';

        robot_search.extend(ALL_DIRS.iter().filter_map(|dir| {
            let neighbor_pos = robot_pos.clone() + *dir;

            is_walkable(grid.at(&neighbor_pos)).then_some(BfsState {
                pos: neighbor_pos,
                depth: depth + 1,
            })
        }));
    }

    // println!("{}", num_instructions);

    num_instructions
}

fn part_1(grids: &[Grid]) -> u64 {
    grids
        .iter()
        .cloned()
        .fold(1u64, |acc, grid| acc * count_number_of_instructions(grid))
}

fn main() {
    let grids = io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .collect::<Vec<_>>()
        .split(|l| l.is_empty())
        .map(|grid| Grid {
            grid: grid
                .iter()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect(),
        })
        .collect::<Vec<_>>();

    println!("{}", part_1(&grids));
}
