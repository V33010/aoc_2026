use aoc_2026::*;
const DEBUG: bool = true;

fn pad_grid(input: &[Vec<char>]) -> Vec<Vec<char>> {
    let mut output: Vec<Vec<char>> = Vec::new();
    let input_length: usize = input.len();
    let barrier_vec: Vec<char> = vec!['#'; input_length + 2];
    output.push(barrier_vec.clone());
    for line in input {
        let mut updated_vec: Vec<char> = vec!['#'];
        updated_vec.extend_from_slice(line);
        updated_vec.push('#');
        output.push(updated_vec);
    }
    output.push(barrier_vec);

    output
}

fn print_grid(grid: &Vec<Vec<char>>) {
    for line in grid {
        dprintln!("{line:?}");
    }
}

fn solve_grid_once(grid: &mut Vec<Vec<char>>) {
    let obstruct_up: Vec<char> = vec!['#', 'L', 'J'];
    let obstruct_down: Vec<char> = vec!['#', 'F', '7'];
    let obstruct_left: Vec<char> = vec!['#', 'J', '7'];
    let obstruct_right: Vec<char> = vec!['#', 'F', 'L'];

    let connector_up: Vec<char> = vec!['F', '7', '|'];
    let connector_down: Vec<char> = vec!['L', 'J', '|'];
    let connector_left: Vec<char> = vec!['F', 'L', '-'];
    let connector_right: Vec<char> = vec!['J', '7', '-'];

    let grid_height: usize = grid.len();
    let grid_width: usize = grid[0].len();

    todo!()
}

pub fn part_01(input: &str) -> usize {
    let parsed_input: Vec<Vec<char>> = parse_input(input)
        .iter()
        .map(|a| a.chars().collect())
        .collect();
    // dprintln!("parse_input: {parsed_input:?}");
    // print_grid(&parsed_input);

    let padded_grid: Vec<Vec<char>> = pad_grid(&parsed_input);
    print_grid(&padded_grid);
    0
}

pub fn part_02(input: &str) -> usize {
    0
}
