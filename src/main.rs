use std::env;
use std::fs;

macro_rules! days {
    ($($day:literal => $module:ident [$($part:literal => $func:ident),+]),+ $(,)?)
        => {
            $(mod $module;)+

            fn solve(day: &str, part: &str, input: &str) -> String {
                match (day, part) {
                    $($(($day, $part) => format!("{:?}", $module::$func(input)),)+)+
                        _ => panic!("No solution for day {day} part {part}"),
                }
            }
        };
}

days! {
    "1"  => day1  ["1" => parse_1, "2" => parse_2],
    "2"  => day2  ["1" => parse_1, "2" => parse_2],
    "3"  => day3  ["1" => parse_1, "2" => parse_2],
    "4"  => day4  ["1" => parse_1, "2" => parse_2],
    "5"  => day5  ["1" => parse_1, "2" => parse_2],
    "6"  => day6  ["1" => parse_1, "2" => parse_2],
    "7"  => day7  ["1" => parse_1, "2" => parse_2],
    "8"  => day8  ["1" => parse_1, "2" => parse_2],
    "9"  => day9  ["1" => parse_1, "2" => parse_2],
    "10" => day10 ["1" => parse_1, "2" => parse_2],
    "11" => day11 ["1" => parse_1, "2" => parse_2],
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        panic!("Usage: {} <day num> <part num> <input_file>", args[0]);
    }

    let (day, part, input_file_path) = (&args[1], &args[2], &args[3]);
    let content = fs::read_to_string(input_file_path).expect("Failed to read the file");

    println!("Parsed result: {}", solve(day, part, &content));
}
