use std::collections::{HashMap, HashSet};
use regex::Regex;

type Coords = (i64, i64);

#[derive(Debug)]
enum Insn {
    Loc(Coords),
    Offset(String, Coords),
    Between(String, String),
}

type Prog = HashMap<String, Insn>;

fn parse_text(text: &str) -> Vec<(String, Insn)> {
    let re_loc = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let re_off = Regex::new(r"(\w+) is ([+-])(\d+),([+-])(\d+) from (\w+)").unwrap();
    let re_bet = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();

    text.trim()
        .lines()
        .map(|line| {
            if let Some(caps) = re_loc.captures(line) {
                let label = caps[1].to_string();
                let coords = (
                    caps[2].parse::<i64>().unwrap(),
                    caps[3].parse::<i64>().unwrap(),
                );
                (label, Insn::Loc(coords))
            } else if let Some(caps) = re_off.captures(line) {
                let label = caps[1].to_string();
                let sign_x = if caps[2] == *"-" { -1 } else { 1 };
                let coord_x = caps[3].parse::<i64>().unwrap() * sign_x;
                let sign_y = if caps[4] == *"-" { -1 } else { 1 };
                let coord_y = caps[5].parse::<i64>().unwrap() * sign_y;
                let base = caps[6].to_string();
                (label, Insn::Offset(base, (coord_x, coord_y)))
            } else if let Some(caps) = re_bet.captures(line) {
                let label = caps[1].to_string();
                let a = caps[2].to_string();
                let b = caps[3].to_string();
                (label, Insn::Between(a, b))
            } else {
                panic!("no match for line '{line}");
            }
        })
        .collect()
}

fn eval(prog: &Prog, label: &str) -> Coords {
    match &prog[label] {
        Insn::Loc(coords) => *coords,
        Insn::Offset(base, offset) => {
            let cb = eval(prog, base);
            (cb.0 + offset.0, cb.1 + offset.1)
        },
        Insn::Between(a, b) => {
            let ca = eval(prog, a);
            let cb = eval(prog, b);
            (
                (ca.0 + cb.0)/2,
                (ca.1 + cb.1)/2,
            )
        }
    }
}

pub fn parse_1(text: &str) -> Coords {
    let prog = parse_text(text).into_iter().collect::<Prog>();
    eval(&prog, "SHOVEL")
}

fn gen_values(rules: &[(String, Insn)]) -> HashMap<String, Coords> {
    let mut values: HashMap<String, Coords> = HashMap::new();
    let mut active_rules: HashSet<usize> = (0..rules.len()).collect();

    loop {
        let mut retired = vec![];
        for &r in &active_rules {
            let (label, insn) = &rules[r];
            match insn {
                Insn::Loc(coord) => {
                    values.insert(label.to_string(), *coord);
                    retired.push(r);
                },
                Insn::Offset(base, coord) => {
                    if let Some(base_value) = values.get(base) {
                        let label_value = (
                            base_value.0 + coord.0,
                            base_value.1 + coord.1,
                        );
                        values.insert(label.to_string(), label_value);
                        retired.push(r);
                    } else if let Some(label_value) = values.get(label) {
                        let base_value = (
                            label_value.0 - coord.0,
                            label_value.1 - coord.1,
                        );
                        values.insert(base.to_string(), base_value);
                        retired.push(r);
                    }
                },
                Insn::Between(a, b) => {
                    let xl = values.get(label);
                    let xa = values.get(a);
                    let xb = values.get(b);

                    if let Some(vl) = xl {
                        if let Some(va) = xa {
                            let vb = (
                                vl.0 + (va.0 - vl.0),
                                vl.1 + (va.1 - vl.1),
                            );
                            values.insert(b.to_string(), vb);
                            retired.push(r);
                        } else if let Some(vb) = xb {
                            let va = (
                                vl.0 + (vb.0 - vl.0),
                                vl.1 + (vb.1 - vl.1),
                            );
                            values.insert(a.to_string(), va);
                            retired.push(r);                            
                        }
                    } else { // no value for label
                        if let Some(va) = xa 
                            && let Some(vb) = xb {
                                let vl = (
                                    (va.0 + vb.0)/2,
                                    (va.1 + vb.1)/2,
                                );
                                values.insert(label.to_string(), vl);
                                retired.push(r);
                            }
                    }
                },
            }
        }
        if retired.is_empty() {
            break;
        }

        for r in retired {
            active_rules.remove(&r);
        }
    }

    values
}

pub fn parse_2(text: &str) -> Coords {
    let rules = parse_text(text);
    let values = gen_values(&rules);

    let mut label_to_rules: HashMap<String, HashSet<usize>> = HashMap::new();
    let mut rule_to_labels: Vec<Vec<&String>> = vec![];

    for (i, (label, insn)) in rules.iter().enumerate() {
        let mut labels = vec![label];
        match insn {
            Insn::Loc(_) => {},
            Insn::Between(a, b) => { labels.push(a); labels.push(b); },
            Insn::Offset(base, _) => { labels.push(base); },
        }
        for l in &labels {
            label_to_rules.entry(l.to_string()).or_default().insert(i);
        }
        rule_to_labels.push(labels);
    }

    let mut to_visit: HashSet<String> = HashSet::new();
    let mut visited: HashSet<String> = HashSet::new();
    let mut prefix = "".to_string();

    to_visit.insert("X".to_string());
    while !to_visit.is_empty() {
        let mut next = HashSet::new();

        for label in &to_visit {
            visited.insert(label.to_string());

            if values.contains_key(label) {
                println!("{prefix} {label} value");
                continue;
            }

            if let Some(rs) = label_to_rules.get(label) {
                for &r in rs {
                    println!("{prefix} {label} {:?}", rules[r]);
                    for &l in &rule_to_labels[r] {
                        if !visited.contains(l) {
                            next.insert(l.to_string());
                        }
                    }
                }
            }
        }

        to_visit = next;
        prefix += " ";
    }

    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEXT_1: &str = "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
    #[test]
    fn test_parse1() {
        assert_eq!(parse_1(&INPUT_TEXT_1), (10185,13797));
    }
    #[test]
    fn test_parse2() {
        assert_eq!(parse_2(&INPUT_TEXT_1), (0,0));
    }
}
