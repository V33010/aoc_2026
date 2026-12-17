use aoc_2026::dprintln;
use aoc_2026::*;
use std::collections::HashMap;
const DEBUG: bool = true;
mod exit_lengths {
    use aoc_2026::dprintln;
    use std::collections::{HashMap, VecDeque};
    const DEBUG: bool = true;

    #[derive(Debug, Clone)]
    pub struct Room {
        name: char,
        recursive_mode: Vec<Vec<char>>,
        mundane_mode: Vec<Vec<char>>,
    }

    pub fn get_all_exit_lengths(
        room: &Room,
        side_length: usize,
    ) -> HashMap<(char, char), Option<usize>> {
        // find all exit lengths for 1 given room
        // location of exit is at midpoint of each side
        let midpoint: usize = side_length / 2;
        let mut exit_locs: HashMap<char, (usize, usize)> = HashMap::new();
        exit_locs.insert('u', (0, midpoint));
        exit_locs.insert('d', (side_length - 1, midpoint));
        exit_locs.insert('l', (midpoint, 0));
        exit_locs.insert('r', (midpoint, side_length - 1));

        let mut exit_lengths: HashMap<(char, char), Option<usize>> = HashMap::new();

        // do 4c2 on exit_locs.
        // save the key as tuple of the 2 chars used.
        // value will be the get_exit_length(room, entry, exit, side_length)

        for exit1 in exit_locs.keys() {
            for exit2 in exit_locs.keys() {
                if exit_lengths.contains_key(&(*exit1, *exit2))
                    || exit_lengths.contains_key(&(*exit2, *exit1))
                    || exit1 == exit2
                {
                    continue;
                }

                let exit_length = get_exit_length(
                    room,
                    *((exit_locs.get(exit1)).unwrap()),
                    *((exit_locs.get(exit2)).unwrap()),
                    side_length,
                );

                exit_lengths.insert((*exit1, *exit2), exit_length);
            }
        }

        exit_lengths
    }
    pub fn get_exit_length(
        room: &Room,
        entry: (usize, usize),
        exit: (usize, usize),
        side_length: usize,
    ) -> Option<usize> {
        // run bfs from entry till reach exit or not
        if room.mundane_mode[entry.0][entry.1] == '#' || room.mundane_mode[exit.0][exit.1] == '#' {
            return None;
        }

        let mut visited = vec![vec![false; side_length]; side_length];
        let mut exploration: VecDeque<((usize, usize), usize)> = VecDeque::new();
        exploration.push_front((entry, 0));
        visited[entry.0][entry.1] = true;

        while let Some(((i, j), dist)) = exploration.pop_back() {
            if (i, j) == exit {
                return Some(dist);
            }

            if i > 0 {
                let elem_up = room.mundane_mode[i - 1][j];
                if elem_up == '.' && !visited[i - 1][j] {
                    visited[i - 1][j] = true;
                    exploration.push_front(((i - 1, j), dist + 1));
                }
            }

            if i < side_length - 1 {
                let elem_down = room.mundane_mode[i + 1][j];
                if elem_down == '.' && !visited[i + 1][j] {
                    visited[i + 1][j] = true;
                    exploration.push_front(((i + 1, j), dist + 1));
                }
            }

            if j < side_length - 1 {
                let elem_right = room.mundane_mode[i][j + 1];
                if elem_right == '.' && !visited[i][j + 1] {
                    visited[i][j + 1] = true;
                    exploration.push_front(((i, j + 1), dist + 1));
                }
            }

            if j > 0 {
                let elem_left = room.mundane_mode[i][j - 1];
                if elem_left == '.' && !visited[i][j - 1] {
                    visited[i][j - 1] = true;
                    exploration.push_front(((i, j - 1), dist + 1));
                }
            }
        }

        None
    }

    pub fn get_all_room_exit_lengths(
        all_rooms: HashMap<char, Room>,
        side_length: usize,
    ) -> HashMap<char, HashMap<(char, char), Option<usize>>> {
        let mut all_room_exit_lengths: HashMap<char, HashMap<(char, char), Option<usize>>> =
            HashMap::new();
        for room_name in all_rooms.keys() {
            let current_room: Room = (all_rooms.get(room_name).unwrap()).clone();
            let all_exits_for_current_room: HashMap<(char, char), Option<usize>> =
                get_all_exit_lengths(&current_room, side_length);
            all_room_exit_lengths.insert(*room_name, all_exits_for_current_room);
        }

        all_room_exit_lengths
    }

