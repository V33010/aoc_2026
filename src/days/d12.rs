use std::collections::HashMap;

use aoc_2026::*;
const DEBUG: bool = true;

#[derive(Debug)]
struct Room {
    name: char,
    recursive_mode: Vec<Vec<char>>,
    mundane_mode: Vec<Vec<char>>,
}

fn get_room_size(parsed_input: &Vec<&str>) -> usize {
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

fn parse_room(room_vec: Vec<&str>, room_size: usize) -> Room {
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

fn check_room_size(room: &Room, room_size: usize) -> bool {
    if room.recursive_mode.len() != room_size {
        return false;
    }
    if room.mundane_mode.len() != room_size {
        return false;
    }
    true
}

fn check_all_rooms(room_vec: &Vec<Room>, room_size: usize) -> bool {
    for room in room_vec {
        if !check_room_size(room, room_size) {
            return false;
        }
    }
    true
}

fn separate_rooms(parsed_input: Vec<&str>, room_size: usize) -> Vec<Vec<&str>> {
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

fn parse_all_rooms(separated_rooms: Vec<Vec<&str>>, room_size: usize) -> HashMap<char, Room> {
    let mut output: HashMap<char, Room> = HashMap::new();
    for room in separated_rooms {
        let parsed_room: Room = parse_room(room, room_size);
        output.insert(parsed_room.name, parsed_room);
    }
    output
}

pub fn part_01(input: &str) -> usize {
    let mut parsed_input: Vec<&str> = parse_input(input);
    parsed_input.push("");

    dprintln!("parsed_input: {parsed_input:?}");

    let room_size: usize = get_room_size(&parsed_input);
    dprintln!("room_size: {room_size}");

    let separated_rooms: Vec<Vec<&str>> = separate_rooms(parsed_input, room_size);
    dprintln!("separated_rooms: {separated_rooms:?}");

    let parsed_all_rooms: HashMap<char, Room> = parse_all_rooms(separated_rooms, room_size);
    dprintln!("parse_all_rooms: {parsed_all_rooms:?}");

    0
}

pub fn part_02(input: &str) -> usize {
    0
}
