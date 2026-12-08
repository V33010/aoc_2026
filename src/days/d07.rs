use std::{collections::HashMap, vec};

use aoc_2026::*;
// const DEBUG: bool = false;
const DEBUG: bool = true;

fn cleanup_input(parsed_input: Vec<&str>) -> Vec<Vec<&str>> {
    let mut output_vec: Vec<Vec<&str>> = Vec::new();
    for item in parsed_input {
        output_vec.push(parse_location(item));
    }
    output_vec
}

fn find_loc_coordinate(cleaned_input: Vec<Vec<&str>>) -> HashMap<&str, Vec<i32>> {
    let mut loc_coordinate_map: HashMap<&str, Vec<i32>> = HashMap::new();

    loop {
        for item in &cleaned_input {
            if item[item.len() - 1] == "at" {
                let coordinate: Vec<i32> = item[1]
                    .split(',')
                    .map(|a| a.parse::<i32>().unwrap())
                    .collect();
                let loc: &str = item[0];
                loc_coordinate_map.insert(loc, coordinate);
                continue;
            }

            if item[item.len() - 1] == "from" {
                let reference_loc: &str = item[2];
                let loc: &str = item[0];

                if !loc_coordinate_map.contains_key(reference_loc) {
                    continue;
                } else {
                    let update_dist: Vec<i32> = item[1]
                        .split(',')
                        .map(|a| a.parse::<i32>().unwrap())
                        .collect();

                    let reference_coordinate: &Vec<i32> =
                        loc_coordinate_map.get(reference_loc).unwrap();

                    let true_coordinate: Vec<i32> = vec![
                        reference_coordinate[0] + update_dist[0],
                        reference_coordinate[1] + update_dist[1],
                    ];
                    loc_coordinate_map.insert(loc, true_coordinate);
                    continue;
                }
            }

            if item[item.len() - 1] == "between" {
                let reference_loc1: &str = item[1];
                let reference_loc2: &str = item[2];
                let loc: &str = item[0];
                if loc_coordinate_map.contains_key(reference_loc1)
                    && loc_coordinate_map.contains_key(reference_loc2)
                {
                    let reference_coordinate1: &Vec<i32> =
                        loc_coordinate_map.get(reference_loc1).unwrap();
                    let reference_coordinate2: &Vec<i32> =
                        loc_coordinate_map.get(reference_loc2).unwrap();

                    let true_x: i32 = (reference_coordinate1[0] + reference_coordinate2[0]) / 2;
                    let true_y: i32 = (reference_coordinate1[1] + reference_coordinate2[1]) / 2;
                    let true_coordinate: Vec<i32> = vec![true_x, true_y];
                    loc_coordinate_map.insert(loc, true_coordinate);
                    continue;
                } else {
                    continue;
                }
            }
        }

        if loc_coordinate_map.contains_key("SHOVEL") {
            break;
        }
    }

    loc_coordinate_map
}

fn get_variables(parsed_input: Vec<&str>) -> HashMap<&str, usize> {
    let mut var_to_col: HashMap<&str, usize> = HashMap::new();
    for item in parsed_input
        .iter()
        .map(|a| a.split_whitespace().collect::<Vec<&str>>())
    {
        let mut current_vars: Vec<&str> = Vec::new();
        if item[2] == "at" {
            let var: &str = item[0];
            current_vars.push(var);
        }

        if item[3] == "from" {
            let var1: &str = item[0];
            let var2: &str = item[4];
            current_vars.push(var1);
            current_vars.push(var2);
        }

        if item[2] == "between" {
            let var1: &str = item[0];
            let var2: &str = item[3];
            let var3: &str = item[5];

            current_vars.push(var1);
            current_vars.push(var2);
            current_vars.push(var3);
        }

        for var in current_vars {
            if !var_to_col.contains_key(var) {
                var_to_col.insert(var, var_to_col.len());
            }
        }
    }

    var_to_col
}

