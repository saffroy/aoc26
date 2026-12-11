#[derive(Copy,Clone)]
enum Cond {
    Always,
    LT(i64),
    GT(i64),
}

enum Insn {
    Add(i64, Cond),
    Sub(i64, Cond),
}

fn parse_text(text: &str) -> Vec<Insn> {
    text.trim()
        .lines()
        .map(|line| {
            let v = line.split_whitespace().collect::<Vec<_>>();
            let cond = match v.len() {
                5 => Cond::Always,
                9 => match v[7] {
                    ">" => Cond::GT(v[8].parse().unwrap()),
                    "<" => Cond::LT(v[8].parse().unwrap()),
                    _ => panic!(),
                },
                _ => panic!(),
            };
            if v[2] == "acc" {
                Insn::Add(v[4].parse().unwrap(), cond)
            } else {
                Insn::Sub(v[2].parse().unwrap(), cond)
            }
        })
        .collect()
}

fn pred(cond: Cond, acc: i64) -> bool {
    match cond {
        Cond::Always => true,
        Cond::LT(op) => acc < op,
        Cond::GT(op) => acc > op,
    }
}

fn eval(prog: &[Insn], input: i64) -> i64 {
    let mut acc = input;
    for insn in prog {
        match insn {
            Insn::Add(op, cond) => if pred(*cond, acc) { acc += op },
            Insn::Sub(op, cond) => if pred(*cond, acc) { acc = op - acc },
        }
    }
    acc
}

pub fn parse_1(text: &str) -> i64 {
    let prog = parse_text(text);
    eval(&prog, 2026)
}

pub fn parse_2(_text: &str) -> u64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEXT_1: &str = "
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";
    #[test]
    fn test_parse1() {
        assert_eq!(parse_1(&INPUT_TEXT_1), 3545);
    }
    #[test]
    fn test_parse2() {
        assert_eq!(parse_2(&INPUT_TEXT_1), 6);
    }
}
