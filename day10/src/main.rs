use std::collections::{HashMap, HashSet, VecDeque};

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

fn print_grid(g: &Grid) {
    let ymax = g.keys().map(|k| k.re).max().unwrap();
    let xmax = g.keys().map(|k| k.im).max().unwrap();
    for y in 0..=ymax {
        for x in 0..=xmax {
            print!("{}", g.get(&Pos::new(y, x)).unwrap());
        }
        println!();
    }
}

fn dst(a: &Pos, b: &Pos) -> usize {
    ((a.re - b.re).abs() + (a.im - b.im).abs()) as usize
}

// Ported shamelessly from https://en.wikipedia.org/wiki/A*_search_algorithm.
fn a_star(start: &Pos, goal: &Pos, grid: &Grid) -> usize {
    let mut open: HashSet<Pos> = HashSet::from([*start]);

    fn h(p: &Pos, goal: &Pos) -> usize {
        dst(p, goal)
    }

    let mut g_score = HashMap::from([(*start, 0usize)]);
    let mut f_score = HashMap::from([(*start, h(start, goal))]);

    let mut came_from = HashMap::new();

    fn count_steps(p: &Pos, start: &Pos, came_from: &HashMap<Pos, Pos>) -> usize {
        if p == start {
            0
        } else {
            1 + count_steps(came_from.get(p).unwrap(), start, came_from)
        }
    }

    while !open.is_empty() {
        let current = open
            .iter()
            .min_by_key(|p| f_score.get(&p).unwrap_or(&usize::MAX))
            .unwrap()
            .clone();

        if &current == goal {
            // println!("Found!");
            return count_steps(&current, start, &came_from);
        }

        open.remove(&current);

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
                // Count steps.
                came_from.insert(n, current);
                g_score.insert(n.clone(), tent_score);
                f_score.insert(n.clone(), tent_score + hn);
                open.insert(n);
            }
        }
    }
    0
}

fn multi_a_star(starts: &Vec<Pos>, goals: &Vec<Pos>, grid: &Grid) -> usize {
    // What's a good heuristic?
    fn h(ps: &Vec<Pos>, gs: &Vec<Pos>) -> usize {
        // ps.iter().zip(gs).map(|(p, g)| dst(p, g)).sum()
        ps.iter().zip(gs).map(|(p, g)| dst(p, g)).max().unwrap()
    }

    fn count_steps(
        ps: &Vec<Pos>,
        starts: &Vec<Pos>,
        came_from: &HashMap<Vec<Pos>, Vec<Pos>>,
    ) -> usize {
        if ps == starts {
            0
        } else {
            1 + count_steps(came_from.get(ps).unwrap(), starts, came_from)
        }
    }

    let mut open: HashSet<Vec<Pos>> = HashSet::from([starts.clone()]);

    let mut g_score = HashMap::from([(starts.clone(), 0usize)]);
    let mut f_score = HashMap::from([(starts.clone(), h(starts, goals))]);

    let mut came_from = HashMap::new();

    while !open.is_empty() {
        let current = open
            .iter()
            .min_by_key(|p| f_score.get(*p).unwrap_or(&usize::MAX))
            .unwrap()
            .clone();

        if &current == goals {
            // println!("Found!");
            return count_steps(&current, starts, &came_from);
        }

        open.remove(&current);

        // for n in neighbors(&current) {
        //     let nc = *grid.get(&n).unwrap_or(&'#');
        //     if nc == '#' {
        //         continue;
        //     }
        for delta in neighbor_deltas() {
            let mut ns = Vec::new();
            for r in current.iter() {
                match (r + delta, *grid.get(&(r + delta)).unwrap_or(&'#')) {
                    // Blocked, use last pos.
                    (_, '#') => ns.push(r.clone()),
                    (new_r, _) => ns.push(new_r),
                    _ => panic!(),
                }
            }

            let tent_score = g_score
                .get(&current)
                .unwrap_or(&usize::MAX)
                .saturating_add(1);

            let hn = h(&ns, &goals);
            if tent_score < *g_score.get(&ns).unwrap_or(&usize::MAX) {
                // Count steps.
                came_from.insert(ns.clone(), current.clone());
                g_score.insert(ns.clone(), tent_score);
                f_score.insert(ns.clone(), tent_score + hn);
                open.insert(ns);
            }
        }
    }
    0
}

fn search(start: &Pos, g: &Grid) -> i32 {
    // pos, seen, steps.
    let mut q = VecDeque::from([(start.clone(), HashSet::<Pos>::new(), 0)]);
    while !q.is_empty() {
        let (pos, mut seen, steps) = q.pop_front().unwrap();

        let c = *g.get(&pos).unwrap_or(&'#');

        if c == '#' || seen.contains(&pos) {
            continue;
        } else if c == 'S' {
            return steps;
        }
        seen.insert(pos);

        for n in neighbors(&pos) {
            q.push_back((n, seen.clone(), steps + 1));
        }
    }
    panic!("Not found!")
}

fn multisearch(starten: &Vec<Pos>, g: &Grid) -> usize {
    let mut q = VecDeque::from([(starten.clone(), HashSet::<Vec<Pos>>::new(), 0)]);
    while !q.is_empty() {
        let (pos, mut seen, steps) = q.pop_front().unwrap();
        // dbg!(&pos, seen.len());

        let cs: Vec<char> = pos.iter().map(|p| *g.get(p).unwrap_or(&'#')).collect();

        if seen.contains(&pos) {
            println!("Contains! {cs:?}");
            continue;
        } else if cs.iter().all(|c| *c == 'S') {
            return steps;
        }
        seen.insert(pos.clone());

        for delta in neighbor_deltas() {
            let mut new_robots = Vec::new();
            for r in pos.iter() {
                match (r + delta, *g.get(&(r + delta)).unwrap_or(&'#')) {
                    // Blocked, use last pos.
                    (_, '#') => new_robots.push(r.clone()),
                    (new_r, _) => new_robots.push(new_r),
                    _ => panic!(),
                }
            }
            q.push_back((new_robots, seen.clone(), steps + 1));
        }
    }
    panic!("Not found!")
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    // let mut prod: usize = 1;
    // for blk in contents.split("\n\n") {
    //     let (g, robots, goals) = parse_grid(blk);
    //     let sum = robots
    //         .iter()
    //         .zip(goals)
    //         .map(|(r, goal)| a_star(r, &goal, &g))
    //         .sum::<usize>();
    //     prod *= sum as usize;
    // }

    let mut prod: usize = 1;
    for blk in contents.split("\n\n").skip(0) {
        let (g, robots, goals) = parse_grid(blk);
        // let steps = multisearch(&robots, &g);
        let steps = multi_a_star(&robots, &goals, &g);
        println!("Steps: {steps}");
        // return;
        // let sum = robots.iter().map(|r| search(r, &g)).sum::<i32>();
        // prod *= sum as usize;
    }

    // println!("{}", prod);
}
