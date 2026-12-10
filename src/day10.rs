use std::collections::{HashMap, HashSet};

type Coords = (i64, i64);
type Grid = HashMap<Coords, char>;

fn array_to_grid(array: &[Vec<char>]) -> Grid {
    let mut grid: Grid = HashMap::new();
    for (j, row) in array.iter().enumerate() {
        for (i, c) in row.iter().enumerate() {
            grid.insert((i as i64, j as i64), *c);
        }
    }
    grid
}

fn parse_text(text: &str) -> Vec<Grid> {
    text.trim()
        .split("\n\n")
        .map(|lines| {
            let array = lines.lines()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();
            array_to_grid(&array)
        })
        .collect()
}

fn min_steps(grid: &Grid, i: i64, j: i64) -> i64 {
    let mut visited: HashSet<Coords> = HashSet::new();
    let mut cur = vec![(i, j)];
    let mut step = 1;

    loop {
        let mut next = vec![];
        for (x, y) in cur.into_iter() {
            for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let pos = (x+dx, y+dy);
                match grid[&pos] {
                    'S' => return step,
                    '.' if !visited.contains(&pos) => {
                        next.push(pos);
                        visited.insert(pos);
                    },
                    _ => {},
                }
            }
        }
        cur = next;
        step += 1;
    }
}

fn solve(grid: &Grid) -> i64 {
    grid.iter()
        .filter(|&((_,_), c)| *c == '@')
        .map(|(&(i, j), _) | min_steps(grid, i, j))
        .sum()
}

pub fn parse_1(text: &str) -> i64 {
    parse_text(text).iter()
        .map(solve)
        .inspect(|x| println!("{x}"))
        .product()
}

pub fn parse_2(_text: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEXT_1: &str = "
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";
    #[test]
    fn test_parse1() {
        assert_eq!(parse_1(&INPUT_TEXT_1), 28 * 36 * 48);
    }
    #[test]
    fn test_parse2() {
        assert_eq!(parse_2(&INPUT_TEXT_1), 6);
    }
}
