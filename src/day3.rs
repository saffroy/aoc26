fn parse_text(text: &str) -> (Vec<Vec<bool>>, usize, usize) {
    let grid: Vec<Vec<bool>> =
        text.trim().lines()
        .map(|line| line.chars()
             .map(|c| c == '#')
             .collect())
        .collect();
    let (width, height) = (grid[0].len(), grid.len());
    (grid, width, height)
}

pub fn parse_1(text: &str) -> u64 {
    let (grid, width, height) = parse_text(text);
    let mut squares = 0;
    for y in 0..height-1 {
        for x in 0..width-1 {
            if grid[y][x] {
                for d in 1.. {
                    if x+d > width-1
                        || y+d > height-1 {
                            break;
                        }
                    if grid[y+d][x+d]
                        && grid[y][x+d]
                        && grid[y+d][x] {
                            squares += 1;
                        }
                }
            }
        }
    }
    squares
}

fn grid_get(grid: &Vec<Vec<bool>>, width: usize, height: usize,
            x: usize, y: usize) -> bool {
    if x > width-1 || y > height-1 {
        false
    } else {
        grid[y][x]
    }
}

pub fn parse_2(text: &str) -> u64 {
    let (grid, width, height) = parse_text(text);
    let mut squares = 0;
    for y in 0..height-1 {
        for x in 0..width-1 {
            if grid[y][x] {
                for dx in 1.. {
                    if x+dx > width-1 {
                        break;
                    }
                    for dy in 1.. {
                        if y+dy > height-1 {
                            break;
                        }
                        if grid_get(&grid, width, height,
                                    x+dx,
                                    y+dy)
                            && grid_get(&grid, width, height,
                                        x.overflowing_sub(dy).0,
                                        y+dx)
                            && grid_get(&grid, width, height,
                                        (x+dx).overflowing_sub(dy).0,
                                        y+dx+dy) {
                                squares += 1;
                            }
                    }
                }
            }
        }
    }
    squares + parse_1(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse1() {
        assert_eq!(parse_1(&"
#.###
.##.#
##.##
.#.#.
.##.#
"), 1);
        assert_eq!(parse_1(&"
#####
#####
#####
#####
#####
"), 30);
    }
    #[test]
    fn test_parse2() {
        assert_eq!(parse_2("
....#..
.......
#......
.......
......#
.......
..#....
"), 1);
        assert_eq!(parse_2("
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"), 6);
        assert_eq!(parse_2("
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"), 6);
    }
}
