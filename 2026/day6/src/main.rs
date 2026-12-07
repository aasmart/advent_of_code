use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::io::stdin;

use itertools::Itertools;

fn make_adjlist(input: &str) -> HashMap<u32, Vec<u32>> {
    let adjlist: HashMap<u32, Vec<u32>> = input.lines().fold(HashMap::new(), |mut map, line| {
        let mut split = line.split("-");
        let from = split.next().unwrap().parse::<u32>().unwrap();
        let to: Vec<_> = split
            .next()
            .unwrap()
            .split(",")
            .map(|n| n.parse::<u32>().unwrap())
            .collect();

        to.iter().for_each(|to| {
            map.entry(*to)
                .and_modify(|vec| vec.push(from))
                .or_insert(Vec::from([from]));
        });

        map.entry(from)
            .and_modify(|vec| vec.extend(to.clone()))
            .or_insert(to);
        map
    });

    adjlist
}

fn part_1(input: &str) {
    let adjlist = make_adjlist(input);

    let corners = adjlist
        .iter()
        .filter_map(|(n, edges)| if edges.len() == 2 { Some(*n) } else { None })
        .collect::<Vec<_>>();

    let mut bfs = VecDeque::from(corners.iter().map(|n| (n, 0_u32, n)).collect::<Vec<_>>());
    let mut max_distance_to: HashMap<u32, u32> = HashMap::new();
    let mut visited: HashSet<(u32, u32)> = HashSet::new();
    while let Some((visiting, distance, origin)) = bfs.pop_front() {
        if !visited.insert((*visiting, *origin)) {
            continue;
        }

        // println!("{}", visiting);

        max_distance_to
            .entry(*visiting)
            .and_modify(|e| *e = (*e).max(distance))
            .or_insert(distance);

        bfs.extend(adjlist[visiting].iter().filter_map(|neighbor| {
            if visited.contains(&(*neighbor, *origin)) {
                None
            } else {
                Some((neighbor, distance + 1, origin))
            }
        }))
    }

    let center_id = max_distance_to
        .iter()
        .min_by_key(|(_, value)| *value)
        .unwrap()
        .0;

    println!("{}", center_id);
}

#[derive(Clone, Copy, Debug)]
struct Pos {
    x: i32,
    y: i32,
}

#[derive(Clone, Copy, Debug)]
struct Dir {
    dx: i32,
    dy: i32,
}

impl Pos {
    fn move_in_dir(&self, dir: &Dir) -> Self {
        Self {
            x: self.x + dir.dx,
            y: self.y + dir.dy,
        }
    }

    fn zero() -> Self {
        Self { x: 0, y: 0 }
    }
}

#[derive(Clone, Copy, Debug)]
enum Positionality {
    Pos(Pos),
    PosAndDir(Pos, Dir),
}

