use std::{
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    io,
};

use regex::Regex;

type Direction = (isize, isize);
const NORTH: Direction = (-1, 0);
const SOUTH: Direction = (1, 0);
const EAST: Direction = (0, 1);
const WEST: Direction = (0, -1);

const ALL_DIRS: [Direction; 4] = [NORTH, SOUTH, EAST, WEST];

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    fn opposite(&self) -> Self {
        match self {
            Side::Top => Side::Bottom,
            Side::Bottom => Side::Top,
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, PartialOrd, Ord)]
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
}

#[derive(Debug)]
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: TraversedRoom,
}

#[derive(Debug)]
struct TraversedRoom {
    /* A mapping of reachable exits from a given entrace, along with
     * the total length of doing s.
     *
     * Note that the distance to each side INCLUDES the entrace/exit tile
     *
     * For example, the following has a length of 3:
     * ###
     * ...
     * ###
     *
     * Conceptually, this is just an adjlist. It could be an adjmat, which
     * is better in this case, but what are you gonna do...
     */
    entrance_side_to_exit: HashMap<Side, Vec<(Side, usize)>>,
}

fn get_entrypoints(grid: &[Vec<char>]) -> [(Pos, Side); 4] {
    let width = grid[0].len();
    let height = grid.len();

    [
        (
            Pos {
                row_idx: 0,
                col_idx: width / 2,
            },
            Side::Top,
        ),
        (
            Pos {
                row_idx: height - 1,
                col_idx: width / 2,
            },
            Side::Bottom,
        ),
        (
            Pos {
                row_idx: height / 2,
                col_idx: 0,
            },
            Side::Left,
        ),
        (
            Pos {
                row_idx: height / 2,
                col_idx: width - 1,
            },
            Side::Right,
        ),
    ]
}

/*
 * Simply performs a bfs on a room, returning information about how many steps it takes
 * to get from each entrance of a room to the room's other entrances, if at all
 */
fn bfs_mundane(grid: Vec<Vec<char>>) -> TraversedRoom {
    let width = grid[0].len();
    let height = grid.len();

    let entrance_positions = get_entrypoints(&grid);
    let mut entrances_to_exits: HashMap<Side, Vec<(Side, usize)>> = HashMap::new();

    entrance_positions
        .into_iter()
        .for_each(|(entrance_pos, entrance_side)| {
            let mut visited: HashSet<Pos> = HashSet::new();

            let mut bfs: VecDeque<(Pos, usize)> = VecDeque::from(vec![(entrance_pos.clone(), 1)]);
            while let Some((front_pos, front_depth)) = bfs.pop_front() {
                if visited.contains(&front_pos) {
                    continue;
                }

                visited.insert(front_pos.clone());

                // if tile is on the edge, then add it to the squares list of exits
                // for the current distance
                if front_pos != entrance_pos
                    && let Some(connects_to_side) = match front_pos {
                        Pos {
                            row_idx: 0,
                            col_idx: _,
                        } => Some(Side::Top),
                        Pos {
                            row_idx,
                            col_idx: _,
                        } if row_idx == height - 1 => Some(Side::Bottom),
                        Pos {
                            row_idx: _,
                            col_idx: 0,
                        } => Some(Side::Left),
                        Pos {
                            row_idx: _,
                            col_idx,
                        } if col_idx == width - 1 => Some(Side::Right),
                        _ => None,
                    }
                {
                    entrances_to_exits
                        .entry(entrance_side.clone())
                        .or_default()
                        .push((connects_to_side, front_depth));
                }

                bfs.extend(ALL_DIRS.iter().filter_map(|dir| {
                    let next_pos = front_pos.move_in_dir_within_grid(*dir, &grid);
                    if let Some(next_pos) = next_pos {
                        (*next_pos.index_into(&grid) == '.').then_some((next_pos, front_depth + 1))
                    } else {
                        None
                    }
                }))
            }
        });

    TraversedRoom {
        entrance_side_to_exit: entrances_to_exits,
    }
}

#[derive(Eq, PartialEq)]
struct SearchState {
    cost: u64,
    pos: Pos,
    side: Side,
}

impl Ord for SearchState {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.pos.cmp(&other.pos))
    }
}

