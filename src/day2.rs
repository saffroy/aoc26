use std::cmp::Reverse;

// work with integers => map "roygbv" to 0..5

const ROYGBV: &str = "roygbv";

fn parse_text(text: &str) -> Vec<usize> {
    text.chars()
        .map(|c| ROYGBV.find(c).unwrap())
        .collect()
}

fn total_distance(program: Vec<usize>) -> usize {
    let mut last_pos = 0;
    let mut distance = 0;
    for next_pos in program {
        distance +=
            if last_pos == next_pos { ROYGBV.len() }
        else if last_pos < next_pos { next_pos - last_pos }
        else { next_pos + ROYGBV.len() - last_pos };
        last_pos = next_pos;
    }
    distance
}

pub fn parse_1(text: &str) -> u64 {
    let program = parse_text(text);
    total_distance(program) as u64
}

pub fn parse_2(text: &str) -> u64 {
    let mut program = parse_text(text);
    // sort starting with all 'r', then 'v', 'b', 'g', 'y', 'o'
    program.sort_by_key(|&pos|
                        Reverse(if pos == 0 { ROYGBV.len() }
                                else { pos }));
    total_distance(program) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_parse1() {
        assert_eq!(parse_1("obbvb"), 16);
        assert_eq!(parse_1("roygbv"), 11);
        assert_eq!(parse_1("vbgyor"), 30);
        assert_eq!(parse_1("vvvvvv"), 35);
    }
    #[test]
    fn test1_parse2() {
        assert_eq!(parse_2("rybryb"), 32);
        assert_eq!(parse_2("vrvbvg"), 33);
        assert_eq!(parse_2("groovyyoyo"), 55);
        assert_eq!(parse_2("roygbvroygbvroygbv"), 103);
    }
}
