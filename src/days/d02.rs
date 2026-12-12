use aoc_2026::parse_input;
// use std::collections::HashMap;

// movement: roygbv

fn get_index(char_in: char) -> usize {
    match char_in {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Invalid waypoint character"),
    }
}

fn rearrange(vec_in: Vec<char>) -> Vec<char> {
    let waypoints: Vec<char> = vec!['r', 'v', 'b', 'g', 'y', 'o'];
    let mut output_vec: Vec<char> = Vec::new();
    for item in waypoints {
        let count = vec_in.iter().filter(|&a| *a == item).count();
        output_vec.extend_from_slice(&vec![item; count]);
    }

    output_vec
}

pub fn part_01(input: &str) -> usize {
    let parsed_input: Vec<char> = parse_input(input)[0].chars().collect::<Vec<char>>();
    let mut distance: usize = 0;
    let mut current_char: char = 'r';

    // println!("{parsed_input:?}");
    for char_item in parsed_input {
        let next_char: char = char_item;
        let temp_distance: i32 = i32::try_from(get_index(next_char)).unwrap()
            - i32::try_from(get_index(current_char)).unwrap();
        let output_distance = if temp_distance <= 0 {
            usize::try_from(temp_distance + 6).unwrap()
        } else {
            usize::try_from(temp_distance).unwrap()
        };
        current_char = next_char;
        distance += output_distance;
    }
    distance
}

pub fn part_02(input: &str) -> usize {
    let parsed_input = parse_input(input)[0].chars().collect::<Vec<char>>();
    let rearranged_input = rearrange(parsed_input);
    let mut current_char: char = 'r';
    let mut distance = 0;

    // println!("{rearranged_input:?}");
    for char_item in rearranged_input {
        let next_char: char = char_item;

        // println!("next_char: {next_char}");
        let temp_distance: i32 = i32::try_from(get_index(next_char)).unwrap()
            - i32::try_from(get_index(current_char)).unwrap();
        let output_distance = if temp_distance <= 0 {
            usize::try_from(temp_distance + 6).unwrap()
        } else {
            usize::try_from(temp_distance).unwrap()
        };
        current_char = next_char;
        // println!("output_distance: {output_distance}");

        distance += output_distance;
    }
    distance
}