impl PartialOrd for SearchState {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn expansion(
    room_name: char,
    num_remaining_expansions: u32,
    rooms: &HashMap<char, Room>,
    memo: &mut HashMap<(char, u32), TraversedRoom>,
) {
    fn get_traversed_room<'a>(
        curr_room: &Room,
        pos: &Pos,
        num_remaining_expansions: u32,
        rooms: &'a HashMap<char, Room>,
        memo: &'a mut HashMap<(char, u32), TraversedRoom>,
    ) -> &'a TraversedRoom {
        let next_room_name = *pos.index_into(&curr_room.recursive);

        // if the number of remaining expansions is 0, then we want to deploy the room
        // in mundane mode
        if num_remaining_expansions > 0 {
            expansion(next_room_name, num_remaining_expansions - 1, rooms, memo);
            memo.get(&(next_room_name, num_remaining_expansions - 1))
                .unwrap()
        } else {
            &rooms.get(&next_room_name).unwrap().mundane
        }
    }

    if memo.get(&(room_name, num_remaining_expansions)).is_some() {
        return;
    }

    let curr_room = rooms.get(&room_name).unwrap();

    let entrance_positions = get_entrypoints(&curr_room.recursive);
    let mut entrances_to_exits: HashMap<Side, Vec<(Side, usize)>> = HashMap::new();

    // perform big D's algorithm for each side, because I don't want to do anything more clever
    // than to perform this once for each side
    for (enter_at_pos, enter_on_side) in &entrance_positions {
        let mut table: HashMap<(Pos, Side), (u64, bool)> = HashMap::new();

        let mut search: BinaryHeap<SearchState> = BinaryHeap::from(vec![SearchState {
            cost: 0,
            pos: enter_at_pos.clone(),
            side: enter_on_side.clone(),
        }]);

        while let Some(SearchState {
            cost: curr_path_cost,
            pos,
            side,
        }) = search.pop()
        {
            // Big D's algorithm doesn't revisit already visited things, so
            // we need to check that first (once a node is visited, we've reached it
            // in the shortest possible length)
            //
            // two adjacent sides of a givevn position share the same node informatino,
            // and I just encode that in this disgusting way
            //
            // Essentially, a standalone room has 4 nodes due to having 4 sides
            //
            // Ideally, the update parts maintain that these two sides are equal
            let entry = table
                .entry((pos.clone(), side.clone()))
                .or_insert((u64::MAX, false));

            if entry.1 {
                return;
            }

            entry.1 = true;

            let adjacent_side = side.opposite();
            let adjacent_dir = match adjacent_side {
                Side::Bottom => NORTH,
                Side::Top => SOUTH,
                Side::Left => EAST,
                Side::Right => WEST,
            };
            let adjacent_side_pos = pos.move_in_dir_within_grid(adjacent_dir, &curr_room.recursive);
            if let Some(adjacent_side_pos) = adjacent_side_pos.clone() {
                let adjacent_entry = table
                    .entry((adjacent_side_pos.clone(), adjacent_side.clone()))
                    .or_insert((u64::MAX, false));

                adjacent_entry.1 = true;
            }

            // These next two disgusting iterator chains essentially get all reachable sides/positions
            // for a given position (there's two due to how I've encoded the edges a node represents)
            let adjacent_side_paths = adjacent_side_pos
                .map(|neighbor_pos| -> Vec<(Side, usize, Pos)> {
                    get_traversed_room(
                        curr_room,
                        &neighbor_pos,
                        num_remaining_expansions,
                        rooms,
                        memo,
                    )
                    .entrance_side_to_exit
                    .get(&adjacent_side)
                    .unwrap_or(&vec![])
                    .iter()
                    .cloned()
                    .map(|(side, length)| (side, length, neighbor_pos.clone()))
                    .collect()
                })
                .unwrap_or(vec![]);

            get_traversed_room(curr_room, &pos, num_remaining_expansions, rooms, memo)
                .entrance_side_to_exit[&side]
                .iter()
                .cloned()
                .map(|(side, length)| (side, length, pos.clone()))
                .chain(adjacent_side_paths)
                .for_each(|(neighbor_side, length_to_neighbor, pos)| {
                    let cost_to_neighbor = curr_path_cost + (length_to_neighbor as u64);

                    let neighbor_entry = table
                        .entry((pos.clone(), neighbor_side.clone()))
                        .or_insert((u64::MAX, false));

                    // only update neighbor if the path we're proposing is actually better
                    if neighbor_entry.1 || cost_to_neighbor >= neighbor_entry.0 {
                        return;
                    }

                    neighbor_entry.0 = cost_to_neighbor;

                    // get adjacent guy in sync
                    let neighbor_adjacent_side = neighbor_side.opposite();
                    let neighbor_adjacent_dir = match neighbor_adjacent_side {
                        Side::Bottom => NORTH,
                        Side::Top => SOUTH,
                        Side::Left => EAST,
                        Side::Right => WEST,
                    };
                    if let Some(neighbor_adjacent_side_pos) =
                        pos.move_in_dir_within_grid(neighbor_adjacent_dir, &curr_room.recursive)
                    {
                        let neighbor_adjacent_entry = table
                            .entry((
                                neighbor_adjacent_side_pos.clone(),
                                neighbor_adjacent_side.clone(),
                            ))
                            .or_insert((cost_to_neighbor, false));

                        neighbor_adjacent_entry.0 = cost_to_neighbor;
                    }

                    // if we've reached this point, then we would possibly like to explore this state
                    search.push(SearchState {
                        cost: cost_to_neighbor,
                        pos,
                        side: neighbor_side,
                    })
                });
        }

        // the last part is just making sure is to encode the shortest distance this entrance
        // can reach the other sides in, if at all
        let curr_entry = (enter_at_pos.clone(), enter_on_side.clone());
        entrance_positions
            .iter()
            .filter(|entrance| *entrance != &curr_entry)
            .for_each(|other_entrance| {
                if let Some(entry) = table.get(other_entrance) {
                    entrances_to_exits
                        .entry(curr_entry.1.clone())
                        .or_insert(vec![])
                        .push((other_entrance.1.clone(), entry.0 as usize))
                }
            });
    }

    memo.insert(
        (room_name, num_remaining_expansions),
        TraversedRoom {
            entrance_side_to_exit: entrances_to_exits,
        },
    );
}

