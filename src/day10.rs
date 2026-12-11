use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use std::cmp::Ordering;
use std::collections::BinaryHeap;

type Coords = (i16, i16);
type Grid = HashMap<Coords, char>;

fn array_to_grid(array: &[Vec<char>]) -> Grid {
    let mut grid: Grid = HashMap::new();
    for (j, row) in array.iter().enumerate() {
        for (i, c) in row.iter().enumerate() {
            grid.insert((i as i16, j as i16), *c);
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

fn min_steps(grid: &Grid, start: Coords) -> i64 {
    let mut visited: HashSet<Coords> = HashSet::new();
    let mut cur = vec![start];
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
        .map(|(&pos, _) | min_steps(grid, pos))
        .inspect(|x| println!("r {x}"))
        .sum()
}

pub fn parse_1(text: &str) -> i64 {
    parse_text(text).iter()
        .map(solve)
        .inspect(|x| println!("=> {x}"))
        .product()
}

fn _solve2(grid: &Grid) -> i64 {
    // BFS on vector of robot positions, like a model checker
    // slow (4 mins) and memory hungry (~9GB) on puzzle input,
    // with 16-bit coords, but works
    let init: Vec<Coords> = grid.iter()
        .filter(|&(_, c)| *c == '@')
        .map(|(&coord, _) | coord)
        .collect();
    let robot_count = init.len();

    // save memory by storing only hashes of visited states
    // probably 200M-400M states
    // risky, but it worked
    let mut visited: HashSet<u64> = HashSet::new();

    // reduce heap allocs by reusing buffers,
    // and storing slices of Coords instead of vecs
    let mut last: Vec<Coords> = init;
    let mut next: Vec<Coords> = Vec::new();
    let mut positions = vec![];
    let mut step = 1;

    loop {
        for robots in last.chunks_exact(robot_count) {
            for offset in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let mut safe_count = 0;
                positions.clear();

                for &last_pos in robots {
                    let try_pos = (last_pos.0 + offset.0,
                                   last_pos.1 + offset.1);
                    let next_pos = match grid[&try_pos] {
                        'S'|'.'|'@' => try_pos,
                        '#' => last_pos,
                        _ => panic!(),
                    };
                    positions.push(next_pos);
                    if grid[&next_pos] == 'S' {
                        safe_count += 1;
                    }
                }

                if safe_count == robot_count {
                    return step;
                }

                let hash = {
                    let mut hasher = DefaultHasher::new();
                    positions.hash(&mut hasher);
                    hasher.finish()
                };
                if visited.insert(hash) {
                    next.extend_from_slice(&positions);
                }
            }
        }

        assert!(!next.is_empty());

        std::mem::swap(&mut last, &mut next);  // reuse both buffers
        next.clear();

        step += 1;
        println!("step {step} cur {} vis {}",
                 last.len(), visited.len());
    }
}

fn grid_find_cells(grid: &Grid, key: char) -> Vec<Coords> {
    let mut cells: Vec<Coords> = grid.iter()
        .filter(|&(_, c)| *c == key)
        .map(|(&coord, _) | coord)
        .collect();
    cells.sort(); // left-to-right, matches robots with targets
    cells
}

#[derive(Clone, Copy)]
struct Cell {
    f: i32,
    g: i32,
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct HeapEntry {
    f: i32,
    pos: Vec<Coords>,
}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // swapped for min-heap
        other.f.cmp(&self.f)
            .then_with(|| self.pos.cmp(&other.pos))
    }
}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn manhattan_dist(a: &[Coords], b: &[Coords]) -> i32 {
    (0..a.len())
        .map(|i| ((a[i].0 - b[i].0).abs() + (a[i].1 - b[i].1).abs()) as i32)
        .max().unwrap()
}

fn solve2(grid: &Grid) -> i32 {
    // reddit suggests A*, and indeed it's much faster

    let init = grid_find_cells(grid, '@');
    let goal = grid_find_cells(grid, 'S');
    assert!(init.len() == goal.len());

    let mut visited: HashMap<Vec<Coords>, Cell> = HashMap::new();
    let mut heapq: BinaryHeap<HeapEntry> = BinaryHeap::new();

    visited.insert(init.clone(), Cell{f: 0, g: 0});
    heapq.push(HeapEntry{f: 0, pos: init});

    let default_cell = Cell{ f: i32::MAX, g: i32::MAX };
    let mut positions = vec![];

    loop {
        let e = heapq.pop().unwrap();
        let cell = visited[&e.pos];
        for offset in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            positions.clear();
            for &last_pos in e.pos.iter() {
                let try_pos = (last_pos.0 + offset.0,
                               last_pos.1 + offset.1);
                let next_pos = match grid[&try_pos] {
                    'S'|'.'|'@' => try_pos,
                    '#' => last_pos,
                    _ => panic!(),
                };
                positions.push(next_pos);
            }
            let g = cell.g + 1;
            if positions == goal {
                return g
            }
            let h = manhattan_dist(&positions, &goal);
            let f = g + h;
            let next = visited.entry(positions.clone()).or_insert(default_cell);
            if f < next.f {
                next.f = f;
                next.g = g;
                heapq.push(HeapEntry{f, pos: positions.clone()});
            }
        }
    }
}

pub fn parse_2(text: &str) -> i32 {
    parse_text(text).iter()
        .map(solve2)
        .inspect(|x| println!("=> {x}"))
        .product()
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
        assert_eq!(parse_2(&INPUT_TEXT_1), 21 * 16 * 34);
    }
}
