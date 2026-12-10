use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use num_complex::Complex;

type Pos = Complex<i32>;
type Grid = HashMap<Pos, char>;

// -> (grid, robot_start_pos, goals).
fn parse_grid(blk: &str) -> (Grid, Vec<Pos>, Vec<Pos>) {
    let mut robots: Vec<Pos> = Vec::new();
    let mut goals: Vec<Pos> = Vec::new();
    let mut g = Grid::new();
    for (y, l) in blk.lines().enumerate() {
        for (x, c) in l.char_indices() {
            let p = Pos::new(y as i32, x as i32);
            g.insert(p, c);
            if c == '@' {
                robots.push(p);
            } else if c == 'S' {
                goals.push(p);
            }
        }
    }
    (g, robots, goals)
}

fn neighbor_deltas() -> [Pos; 4] {
    [(-1, 0), (0, 1), (0, -1), (1, 0)].map(|(y, x)| Pos::new(y, x))
}

fn neighbors(pos: &Pos) -> [Pos; 4] {
    neighbor_deltas().map(|d| pos + d)
}

fn dst(a: &Pos, b: &Pos) -> usize {
    ((a.re - b.re).abs() + (a.im - b.im).abs()) as usize
}

// Ported shamelessly from https://en.wikipedia.org/wiki/A*_search_algorithm.
fn a_star(start: &Pos, goal: &Pos, grid: &Grid) -> usize {
    // let mut open: HashSet<Pos> = HashSet::from([*start]);
    fn h(p: &Pos, goal: &Pos) -> usize {
        dst(p, goal)
    }

    let mut g_score = HashMap::from([(*start, 0usize)]);

    let mut open = BinaryHeap::from([Reverse((
        // f
        h(start, goal),
        // (y, x)
        (start.re, start.im),
    ))]);

    while let Some(Reverse((_f, (y, x)))) = open.pop() {
        let current = Pos::new(y, x);

        if &current == goal {
            return *g_score.get(goal).unwrap();
        }

        for n in neighbors(&current) {
            let nc = *grid.get(&n).unwrap_or(&'#');
            if nc == '#' {
                continue;
            }

            let tent_score = g_score
                .get(&current)
                .unwrap_or(&usize::MAX)
                .saturating_add(1);

            let hn = h(&n, goal);
            if tent_score < *g_score.get(&n).unwrap_or(&usize::MAX) {
                g_score.insert(n.clone(), tent_score);
                open.push(Reverse((
                    // f
                    tent_score + hn,
                    // (y, x)
                    (n.re, n.im),
                )))
            }
        }
    }
    0
}

fn multi_a_star(starts: &Vec<Pos>, goals: &Vec<Pos>, grid: &Grid) -> usize {
    let mut cache = HashMap::new();
    // What's a good heuristic? Excellent question...
    fn h(
        ps: &Vec<Pos>,
        gs: &Vec<Pos>,
        grid: &Grid,
        cache: &mut HashMap<(Pos, Pos), usize>,
    ) -> usize {
        // My first naive attempt: this returns incorrect and random results.
        // ps.iter().zip(gs).map(|(p, g)| dst(p, g)).sum()

        // This is the "Dijkstra fallback". Never finishes.
        // 1

        // max() seem to return the correct results for input-test.txt, but it never
        // finishes for the real inputs.
        // ps.iter().zip(gs).map(|(p, g)| dst(p, g)).max().unwrap()

        // Nuclear option is to run a_star on each robot position and take that max.
        // This yields the correct results, but at what cost.
        ps.iter()
            .zip(gs)
            .map(|(p, g)| {
                let key = (p.clone(), g.clone());
                if !cache.contains_key(&key) {
                    cache.insert(key.clone(), a_star(p, g, grid));
                }
                *cache.get(&key).unwrap()
            })
            .max()
            .unwrap()
    }

    let mut open = BinaryHeap::from([Reverse((
        // f.
        h(starts, goals, grid, &mut cache),
        // (y, x).
        starts
            .iter()
            .map(|p| (p.re, p.im))
            .collect::<Vec<(i32, i32)>>(),
    ))]);

    let mut g_score = HashMap::from([(starts.clone(), 0usize)]);

    while let Some(Reverse((_f, current))) = open.pop() {
        let current: Vec<Pos> = current.into_iter().map(|(y, x)| Pos::new(y, x)).collect();
        if &current == goals {
            return *g_score.get(goals).unwrap();
        }

        for delta in neighbor_deltas() {
            let mut ns = Vec::new();
            for r in current.iter() {
                match (r + delta, *grid.get(&(r + delta)).unwrap_or(&'#')) {
                    // Blocked, use last pos.
                    (_, '#') => ns.push(r.clone()),
                    (new_r, _) => ns.push(new_r),
                }
            }

            let tent_score = g_score
                .get(&current)
                .unwrap_or(&usize::MAX)
                .saturating_add(1);

            let hn = h(&ns, &goals, grid, &mut cache);
            if tent_score < *g_score.get(&ns).unwrap_or(&usize::MAX) {
                g_score.insert(ns.clone(), tent_score);
                open.push(Reverse((
                    // f.
                    tent_score + hn,
                    ns.iter().map(|p| (p.re, p.im)).collect::<Vec<(i32, i32)>>(),
                )));
            }
        }
    }
    0
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    let mut prod_pt1: usize = 1;
    let mut prod_pt2: usize = 1;
    for blk in contents.split("\n\n").skip(0) {
        let (g, robots, goals) = parse_grid(blk);
        let steps_pt1 = robots
            .iter()
            .zip(&goals)
            .map(|(r, goal)| a_star(r, &goal, &g))
            .sum::<usize>();
        let steps_pt2 = multi_a_star(&robots, &goals, &g);
        prod_pt1 *= steps_pt1;
        prod_pt2 *= steps_pt2;
    }

    println!("{}", prod_pt1);
    println!("{}", prod_pt2);
}
