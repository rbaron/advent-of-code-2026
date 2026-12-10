use std::collections::{HashMap, HashSet, VecDeque};

use num_complex::Complex;

type Pos = Complex<i32>;
type Grid = HashMap<Pos, char>;

// -> (grid, robot_start_pos).
fn parse_grid(blk: &str) -> (Grid, Vec<Pos>) {
    let mut robots: Vec<Pos> = Vec::new();
    let mut g = Grid::new();
    for (y, l) in blk.lines().enumerate() {
        for (x, c) in l.char_indices() {
            let p = Pos::new(y as i32, x as i32);
            g.insert(p, c);
            if c == '@' {
                robots.push(p);
            }
        }
    }
    (g, robots)
}

fn neighbors(pos: &Pos) -> [Pos; 4] {
    [(-1, 0), (0, 1), (0, -1), (1, 0)].map(|(y, x)| pos + Pos::new(y, x))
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

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    let mut prod: usize = 1;
    for blk in contents.split("\n\n") {
        let (g, robots) = parse_grid(blk);
        let sum = robots.iter().map(|r| search(r, &g)).sum::<i32>();
        prod *= sum as usize;
    }

    println!("{}", prod);
}
