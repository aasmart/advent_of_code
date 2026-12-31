use std::{
    collections::{HashMap, HashSet, VecDeque},
    io,
};

use regex::Regex;

type Direction = (isize, isize);
const NORTH: Direction = (-1, 0);
const SOUTH: Direction = (1, 0);
const EAST: Direction = (0, 1);
const WEST: Direction = (0, -1);

const ALL_DIRS: [Direction; 4] = [NORTH, SOUTH, EAST, WEST];

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
struct Pos {
    row_idx: usize,
    col_idx: usize,
}

#[derive(Debug)]
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: TraversedRoom,
}

#[derive(Debug)]
struct TraversedRoom {
    width: usize,
    height: usize,
    entrance_to_exit: HashMap<Pos, Vec<(Pos, usize)>>,
}

fn bfs_mundane(grid: Vec<Vec<char>>) -> TraversedRoom {
    // assume: squares

    // BUG: lmao i like was not thinking about how the pairwise room shit would work
    let width = grid[0].len();
    let height = grid.len();

    let entrace_positions = [
        Pos {
            row_idx: height / 2,
            col_idx: 0,
        },
        Pos {
            row_idx: height / 2,
            col_idx: width - 1,
        },
        Pos {
            row_idx: 0,
            col_idx: width / 2,
        },
        Pos {
            row_idx: height - 1,
            col_idx: width / 2,
        },
    ];

    let mut entrances_to_exits: HashMap<Pos, Vec<(Pos, usize)>> = HashMap::new();

    entrace_positions.into_iter().for_each(|pos| {
        let mut visited: HashSet<Pos> = HashSet::new();

        let mut bfs: VecDeque<(Pos, usize)> = VecDeque::from(vec![(pos.clone(), 0)]);
        while let Some((front, depth)) = bfs.pop_front() {
            if visited.contains(&front) {
                continue;
            }

            visited.insert(front.clone());

            // if tile is on the edge, then add it to the squares list of entrances/exits
            if front != pos
                && (front.col_idx == 0
                    || front.row_idx == 0
                    || front.row_idx == height - 1
                    || front.col_idx == width - 1)
            {
                entrances_to_exits
                    .entry(pos.clone())
                    .or_default()
                    .push((front.clone(), depth));
            }

            bfs.extend(ALL_DIRS.iter().filter_map(|dir| {
                let row_idx = front
                    .row_idx
                    .checked_add_signed(dir.0)
                    .filter(|p| *p < height);
                let col_idx = front
                    .col_idx
                    .checked_add_signed(dir.1)
                    .filter(|p| *p < width);

                if let (Some(row_idx), Some(col_idx)) = (row_idx, col_idx) {
                    let new_pos = Pos { row_idx, col_idx };

                    (grid[new_pos.row_idx][new_pos.col_idx] == '.').then_some((new_pos, depth + 1))
                } else {
                    None
                }
            }))
        }
    });

    TraversedRoom {
        entrance_to_exit: entrances_to_exits,
        width,
        height,
    }
}

fn expansion<'a>(
    room: &'a str,
    num_remaining_expansions: u32,
    rooms: &HashMap<String, Room>,
    memo: &'a mut HashMap<(&'a str, u32), TraversedRoom>,
) -> &'a TraversedRoom {
    if let Some(entry) = memo.get(&(room, num_remaining_expansions)) {
        return entry;
    }

    todo!()
    // at expansions = 0, we take the recursive map + the base room info,
    // otherwise, just lookup in memo

    //
}

fn part_1() -> u64 {
    0
}

fn main() {
    let name_re = Regex::new(r#""(\S+)""#).unwrap();
    let rooms = io::stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<_>>()
        .join("\n")
        .split("\n\n\n")
        .map(|raw_room| {
            let mut split_room_info = raw_room.split("\n\n");

            let name = name_re
                .captures(split_room_info.next().unwrap())
                .unwrap()
                .get(1)
                .unwrap()
                .as_str();

            let recursive = split_room_info
                .next()
                .unwrap()
                .lines()
                .map(|l| l.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();
            let mundane = split_room_info
                .next()
                .unwrap()
                .lines()
                .map(|l| l.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();

            (
                name.to_owned(),
                Room {
                    recursive,
                    mundane: bfs_mundane(mundane),
                },
            )
        })
        .collect::<HashMap<String, Room>>();

    // println!("{:?}", rooms);
}