    pub fn get_room_size(parsed_input: &Vec<&str>) -> usize {
        // find length of 1 room
        let mut room_size: usize = 0;
        for (i, item) in parsed_input.iter().enumerate() {
            let next = parsed_input[i + 1];
            if *item.to_string() == *"" && next.is_empty() {
                break;
            }
            room_size += 1;
        }
        room_size
    }

    pub fn parse_room(room_vec: Vec<&str>, room_size: usize) -> Room {
        let room_name_elem = room_vec[0];
        let room_name_vec: Vec<&str> = room_name_elem.split("\"").collect();
        let room_name: char = room_name_vec[1].to_string().parse::<char>().unwrap();
        dprintln!("room_name: {room_name}");

        let side_length: usize = (room_size - 3) / 2;

        let recursive_mode: Vec<Vec<char>> = room_vec[2..2 + side_length]
            .to_vec()
            .iter()
            .map(|a| a.chars().collect())
            .collect();

        let mundane_mode: Vec<Vec<char>> = room_vec[3 + side_length..]
            .to_vec()
            .iter()
            .map(|a| a.chars().collect())
            .collect();

        let output_room: Room = Room {
            name: room_name,
            recursive_mode,
            mundane_mode,
        };
        // dprintln!("recursive_mode: {recursive_mode:?}");
        // dprintln!("mundane_mode: {mundane_mode:?}");
        output_room
    }

    pub fn check_room_size(room: &Room, room_size: usize) -> bool {
        let side_length = (room_size - 3) / 2;
        if room.recursive_mode.len() != side_length {
            return false;
        }
        if room.mundane_mode.len() != side_length {
            return false;
        }
        true
    }

    pub fn check_all_rooms(room_map: &HashMap<char, Room>, room_size: usize) {
        for room in room_map.values() {
            if !check_room_size(room, room_size) {
                panic!("room: {room:?} does not pass size check for room_size: {room_size}");
            }
        }
        dprintln!("All rooms pass size check");
    }

    pub fn separate_rooms(parsed_input: Vec<&str>, room_size: usize) -> Vec<Vec<&str>> {
        let mut separated_rooms: Vec<Vec<&str>> = Vec::new();
        let mut temp: Vec<&str> = Vec::new();
        let mut i: usize = 0;

        while i < parsed_input.len() {
            if temp.len() == room_size {
                separated_rooms.push(temp.clone());
                temp = Vec::new();
                i += 2;
                continue;
            }
            temp.push(parsed_input[i]);
            i += 1;
        }

        if !temp.is_empty() {
            separated_rooms.push(temp);
        }

        separated_rooms
    }

    pub fn parse_all_rooms(
        separated_rooms: Vec<Vec<&str>>,
        room_size: usize,
    ) -> HashMap<char, Room> {
        let mut output: HashMap<char, Room> = HashMap::new();
        for room in separated_rooms {
            let parsed_room: Room = parse_room(room, room_size);
            output.insert(parsed_room.name, parsed_room);
        }
        output
    }
}

pub fn part_01(input: &str) -> usize {
    let mut parsed_input: Vec<&str> = parse_input(input);
    parsed_input.push("");

    // dprintln!("parsed_input: {parsed_input:?}");

    let room_size: usize = exit_lengths::get_room_size(&parsed_input);
    // dprintln!("room_size: {room_size}");

    let side_length: usize = (room_size - 3) / 2;

    let separated_rooms: Vec<Vec<&str>> = exit_lengths::separate_rooms(parsed_input, room_size);
    let total_rooms: usize = separated_rooms.len();
    dprintln!("total_rooms: {total_rooms}");
    // dprintln!("separated_rooms: {separated_rooms:?}");

    let parsed_all_rooms: HashMap<char, exit_lengths::Room> =
        exit_lengths::parse_all_rooms(separated_rooms, room_size);
    // dprintln!("parse_all_rooms: {parsed_all_rooms:?}");

    exit_lengths::check_all_rooms(&parsed_all_rooms, room_size);

    let all_room_exit_lengths =
        exit_lengths::get_all_room_exit_lengths(parsed_all_rooms, side_length);
    dprintln!("all_room_exit_lengths: {all_room_exit_lengths:?}");

    0
}

pub fn part_02(input: &str) -> usize {
    0
}
