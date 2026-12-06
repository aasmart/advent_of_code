fn is_tree(c: char) -> bool {
    c == '#'
}

fn part_1(grid: &[Vec<char>]) {
    let total_squares = grid
        .iter()
        .enumerate()
        .fold(0, |total_squares, (row, chars_in_row)| {
            total_squares
                + chars_in_row
                    .iter()
                    .enumerate()
                    .fold(
                        (0, Vec::new()),
                        |(squares_in_row, mut prev_cols_of_trees_in_row),
                         (curr_tile_col, curr_tile)| {
                            if !is_tree(*curr_tile) {
                                return (squares_in_row, prev_cols_of_trees_in_row);
                            }
                            let new_squares = prev_cols_of_trees_in_row.iter().fold(
                                0,
                                |num_squares_formed, prev_tile_col| {
                                    let delta = curr_tile_col - prev_tile_col;

                                    if row + delta < grid.len()
                                        && is_tree(grid[row + delta][*prev_tile_col])
                                        && is_tree(grid[row + delta][curr_tile_col])
                                    {
                                        num_squares_formed + 1
                                    } else {
                                        num_squares_formed
                                    }
                                },
                            );

                            prev_cols_of_trees_in_row.push(curr_tile_col);

                            (squares_in_row + new_squares, prev_cols_of_trees_in_row)
                        },
                    )
                    .0
        });

    println!("{}", total_squares);
}

struct Pos {
    row: usize,
    col: usize,
}

impl Pos {
    fn in_bounds<T>(&self, vec: &[Vec<T>]) -> bool {
        self.row < vec.len() && self.col < vec[self.row].len()
    }

    fn get_from<T: Copy>(&self, vec: &[Vec<T>]) -> T {
        vec[self.row][self.col]
    }
}

// works by scanning through the grid and accumulating all of the previous tree tiles
// each tree scans through the previous trees, and computes the other possible positions
// of the corners of a square that could be made with that tree. This happens only if the
// tree we're currently at is to the LEFT of the older tree. This is done to avoid double-counting.
// In other words, to check if a square exists, we only project the current edge down/righ
fn part_2(grid: &[Vec<char>]) {
    let total_squares = grid.iter().enumerate().fold(
        (0, Vec::new()),
        |(total_squares, mut pos_of_prev_trees), (curr_tile_row, chars_in_row)| {
            (
                total_squares
                    + chars_in_row.iter().enumerate().fold(
                        0,
                        |squares_in_row, (curr_tile_col, curr_tile)| {
                            if !is_tree(*curr_tile) {
                                return squares_in_row;
                            }

                            let new_squares = pos_of_prev_trees.iter().fold(
                                0,
                                |num_squares_formed, prev_tree_pos: &Pos| {
                                    let row_delta =
                                        (curr_tile_row as i64) - (prev_tree_pos.row as i64);
                                    let col_delta =
                                        (curr_tile_col as i64) - (prev_tree_pos.col as i64);

                                    // only choose a left corner of the square to avoid
                                    // double counting
                                    if col_delta > 0 {
                                        return num_squares_formed;
                                    }

                                    // compute the other two posible positions of the square
                                    let corner1 = Pos {
                                        row: curr_tile_row + col_delta.unsigned_abs() as usize,
                                        col: curr_tile_col + row_delta as usize,
                                    };
                                    let corner2 = Pos {
                                        row: prev_tree_pos.row + col_delta.unsigned_abs() as usize,
                                        col: prev_tree_pos.col + row_delta as usize,
                                    };

                                    if !corner1.in_bounds(grid) || !corner2.in_bounds(grid) {
                                        return num_squares_formed;
                                    }

                                    if is_tree(corner1.get_from(grid))
                                        && is_tree(corner2.get_from(grid))
                                    {
                                        num_squares_formed + 1
                                    } else {
                                        num_squares_formed
                                    }
                                },
                            );

                            pos_of_prev_trees.push(Pos {
                                row: curr_tile_row,
                                col: curr_tile_col,
                            });

                            squares_in_row + new_squares
                        },
                    ),
                pos_of_prev_trees,
            )
        },
    );

    println!("{}", total_squares.0);
}

fn main() {
    let grid = std::io::stdin()
        .lines()
        .map(|e| e.unwrap().chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    part_1(&grid);
    part_2(&grid);
}