fn find_loc_coordinate_for_x(parsed_input: Vec<&str>) -> Vec<i32> {
    let var_to_col: HashMap<&str, usize> = get_variables(parsed_input.clone());
    let total_vars: usize = var_to_col.len();
    let total_instructions: usize = parsed_input.len();
    let mut matrix_x: Vec<Vec<f64>> = vec![vec![0.0; total_vars + 1]; total_instructions];
    let mut matrix_y: Vec<Vec<f64>> = vec![vec![0.0; total_vars + 1]; total_instructions];
    let x_col: usize = *var_to_col.get("X").unwrap();

    for (row_index, item) in parsed_input.iter().enumerate() {
        let parsed_location: Vec<&str> = parse_location(item);
        let code: &str = parsed_location[parsed_location.len() - 1];

        if code == "at" {
            let coordinate: Vec<i32> = parsed_location[1]
                .split(',')
                .map(|a| a.parse::<i32>().unwrap())
                .collect();
            let coordinate_x = coordinate[0];
            let coordinate_y = coordinate[1];
            let loc: &str = parsed_location[0];
            matrix_x[row_index][*var_to_col.get(loc).unwrap()] = 1.0;
            matrix_y[row_index][*var_to_col.get(loc).unwrap()] = 1.0;
            matrix_x[row_index][total_vars] = coordinate_x as f64;
            matrix_y[row_index][total_vars] = coordinate_y as f64;
        }

        if code == "from" {
            let reference_loc: &str = parsed_location[2];
            let loc: &str = parsed_location[0];

            let update_dist: Vec<i32> = parsed_location[1]
                .split(',')
                .map(|a| a.parse::<i32>().unwrap())
                .collect();

            let update_x = update_dist[0];
            let update_y = update_dist[1];

            matrix_x[row_index][*var_to_col.get(loc).unwrap()] = 1.0;
            matrix_y[row_index][*var_to_col.get(loc).unwrap()] = 1.0;
            matrix_x[row_index][*var_to_col.get(reference_loc).unwrap()] = -1.0;
            matrix_y[row_index][*var_to_col.get(reference_loc).unwrap()] = -1.0;

            matrix_x[row_index][total_vars] = update_x as f64;
            matrix_y[row_index][total_vars] = update_y as f64;
        }

        if code == "between" {
            let reference_loc1: &str = parsed_location[1];
            let reference_loc2: &str = parsed_location[2];
            let loc: &str = parsed_location[0];
            matrix_x[row_index][*var_to_col.get(loc).unwrap()] = 2.0;
            matrix_x[row_index][*var_to_col.get(reference_loc1).unwrap()] = -1.0;
            matrix_x[row_index][*var_to_col.get(reference_loc2).unwrap()] = -1.0;
            matrix_y[row_index][*var_to_col.get(loc).unwrap()] = 2.0;
            matrix_y[row_index][*var_to_col.get(reference_loc1).unwrap()] = -1.0;
            matrix_y[row_index][*var_to_col.get(reference_loc2).unwrap()] = -1.0;
        }
    }

    // matrix_x and matrix_y are formed
    let x_coordinate: f64 = gauss_jordan(matrix_x, x_col);
    let y_coordinate: f64 = gauss_jordan(matrix_y, x_col);
    println!("x_coordinate: {x_coordinate}, y_coordinate: {y_coordinate}");
    vec![0]
}

fn find_max_col(matrix: &[Vec<f64>], col: usize, pivot: usize) -> (usize, f64) {
    let total_rows = matrix.len();
    let total_cols = matrix[0].len();
    let mut current_row: usize = pivot;
    if col >= total_cols {
        panic!("col: {col} is outside total_cols: {total_cols} of matrix");
    }
    let mut max_col: f64 = matrix[current_row][col];
    for (row_index, row) in matrix.iter().enumerate().take(total_rows).skip(pivot) {
        // for row_index in pivot..total_rows {

        if row[col].abs() > max_col.abs() {
            current_row = row_index;
            max_col = row[col];
        }
    }
    (current_row, max_col)
}

fn normalize_row(matrix: &mut [Vec<f64>], row: usize, col: usize) {
    // takes the matrix, normalizes row=row at matrix[row][col]

    let target: f64 = matrix[row][col];
    if target.abs() < 1e-9 {
        panic!("divide by zero at row: {row}, col: {col}");
    }
    for col_index in col..matrix[row].len() {
        matrix[row][col_index] /= target
    }
}

fn perform_elimination(matrix: &mut [Vec<f64>], pivot: usize, col: usize) {
    for target_row in 0..matrix.len() {
        if target_row == pivot {
            continue;
        }
        eliminate_once(matrix, pivot, target_row, col);
    }
}

fn eliminate_once(matrix: &mut [Vec<f64>], pivot: usize, target_row: usize, col: usize) {
    let target: f64 = matrix[target_row][col];

    for i in 0..matrix[pivot].len() {
        matrix[target_row][i] -= target * matrix[pivot][i];
    }
}

