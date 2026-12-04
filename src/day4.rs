fn pattern_length(line: &str) -> u64 {
    'outer: for length in 1..line.len() {
        let mut candidate = vec!['?'; length];
        for (i, c) in line.chars().enumerate() {
            let cpos = i % length;
            match candidate[cpos] {
                '?' => candidate[cpos] = c,
                _ => if c != '?' && c != candidate[cpos] {
                    continue 'outer;
                }
            }
        }
        return length as u64;
    }
    line.len() as u64
}

pub fn parse_1(text: &str) -> u64 {
    let lines: Vec<_> = text.trim().lines().collect();
    lines.iter().map(|line| pattern_length(line)).sum()
}

pub fn parse_2(text: &str) -> u64 {
    let barcode = text.trim().lines().collect::<Vec<_>>().join("");
    pattern_length(&barcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEXT_1: &str = "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
    const INPUT_TEXT_2: &str = "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn test_parse1() {
        assert_eq!(parse_1(&INPUT_TEXT_1), 16);
    }
    #[test]
    fn test_parse2() {
        assert_eq!(parse_2(&INPUT_TEXT_2), 16);
    }
}
