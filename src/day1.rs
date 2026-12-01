use std::cmp::Reverse;
use std::collections::HashMap;

fn parse_text(text: &str) -> Vec<u64> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|s| s.parse::<u64>().unwrap())
        .collect()
}

fn count_items(items: &[u64]) -> Vec<(u64, u64)> {
    let mut count_map = HashMap::new();

    for &item in items {
        *count_map.entry(item).or_insert(0) += 1;
    }
    count_map.into_iter().collect()
}

pub fn parse_1(text: &str) -> u64 {
    let items = parse_text(text);
    let mut count_vec = count_items(&items);
    count_vec.sort_by_key(|&(_id, count)| Reverse(count));
    count_vec.into_iter()
        .take(3)
        .map(|(id, _count)| id)
        .product()
}

pub fn parse_2(text: &str) -> u64 {
    let items = parse_text(text);
    let mut count_vec = count_items(&items);
    count_vec.sort_by_key(|&(_id, count)| count);
    count_vec.into_iter()
        .take(3)
        .map(|(id, _count)| id)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEXT_1: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
    #[test]
    fn test1_parse1() {
        assert_eq!(parse_1(&INPUT_TEXT_1), 76*57*43);
    }
    #[test]
    fn test1_parse2() {
        assert_eq!(parse_2(&INPUT_TEXT_1), 45*78*55);
    }
}
