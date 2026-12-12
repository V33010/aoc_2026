use aoc_2026::{dprintln, parse_input};
const DEBUG: bool = false; // Controls prints ONLY for this file

fn count_squares_once(input_grid: &[Vec<char>], square_size: usize) -> usize {
    let mut count: usize = 0;
    let grid_side_length = input_grid.len();
    let search_space = grid_side_length - square_size;
    for i in 0..search_space {
        for j in 0..search_space {
            let char_tl: char = input_grid[i][j];
            let char_tr: char = input_grid[i][j + square_size];
            let char_bl: char = input_grid[i + square_size][j];
            let char_br: char = input_grid[i + square_size][j + square_size];
            if char_tl == '#' && char_tr == '#' && char_bl == '#' && char_br == '#' {
                count += 1;
            }
        }
    }
    count
}

fn count_rotated_squares(input_grid: &[Vec<char>]) -> usize {
    let rows = input_grid.len() as isize;
    let cols = input_grid[0].len() as isize;
    let mut count = 0;
    let mut tree_locs: Vec<(isize, isize)> = Vec::new();
    for (i, _) in input_grid.iter().enumerate() {
        for (j, _) in input_grid[i].iter().enumerate().take(input_grid[i].len()) {
            if input_grid[i][j] == '#' {
                tree_locs.push((i as isize, j as isize));
            }
        }
    }

    for &(i1, j1) in &tree_locs {
        for &(i2, j2) in &tree_locs {
            if i1 == i2 && j1 == j2 {
                continue;
            }
            let di = i2 - i1;
            let dj = j2 - j1;

            let i3 = i2 + dj;
            let j3 = j2 - di;

            let i4 = i1 + dj;
            let j4 = j1 - di;

            if i3 >= 0
                && i3 < rows
                && j3 >= 0
                && j3 < cols
                && i4 >= 0
                && i4 < rows
                && j4 >= 0
                && j4 < cols
                && input_grid[i3 as usize][j3 as usize] == '#'
                && input_grid[i4 as usize][j4 as usize] == '#'
            {
                count += 1;
            }
        }
    }
    count / 4
}

fn count_squares_total(input_grid: Vec<Vec<char>>) -> usize {
    let mut count = 0;
    let grid_side_length = input_grid.len();
    for square_size in 1..grid_side_length {
        dprintln!("square_size: {square_size}");
        let current_count = count_squares_once(&input_grid, square_size);
        dprintln!("current_count: {current_count}");
        count += count_squares_once(&input_grid, square_size);
    }
    count
}

fn input_to_grid(parsed_input: Vec<&str>) -> Vec<Vec<char>> {
    let mut output: Vec<Vec<char>> = Vec::new();
    for item in parsed_input {
        let temp = item.trim().chars().collect();
        output.push(temp);
    }
    output
}

pub fn part_01(input: &str) -> usize {
    let parsed_input = parse_input(input);
    // dprintln!("{parsed_input:?}");
    for item in &parsed_input {
        dprintln!("{item}");
    }

    let grid_input = input_to_grid(parsed_input);
    let length_horizontal = grid_input[0].len();
    let length_vertial = grid_input.len();
    println!("length_horizontal: {length_horizontal}, length_vertial: {length_vertial}");
    for item in &grid_input {
        dprintln!("{item:?}");
    }

    let total_squares = count_squares_total(grid_input);
    println!("total_squares: {total_squares}");

    total_squares
}

pub fn part_02(input: &str) -> usize {
    let parsed_input = parse_input(input);
    // dprintln!("{parsed_input:?}");
    for item in &parsed_input {
        dprintln!("{item}");
    }

    let grid_input = input_to_grid(parsed_input);
    let length_horizontal = grid_input[0].len();
    let length_vertial = grid_input.len();
    println!("length_horizontal: {length_horizontal}, length_vertial: {length_vertial}");
    for item in &grid_input {
        dprintln!("{item:?}");
    }

    let total_squares = count_rotated_squares(&grid_input);
    println!("total_squares: {total_squares}");

    total_squares
}