fn find_value_in_column(matrix: &[Vec<f64>], target_var_index: usize) -> f64 {
    for row in 0..matrix.len() {
        if (matrix[row][target_var_index] - 1.0).abs() < 1e-9 {
            return matrix[row][matrix[row].len() - 1];
        }
    }
    panic!("matix for target_var_index: {target_var_index} does not have a 1")
}

fn gauss_jordan(mut matrix: Vec<Vec<f64>>, target_var_index: usize) -> f64 {
    // target_var_index: column index of the target variable
    // does gauss jordan elim
    // and returns the found value
    // provided matrix will be a matrix of size [total_instructions][total_vars + 1]
    let mut pivot: usize = 0;
    let total_cols = matrix[0].len();
    let total_rows = matrix.len();
    for col in 0..total_cols - 1 {
        dprintln!("{pivot}");
        if pivot == total_rows {
            break;
        }
        // find the biggest value in this column for row >= pivot
        // and the row where this value is in
        let (row_index_where_max_col, max_col) = find_max_col(&matrix, col, pivot);
        if max_col.abs() < 1e-9 {
            continue;
        }

        // swap rows
        if row_index_where_max_col != pivot {
            matrix.swap(pivot, row_index_where_max_col);
        }

        // normalize row at given column
        normalize_row(&mut matrix, pivot, col);

        // elimination
        perform_elimination(&mut matrix, pivot, col);

        pivot += 1;
    }

    find_value_in_column(&matrix, target_var_index)
}

fn find_shovel_loc(loc_coordinate_map: HashMap<&str, Vec<i32>>) -> Vec<i32> {
    loc_coordinate_map.get("SHOVEL").unwrap().clone()
}

fn parse_location(input_str: &str) -> Vec<&str> {
    // codes
    // 1: exact (at)
    // 2: from <x>
    // 3: between <x> and <y>

    let mut output_vec: Vec<&str> = Vec::new();
    let input_vec: Vec<&str> = input_str.split_whitespace().collect();
    output_vec.push(input_vec[0]);

    if input_str.contains("at") {
        // output_vec: [x, coordinates, at code]
        // put the coordinates in output_vec
        output_vec.push(input_vec[input_vec.len() - 1]);

        // put the code in output_vec
        output_vec.push(input_vec[2]);

        dprintln!("output_vec: {output_vec:?}");
        return output_vec;
    }

    if input_str.contains("from") {
        // output_vec: [x, coordinate, y, from code]
        // put the coordinates in output_vec
        output_vec.push(input_vec[2]);

        // put the code in output_vec
        output_vec.push(input_vec[4]);
        output_vec.push(input_vec[3]);

        dprintln!("output_vec: {output_vec:?}");
        return output_vec;
    }

    if input_str.contains("between") {
        // output_vec: [x, y, z, between code]
        // push <y>
        output_vec.push(input_vec[3]);

        // push <z>
        output_vec.push(input_vec[5]);

        // push code "between"
        output_vec.push(input_vec[2]);

        dprintln!("output_vec: {output_vec:?}");
        return output_vec;
    }

    panic!("unable to parse: {input_str}")
}

pub fn part_01(input: &str) -> usize {
    let parsed_input = parse_input(input);
    dprintln!("parsed_input: {parsed_input:?}");
    let cleaned_input: Vec<Vec<&str>> = cleanup_input(parsed_input);
    dprintln!("cleaned_input: {cleaned_input:?}");
    let loc_coordinate_map: HashMap<&str, Vec<i32>> = find_loc_coordinate(cleaned_input);
    let shovel_coordinate: Vec<i32> = find_shovel_loc(loc_coordinate_map);
    println!("shovel_coordinate: {shovel_coordinate:?}");
    0
}

// fn find_x_coordinate(loc_coordinate_map: HashMap<&str, Vec<i32>>) -> Vec<i32> {
//     if !loc_coordinate_map.contains_key("X") {
//         panic!("unable to find X in map")
//     }
//     loc_coordinate_map.get("X").unwrap().clone()
// }

pub fn part_02(input: &str) -> usize {
    let parsed_input = parse_input(input);
    dprintln!("parsed_input: {parsed_input:?}");
    let cleaned_input: Vec<Vec<&str>> = cleanup_input(parsed_input.clone());
    dprintln!("cleaned_input: {cleaned_input:?}");
    let _x_coordinate: Vec<i32> = find_loc_coordinate_for_x(parsed_input);
    // println!("X_coordinate: {x_coordinate:?}");
    0
}
