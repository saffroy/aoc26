use std::collections::{HashMap, HashSet};

type Edges = Vec<(u64, Vec<u64>)>;
type Neighbours = HashMap<u64, HashSet<u64>>;

fn parse_text(text: &str) -> Edges {
    text.trim()
        .lines()
        .map(|line| {
            let v = line.split("-").collect::<Vec<_>>();
            let head = v[0].parse::<u64>().unwrap();
            let adj = v[1].split(",")
                .map(|s| s.parse::<u64>().unwrap())
                .collect::<Vec<_>>();
            (head, adj)
        })
        .collect()
}

fn edges_to_neighbours(edges: Edges) -> Neighbours {
    let mut neighbours: Neighbours = HashMap::new();
    for (head, adj) in &edges {
        for &n in adj {
            neighbours.entry(n).or_default().insert(*head);
        }
        neighbours.entry(*head).or_default().extend(adj);
    }
    neighbours
}

fn corner_ids(neighbours: &Neighbours) -> HashSet<u64> {
    let corners = neighbours.iter()
        .filter(|(_, adj)| adj.len() == 2)
        .map(|(n, _)| *n)
        .collect::<HashSet<u64>>();
    assert!(corners.len() == 4);
    corners
}

fn diag_opposing_corner(neighbours: &Neighbours,
                        corners: &HashSet<u64>,
                        start_corner: u64)
                        -> HashSet<u64> {
    let mut diag: HashSet<u64> = HashSet::new();
    let mut visited: HashSet<u64> = HashSet::new();

    diag.insert(start_corner);

    loop {
        visited.extend(&diag);
        let mut next_diag = HashSet::new();
        let mut corner_found = false;

        for v in &diag {
            for n in neighbours.get(v).unwrap() {
                if !visited.contains(n) {
                    next_diag.insert(*n);
                    corner_found |= corners.contains(n);
                }
            }
        }

        diag = next_diag;

        if corner_found {
            return diag;
        }
    }
}

pub fn parse_1(text: &str) -> u64 {
    // parse edges
    // build map of vertex to set of neighbour vertices
    // create set of visited vertices
    // start from one corner (2 neighbours)
    // build diagonal = set of unvisited neighbours
    // keep going until diag has two corners
    // save that diagonal
    // repeat above with one of these corners
    // intersection of two diags is center
    let edges = parse_text(text);
    let neighbours = edges_to_neighbours(edges);
    println!("vertices: {}", neighbours.len());

    let corners = corner_ids(&neighbours);

    let first_corner = *corners.iter().next().unwrap();
    let first_diag = diag_opposing_corner(&neighbours, &corners, first_corner);
    let second_corner = *first_diag.iter()
        .find(|&n| corners.contains(n))
        .unwrap();

    let second_diag = diag_opposing_corner(&neighbours, &corners, second_corner);
    let inter = first_diag.intersection(&second_diag).collect::<HashSet<_>>();
    assert!(inter.len() == 1);

    **inter.iter().next().unwrap()
}

struct Grid {
    grid: HashMap<(i64, i64), u64>,
    grid_coords: HashMap<u64, (i64, i64)>,
}

impl Grid {
    fn new() -> Grid {
        Grid {
            grid: HashMap::new(),
            grid_coords: HashMap::new(),
        }
    }
    fn assign(&mut self, n: u64, coords: (i64, i64)) {
        self.grid_coords.insert(n, coords);
        self.grid.insert(coords, n);
    }
}

