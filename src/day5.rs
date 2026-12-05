use std::collections::HashSet;
use regex::Regex;

enum Cmd {
    App(u64),
    Mul(u64),
    Div(u64),
    Sub(u64, u64),
    Oct,
    Bkp,
}

fn parse_cmd(s: &str) -> Cmd {
    match &s[0..1] {
        "b" => Cmd::Bkp,
        "o" => Cmd::Oct,
        "/" => Cmd::Div(s[1..].parse::<u64>().unwrap()),
        "*" => Cmd::Mul(s[1..].parse::<u64>().unwrap()),
        _ => {
            let v = s.split("->")
                .map(|x| x.parse::<u64>().unwrap())
                .collect::<Vec<_>>();
            if v.len() == 2 {
                Cmd::Sub(v[0], v[1])
            } else {
                Cmd::App(v[0])
            }
        },
    }
}

fn apply(cmd: &Cmd, value: u64) -> u64 {
    match cmd {
        Cmd::App(v) => {
            value * 10 + v
        },
        Cmd::Mul(v) => {
            value * v
        },
        Cmd::Div(v) => {
            value / v
        },
        Cmd::Sub(a, b) => {
            value.to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse().unwrap()
        },
        Cmd::Oct => {
            format!("{:o}", value).parse::<u64>().unwrap()
        },
        Cmd::Bkp => {
            value / 10
        }
    }
}

fn parse_text(text: &str) -> Vec<Cmd> {
    let sep = Regex::new(r"[\[ \]]+").unwrap();
    sep.split(text.trim())
        .filter(|s| !s.is_empty())
        .map(parse_cmd)
        .collect()
}

pub fn parse_1(text: &str) -> u64 {
    let cmds = parse_text(text);

    let mut values: HashSet<u64> = HashSet::new();
    values.insert(0);

    for _ in 0..3 {
        let old_values: Vec<_> =
            values.iter().cloned().collect();
        for v in old_values {
            for cmd in cmds.iter() {
                values.insert(apply(cmd, v));
            }
        }
    }

    values.into_iter().sum()
}

pub fn parse_2(text: &str) -> u64 {
    let cmds = parse_text(text);

    let mut values: HashSet<u64> = HashSet::new();
    values.insert(0);

    loop {
        let old_values: Vec<_> =
            values.iter().cloned().collect();
        let mut added = false;

        for v in old_values {
            for cmd in cmds.iter() {
                let x = apply(cmd, v);
                if x <= 9999 {
                    added |= values.insert(x);
                }
            }
        }

        if !added {
            break;
        }
    }

    values.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEXT_1: &str = "
[9] [*9] [/2] [1->9] [oct] [bksp]
";
    #[test]
    fn test_parse1() {
        assert_eq!(parse_1(&INPUT_TEXT_1), 4268);
    }
    #[test]
    fn test_parse2() {
        assert_eq!(parse_2(&INPUT_TEXT_1), 35332647);
    }
}