// INFO: how the fuck does this work?
// ======================================================
//
// Essentially, the core idea is pretty simple. The maps are defined recursively,
// so that fact is exploited here to avoid all the memory of storing the maps and expanding.
//
// So, if I know the min distance to traverse to all sides of ALL rooms expanded n - 1 times,
// then to traverse t at n times, I can look at each room in the recursive form of the map,
// and use the n-1 length to each side of it to determine how long the path is to pass through
// that given room.
//
// What this essentially boils down to is a Dijkstra's over the recursive map, where the edge
// weights are the steps in the subproblems.
//
// There's one crucial observation though that makes this work, and it's that the recursive rooms
// always* mirror the properties of the mundane room. That is, they will have exactly 1 entrance
// on each side. If an entrance leads to a dead end in the mindane map, it will also lead to a
// dead end in the recursive map. If side A leads to another side B, the recursive map will also
// lead from side A to side B.
//
// The exception to this rule is the 'T' map, which only has a left and right entrance, regardless
// of what the mundane map is.
//
// Without this property, I believe you would need to store all the positions on each side of the
// map and where they lead to, which would blow up memory and crash your computer
//
// I noticed this property by staring at the test input a shit ton while trying to resolve this memory
// problem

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
                .as_str()
                .chars()
                .next()
                .unwrap();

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
        .collect::<HashMap<char, Room>>();

    let depth = 8;
    let mut memo: HashMap<(char, u32), TraversedRoom> = HashMap::new();
    expansion('T', depth, &rooms, &mut memo);

    // subtract by one here since the computations include the starting tile in the
    // path length, but the problem wants the answer to exclude it.
    //
    // it was just simpler to do it this way
    println!(
        "{:?}",
        memo[&('T', depth)].entrance_side_to_exit[&Side::Left]
            .iter()
            .filter_map(|(side, length)| (*side == Side::Right).then_some(length - 1))
            .next()
            .unwrap()
    );
}
