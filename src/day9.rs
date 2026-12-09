use std::collections::HashMap;

#[derive(PartialEq,Copy,Clone)]
enum Sym { Obs, Dam, I, H, F, Z, L, J }

#[derive(PartialEq,Eq,Copy,Clone,PartialOrd,Ord)]
enum Dir { N, S, E, W }

#[derive(PartialEq)]
enum Constraint { Free, Connect, Block }

use Sym::*;
use Dir::*;
use Constraint::*;

type Coords = (i64, i64);
type Grid = HashMap<Coords, Sym>;

fn parse_text(text: &str) -> Grid {
    let mut grid = HashMap::new();

    for (j, line) in text.trim().lines().enumerate() {
        for (i, c) in line.chars().enumerate() {
            let s = match c {
                '#' => Obs,
                '.' => Dam,
                '|' => I,
                '-' => H,
                'F' => F,
                '7' => Z,
                'L' => L,
                'J' => J,
                _ => panic!(),
            };
            grid.insert((i as i64, j as i64), s);
        }
    }
    grid
}

fn opposite(dir: Dir) -> Dir {
    match dir {
        N => S,
        S => N,
        E => W,
        W => E,
    }
}

fn constraint(from: Dir, to: Sym) -> Constraint {
    match to {
        Dam => Free,
        Obs => Block,
        I => match from { S | N => Connect, _ => Block },
        H => match from { E | W => Connect, _ => Block },
        F => match from { S | E => Connect, _ => Block },
        Z => match from { S | W => Connect, _ => Block },
        L => match from { N | E => Connect, _ => Block },
        J => match from { N | W => Connect, _ => Block },
    }
}

fn infer(grid: &Grid, coords: Coords) -> Option<Sym> {
    // examine constraints from adjacent tiles:
    // 2 obstacles => trace to other directions
    // - border and non-connecting traces are obstacles
    // 2 connecting traces => trace to those

    let (x, y) = coords;

    let mut obstacle = vec![];
    let mut connect = vec![];

    for dir in [N, S, E, W] {
        let offset = match dir {
            N => (0, -1),
            S => (0, 1),
            E => (1, 0),
            W => (-1, 0),
        };
        let to = *grid.get(&(x+offset.0, y+offset.1)).unwrap_or(&Obs);
        match constraint(opposite(dir), to) {
            Constraint::Free => { },
            Constraint::Connect => connect.push(dir),
            Constraint::Block => obstacle.push(dir),
        }
    }

    if connect.len() == 2 {
        connect.sort();
        match (connect[0], connect[1]) {
            (N, S) => Some(I),
            (N, E) => Some(L),
            (N, W) => Some(J),
            (S, E) => Some(F),
            (S, W) => Some(Z),
            (E, W) => Some(H),
            _ => panic!(),
        }
    } else if obstacle.len() == 2 {
        obstacle.sort();
        match (obstacle[0], obstacle[1]) {
            (N, S) => Some(H),
            (N, E) => Some(Z),
            (N, W) => Some(F),
            (S, E) => Some(J),
            (S, W) => Some(L),
            (E, W) => Some(I),
            _ => panic!(),
        }
    } else {
        None
    }
}

fn complete_grid(grid: &mut Grid) {
    loop {
        let mut added = vec![];

        for (&coords, &s) in grid.iter() {
            if s != Dam { continue; }
            if let Some(new) = infer(grid, coords) {
                added.push((coords, new));
            }
        }

        if added.is_empty() {
            return;
        }

        for (coords, s) in added {
            grid.insert(coords, s);
        }
    }
}

fn grid_cost(grid: &Grid) -> i64 {
    grid.iter()
        .map(|((x, y), s)| {
            let c = match s {
                Obs => 0,
                Dam => 0,
                I => 2,
                H => 3,
                F => 5,
                Z => 7,
                L => 11,
                J => 13,
            };
            c * (1 + y + x * 1000)
        })
        .sum::<i64>()
}

pub fn parse_1(text: &str) -> i64 {
    let mut grid = parse_text(text);
    complete_grid(&mut grid);
    grid_cost(&grid)
}

pub fn parse_2(_text: &str) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEXT_1: &str = "
F-7
|#|
L-J
";

    const INPUT_TEXT_2: &str = "
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";

    const INPUT_TEXT_3: &str = "
...#..
......
F...F.
L..7..
......
...#..
";

    #[test]
    fn test_parse1() {
        assert_eq!(parse_1(&INPUT_TEXT_1), 50104); // tiny, completed
        assert_eq!(parse_1(&INPUT_TEXT_2), 290521); // med, completed
        assert_eq!(parse_1(&INPUT_TEXT_3), 290521); // med, incomplete
    }
    #[test]
    fn test_parse2() {
        assert_eq!(parse_2(&INPUT_TEXT_3), 6);
    }
}
