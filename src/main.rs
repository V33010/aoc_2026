mod days;

use std::{env, fs};

fn run_day(day: &str, file: &str) {
    let input = fs::read_to_string(format!("inputs/{day}/{file}"))
        .unwrap_or_else(|_| panic!("Missing inputs/{day}/{file}"));

    match day {
        "d00" => {
            println!("Part 1: {}", days::d00::part_01(&input));
            println!("Part 2: {}", days::d00::part_02(&input));
        }
        "d01" => {
            println!("Part 1: {}", days::d01::part_01(&input));
            println!("Part 2: {}", days::d01::part_02(&input));
        }
        "d02" => {
            println!("Part 1: {}", days::d02::part_01(&input));
            println!("Part 2: {}", days::d02::part_02(&input));
        }
        "d03" => {
            println!("Part 1: {}", days::d03::part_01(&input));
            println!("Part 2: {}", days::d03::part_02(&input));
        }
        "d04" => {
            println!("Part 1: {}", days::d04::part_01(&input));
            println!("Part 2: {}", days::d04::part_02(&input));
        }
        "d05" => {
            println!("Part 1: {}", days::d05::part_01(&input));
            println!("Part 2: {}", days::d05::part_02(&input));
        }
        "d06" => {
            println!("Part 1: {}", days::d06::part_01(&input));
            println!("Part 2: {}", days::d06::part_02(&input));
        }
        "d07" => {
            println!("Part 1: {}", days::d07::part_01(&input));
            println!("Part 2: {}", days::d07::part_02(&input));
        }
        "d08" => {
            println!("Part 1: {}", days::d08::part_01(&input));
            println!("Part 2: {}", days::d08::part_02(&input));
        }
        "d09" => {
            println!("Part 1: {}", days::d09::part_01(&input));
            println!("Part 2: {}", days::d09::part_02(&input));
        }
        "d11" => {
            println!("Part 1: {}", days::d11::part_01(&input));
            println!("Part 2: {}", days::d11::part_02(&input));
        }
        "d10" => {
            println!("Part 1: {}", days::d10::part_01(&input));
            println!("Part 2: {}", days::d10::part_02(&input));
        }
        "d12" => {
            println!("Part 1: {}", days::d12::part_01(&input));
            println!("Part 2: {}", days::d12::part_02(&input));
        }
        // [DAYS_MATCH]
        _ => panic!("Unknown day: {day}"),
    }
}

fn main() {
    let day = env::args()
        .nth(1)
        .expect("Specify a day, e.g.: cargo run -- d01");
    run_day(&day, "main.txt");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d00() {
        run_day("d00", "test.txt");
    }

    #[test]
    fn d01() {
        run_day("d01", "test.txt");
    }

    #[test]
    fn d02() {
        run_day("d02", "test.txt");
    }

    #[test]
    fn d03() {
        run_day("d03", "test.txt");
    }

    #[test]
    fn d04() {
        run_day("d04", "test.txt");
    }

    #[test]
    fn d05() {
        run_day("d05", "test.txt");
    }

    #[test]
    fn d06() {
        run_day("d06", "test.txt");
    }

    #[test]
    fn d07() {
        run_day("d07", "test.txt");
    }

    #[test]
    fn d08() {
        run_day("d08", "test.txt");
    }

    #[test]
    fn d09() {
        run_day("d09", "test.txt");
    }

    #[test]
    fn d11() {
        run_day("d11", "test.txt");
    }

    #[test]
    fn d10() {
        run_day("d10", "test.txt");
    }

    #[test]
    fn d12() {
        run_day("d12", "test.txt");
    }

    // [DAYS_TEST]
}
