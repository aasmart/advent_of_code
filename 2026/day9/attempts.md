```rust
impl UnionFind {
    fn new() -> Self {
        Self {
            segment_parents: vec![],
            pos_to_segment_id: HashMap::new(),
        }
    }
    fn add_segment(&mut self, posA: &Pos, posB: &Pos) {
        let segment_id = self.segment_parents.len();
        self.segment_parents.push(segment_id);
        self.pos_to_segment_id.insert(posA.clone(), segment_id);
        self.pos_to_segment_id.insert(posB.clone(), segment_id);
    }

    fn find(&mut self, pos: &Pos) -> usize {
        let segment_id = self.pos_to_segment_id[pos];
        if self.segment_parents[segment_id] == segment_id {
            return segment_id;
        }

        self.segment_parents[segment_id] = self.find(pos);
        self.segment_parents[segment_id]
    }

    fn merge_segments(&mut self, posA: &Pos, posB: &Pos) {
        let posA_parent = self.find(posA);
        self.segment_parents[posA_parent] = self.find(posB);
    }
}

#[derive(Debug)]
struct Cluster {
    nodes: Vec<(Pos, Direction)>,
}

fn part_2(grid: &mut Vec<Vec<Tile>>) -> u64 {
    println!("{}", part_1(grid));

    let view = grid
        .iter()
        .map(|row| row.iter().map(|tile| tile.typ).collect())
        .collect::<Vec<String>>()
        .join("\n");

    println!("{}", view);

    let mut uf = UnionFind::new();

    let mut visited: HashSet<Pos> = HashSet::new();
    let grid_width = grid[0].len();
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid_width {
            let pos = Pos { row_idx, col_idx };

            if visited.contains(&pos) {
                continue;
            }

            let tile_typ = pos.index_into(grid).typ;
            let segment = ALL_DIRS
                .iter()
                .filter(|dir| follow_tile_in_dir(dir, tile_typ).is_some())
                .cloned()
                .map(|mut dir| {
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
                    }

                    prev_pos
                })
                .collect::<Vec<Pos>>();

            assert!(segment.len() == 2 || segment.is_empty());

            if !segment.is_empty() {
                uf.add_segment(&segment[0], &segment[1]);
            }
        }
    }

    println!("{:?}", uf.segment_parents.len());

    println!("{:?}", clusters);

    panic!("rip");
}
    let mut clusters: Vec<Cluster> = Vec::new();

    let mut visited: HashSet<Pos> = HashSet::new();
    let grid_width = grid[0].len();
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid_width {
            let pos = Pos { row_idx, col_idx };
            if !is_empty(pos.index_into(grid)) || visited.contains(&pos) {
                continue;
            }

            let mut cluster = Cluster { nodes: vec![] };

            let mut bfs = VecDeque::from(vec![(pos.clone(), (0, 0))]);
            while let Some((front_pos, front_dir)) = bfs.pop_front() {
                let tile = front_pos.index_into(grid);

                // if it's a non-empty tile, see if it's a segment stub that is connected to this
                // empty space
                if !is_empty(tile) {
                    if follow_tile_in_dir(&front_dir, tile.typ).is_some() {
                        cluster
                            .nodes
                            .push((front_pos, reverse_direction(&front_dir)));
                    }
                    continue;
                }

                if visited.contains(&front_pos) {
                    continue;
                }

                visited.insert(front_pos.clone());

                // get tiles in 4 dirs
                bfs.extend(ALL_DIRS.iter().cloned().filter_map(|dir| {
                    front_pos
                        .move_in_dir_within_grid(dir, grid)
                        .map(|pos| (pos, dir))
                }));
            }

            clusters.push(cluster);
        }
    }


```