fn make_grid(neighbours: &Neighbours) -> Grid {
    // build grid:
    // - place one corner
    // - place one of its neighbours (arbitrary)
    // - place remaining of top row: they have fewer than 3 neighbours
    // - iterate over rows: place nodes below a neighbour above
    let square_side = neighbours.len().isqrt() as i64;
    let corners = corner_ids(neighbours);
    let first_corner = *corners.iter().next().unwrap();

    let mut grid = Grid::new();

    // row 0
    grid.assign(first_corner, (0, 0));

    let first_corner_neigh = *neighbours[&first_corner].iter().next().unwrap();
    grid.assign(first_corner_neigh, (0, 1));

    let mut last = first_corner_neigh;
    for j in 2..square_side {
        let next = *neighbours[&last].iter()
            .find(|n| {
                !grid.grid_coords.contains_key(*n)
                    && neighbours[n].len() <= 3
            })
            .unwrap();
        grid.assign(next, (0, j));
        last = next;
    }

    // rows >= 1
    for i in 1..square_side {
        for j in 0..square_side {
            let above = grid.grid[&(i-1, j)];
            let n = *neighbours[&above].iter()
                .find(|v| !grid.grid_coords.contains_key(*v))
                .unwrap();
            grid.assign(n, (i, j));
        }
    }

    grid
}

fn vdiff(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    (b.0 - a.0, b.1 - a.1)
}

fn solve_2(text: &str, base_coords: Vec<(i64, i64)>, q: u64)
           -> (i64, i64) {
    let edges = parse_text(text);
    let neighbours = edges_to_neighbours(edges);

    let square_side = neighbours.len().isqrt();
    assert!(square_side * square_side == neighbours.len());
    println!("vertices: {} side: {}", neighbours.len(), square_side);

    let grid = make_grid(&neighbours);

    // map grid coords:
    // assume p1, p2, p3 not aligned
    // consider vectors va = p1->p2 and vb = p1->p3
    // express pq in base(p1, va, vb) in grid coords
    // i.e. find a, b such that:
    //   pq - p1 = vq = a*va + b*vb
    // then move to space coords

    let (n1, n2, n3) = (1, 2, 3);
    let p1 = grid.grid_coords[&n1];
    let p2 = grid.grid_coords[&n2];
    let p3 = grid.grid_coords[&n3];
    let pq = grid.grid_coords[&q];

    println!("{p1:?} {p2:?} {p3:?} -- {pq:?}");

    let (orig, pa, pb) = (p1, p2, p3);
    let va = vdiff(pa, orig);
    let vb = vdiff(pb, orig);
    let vq = vdiff(pq, orig);

    println!("0: {:?}", [va.0, vb.0, vq.0]);
    println!("1: {:?}", [va.1, vb.1, vq.1]);

    // use Cramer's rule
    // OMG this is far, had to search for it
    let det = va.0 * vb.1 - va.1 * vb.0;
    let numa = vq.0 * vb.1 - vb.0 * vq.1;
    let numb = va.0 * vq.1 - vq.0 * va.1;
    println!("det: {:?}", [numa, numb, det]);
    // a = numa/det, b = numb/det
    // det isn't a divisor for numa and numb,
    // so defer division until the very end

    let c1 = base_coords[(n1-1) as usize];
    let c2 = base_coords[(n2-1) as usize];
    let c3 = base_coords[(n3-1) as usize];

    // pq = p1 + a*va + b*vb = c1 + a*(c2-c1) + b*(c3-c1)
    (
        c1.0 + ((c2.0-c1.0)*numa + (c3.0-c1.0)*numb)/det,
        c1.1 + ((c2.1-c1.1)*numa + (c3.1-c1.1)*numb)/det,
    )
}

pub fn parse_2(text: &str) -> u64 {
    let (x, y) = solve_2(text,
                         [(47, 30), (29, 59), (56, 35)].to_vec(),
                         2026);
    println!("coords: {x},{y}");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEXT_1: &str = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
    #[test]
    fn test_parse1() {
        assert_eq!(parse_1(&INPUT_TEXT_1), 6);
    }
    #[test]
    fn test_parse2() {
        assert_eq!(solve_2(&INPUT_TEXT_1,
                           [(11, 20), (10, 22), (12, 20)].to_vec(),
                           7), (12, 22));
    }
}
