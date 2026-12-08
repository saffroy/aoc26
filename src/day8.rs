fn parse_text(text: &str) -> (String, usize, usize) {
    let mut seed: String = Default::default();
    let mut start = 0;
    let mut length = 0;

    text.trim()
        .lines()
        .for_each(|line| {
            let v = line.split_whitespace().collect::<Vec<_>>();
            match v[0] {
                "Seed:" => { seed = v[1].to_string(); },
                "Password" => {
                    match v[1] {
                        "start:" => { start = v[2].parse().unwrap(); },
                        "length:" => { length = v[2].parse().unwrap(); },
                        _ => panic!()
                    }
                }
                _ => panic!()
            }
        });
    (seed, start, length)
}

pub fn parse_1(text: &str) -> String {
    let (seed, start, length) = parse_text(text);
    println!("input: seed {seed} start {start} length {length}");

    let mut buf = seed.as_bytes().to_vec();

    for step in 1.. {
        if buf.len() >= start+length {
            break;
        }

        let count = step;
        let a = step-1;
        let b = a+count-1;

        for i in (a..=b).rev() {
            buf.push(buf[i]);
        }
    }

    str::from_utf8(&buf[start-1..start-1+length]).unwrap().to_string()
}

fn len_at(seed_len: usize, k: usize) -> usize {
    seed_len + k*(k+1)/2
}

pub fn parse_2(text: &str) -> String {
    let (seed, start, length) = parse_text(text);
    let start = start + 100_000_000_000_000; // 10^14, ~ 2^47

    // compute offset position n to position in seed
    // NB: count positions from ONE for consistency

    // len at step k is seed_len + k*(k+1)/2
    // char n is produced by k such that len_at(k-1) < n <= len_at(k)
    // step k adds k chars from offset k, reversed
    // pos of n in added reversed string is pnr = n - len_at(k-1)
    // pos of n in unreversed string is pn = (k+1) - pnr
    // char n == char k + pn -1
    // iterate until we're back in seed

    let seed_len = seed.len();
    let seed_vec = seed.as_bytes().to_vec();
    let mut buf: Vec<u8> = vec![];

    for c in start..start+length {
        println!("pos {c}");
        let mut n = c;
        while n > seed_len {
            let mut k = (n-seed_len).isqrt();
            while len_at(seed_len, k) < n {
                k += 1;
            }
            let pnr = n - len_at(seed_len, k-1);
            let pn = k+1 - pnr;
            n = k + pn - 1;
            println!("n {n} k {k}");
        }
        buf.push(seed_vec[n-1]);
        println!("{:?}", str::from_utf8(&buf).unwrap());
    }
    
    str::from_utf8(&buf).unwrap().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEXT_1: &str = "
Seed: abcde
Password start: 60
Password length: 8
";
    #[test]
    fn test_parse1() {
        assert_eq!(parse_1(&INPUT_TEXT_1), "dceacbed");
    }
    #[test]
    fn test_parse2() {
        assert_eq!(parse_2(&INPUT_TEXT_1), "edebcaac");
    }
}