// works on two key facts
// 1. the given points form a vector space space since the differnce between them is two linearly
//    independent vectors
// 2. given a starting point, we can assign its position as (0,0), ans BFS expands out in the 4
//    quadrants centered at this origin point. If we reach an id x, we can compute its position
//    from the positions of the two adjacent square, OR based solely on the direction
//    if the tile being visisted is one of the "leading 4 points" of a DFS in the square
//
// Once we have computed the "positions"-rather, offsets from the origin-then we can transform
// them according to what they should actually be
//
// NOTE: I don't believe I correctly handle reflections
//
fn part_2(
    input: &str,
    start_id_and_pos: (u32, Pos),
    secondary_id_and_pos: (u32, Pos),
    target_id: u32,
) {
    let adjlist = make_adjlist(input);

    let start_id = start_id_and_pos.0;

    let mut id_pos: HashMap<u32, Positionality> = HashMap::new();
    let mut visited_from: HashMap<u32, Vec<Positionality>> = HashMap::new();

    id_pos.insert(start_id, Positionality::Pos(Pos { x: 0, y: 0 }));

    let parallel_neighbor_pairs = adjlist[&start_id]
        .iter()
        .combinations(2)
        .filter(|ids| {
            adjlist[ids[0]]
                .iter()
                .filter(|x| **x != start_id)
                .all(|x| !adjlist[ids[1]].contains(x))
        })
        .collect::<Vec<_>>();

    assert!(parallel_neighbor_pairs.len() == 2);

    visited_from.insert(
        *parallel_neighbor_pairs[0][0],
        vec![Positionality::PosAndDir(Pos::zero(), Dir { dx: 1, dy: 0 })],
    );
    visited_from.insert(
        *parallel_neighbor_pairs[0][1],
        vec![Positionality::PosAndDir(Pos::zero(), Dir { dx: -1, dy: 0 })],
    );
    visited_from.insert(
        *parallel_neighbor_pairs[1][0],
        vec![Positionality::PosAndDir(Pos::zero(), Dir { dx: 0, dy: 1 })],
    );
    visited_from.insert(
        *parallel_neighbor_pairs[1][1],
        vec![Positionality::PosAndDir(Pos::zero(), Dir { dx: 0, dy: -1 })],
    );

    let mut bfs = VecDeque::from(adjlist[&start_id].iter().collect::<Vec<_>>());
    while let Some(visiting) = bfs.pop_front() {
        if id_pos.contains_key(visiting) {
            continue;
        }

        match visited_from[visiting].len() {
            1 => match &visited_from[visiting][0] {
                Positionality::PosAndDir(pos, dir) => {
                    id_pos.insert(
                        *visiting,
                        Positionality::PosAndDir(pos.move_in_dir(dir), *dir),
                    );
                    visited_from.remove(visiting);
                }
                _ => panic!("not enough info"),
            },
            2 => match (&visited_from[visiting][0], &visited_from[visiting][1]) {
                (Positionality::PosAndDir(pos1, _), Positionality::PosAndDir(pos2, _))
                | (Positionality::PosAndDir(pos1, _), Positionality::Pos(pos2))
                | (Positionality::Pos(pos1), Positionality::PosAndDir(pos2, _))
                | (Positionality::Pos(pos1), Positionality::Pos(pos2)) => {
                    id_pos.insert(
                        *visiting,
                        Positionality::Pos(Pos {
                            x: pos1.x.abs().max(pos2.x.abs()) * (pos1.x + pos2.x).signum(),
                            y: pos1.y.abs().max(pos2.y.abs()) * (pos1.y + pos2.y).signum(),
                        }),
                    );
                    visited_from.remove(visiting);
                }
            },
            _ => panic!("bad"),
        }

        adjlist[visiting].iter().for_each(|neighbor| {
            if !id_pos.contains_key(neighbor) {
                visited_from
                    .entry(*neighbor)
                    .and_modify(|vec| vec.push(id_pos[visiting]))
                    .or_insert(vec![id_pos[visiting]]);
            }
        });

        bfs.extend(adjlist[visiting].iter());
    }

    let mut target_pos = match id_pos[&target_id] {
        Positionality::Pos(pos) | Positionality::PosAndDir(pos, _) => pos,
    };

    let secondary_pos = secondary_id_and_pos.1;
    let actual_secondary_pos_dx_to_primary = secondary_pos.x - start_id_and_pos.1.x;
    let actual_secondary_pos_dy_to_primary = secondary_pos.y - start_id_and_pos.1.y;

    // TODO: i think I need the 3 point, but it's fine
    match id_pos[&secondary_id_and_pos.0] {
        Positionality::Pos(pos) | Positionality::PosAndDir(pos, _) => {
            let mut generated_dx_to_secondary_pos = pos.x;
            let mut generated_dy_to_secondary_pos = pos.y;

            if actual_secondary_pos_dx_to_primary.abs() != generated_dx_to_secondary_pos.abs() {
                (generated_dx_to_secondary_pos, generated_dy_to_secondary_pos) =
                    (generated_dy_to_secondary_pos, generated_dx_to_secondary_pos);

                (target_pos.x, target_pos.y) = (target_pos.y, target_pos.x);
            }

            if actual_secondary_pos_dx_to_primary != generated_dx_to_secondary_pos {
                target_pos.x = -target_pos.x;
            }

            if actual_secondary_pos_dy_to_primary != generated_dy_to_secondary_pos {
                target_pos.y = -target_pos.y;
            }

            println!(
                "{},{}",
                start_id_and_pos.1.x + target_pos.x,
                start_id_and_pos.1.y + target_pos.y
            );
        }
    }

    // println!("{}", center_id);
}

fn main() {
    let input = std::io::stdin()
        .lines()
        .map(|s| s.unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    part_1(&input);
    part_2(
        &input,
        (3, Pos { x: 56, y: 35 }),
        (2, Pos { x: 29, y: 59 }),
        2026,
    );
}
