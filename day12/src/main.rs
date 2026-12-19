use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use num_complex::Complex;

type Pos = Complex<i64>;
type Grid = HashMap<Pos, char>;

fn parse_grid(s: &str) -> Grid {
    let mut g = Grid::new();
    for (y, line) in s.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            g.insert(Pos::new(y as i64, x as i64), c);
        }
    }
    g
}

fn neighbors(pos: &Pos) -> impl Iterator<Item = Pos> {
    [(1, 0), (0, 1), (-1, 0), (0, -1)]
        .into_iter()
        .map(move |(dy, dx)| pos + Pos::new(dy, dx))
}

#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
enum Dir {
    Top,
    Bottom,
    Left,
    Right,
}

fn dirs(side: usize) -> impl Iterator<Item = (Pos, Dir)> {
    let mid = (side as i64 - 1) / 2;
    let end = side as i64 - 1;
    [
        (end, mid, Dir::Bottom),
        (mid, end, Dir::Right),
        (0, mid, Dir::Top),
        (mid, 0, Dir::Left),
    ]
    .into_iter()
    .map(|(dy, dx, d)| (Pos::new(dy, dx), d))
}

fn matching_dir(dir: &Dir) -> Dir {
    match dir {
        Dir::Top => Dir::Bottom,
        Dir::Bottom => Dir::Top,
        Dir::Left => Dir::Right,
        Dir::Right => Dir::Left,
    }
}

fn dir_delta(dir: &Dir) -> Pos {
    match dir {
        Dir::Top => Pos::new(-1, 0),
        Dir::Bottom => Pos::new(1, 0),
        Dir::Left => Pos::new(0, -1),
        Dir::Right => Pos::new(0, 1),
    }
}

#[derive(Debug, Clone)]
struct Edge {
    delta: Pos,
    cost: usize,
}

fn find_shortest_paths_for_one_mun_tile(
    start: &Pos,
    side: usize,
    grid: &Grid,
) -> HashMap<Dir, Edge> {
    let mut res = HashMap::new();
    let mut seen = HashSet::new();
    // (pos, cost)
    let mut q = VecDeque::from([(*start, 0usize)]);
    while let Some((p, cost)) = q.pop_front() {
        if seen.contains(&p) {
            continue;
        }
        seen.insert(p.clone());

        let c = *grid.get(&p).unwrap_or(&'#');
        if c == '#' {
            continue;
        }

        let end = side as i64 - 1;
        if p != *start && (p.re == 0 || p.re == end || p.im == 0 || p.im == end) {
            let dir = match (p.re, p.im) {
                (0, _) => Dir::Top,
                (y, _) if y == end => Dir::Bottom,
                (_, 0) => Dir::Left,
                (_, x) if x == end => Dir::Right,
                _ => panic!(),
            };
            res.insert(
                dir,
                Edge {
                    delta: p - start,
                    cost,
                },
            );
            continue;
        }

        for n in neighbors(&p) {
            q.push_back((n, cost + 1));
        }
    }
    res
}

#[derive(Debug, Clone)]
struct Room {
    name: char,
    side: usize,
    rec: Grid,
    all_paths: HashMap<Dir, HashMap<Dir, Edge>>,
}

impl Room {
    fn parse(blk: &str) -> Self {
        match blk.split("\n\n").collect::<Vec<_>>().as_slice() {
            [name, rec, mun] => {
                let side = rec.lines().count();
                let mun = parse_grid(mun);
                let all_paths = Self::all_shortest_paths(&mun, side);
                Self {
                    name: name.chars().rev().nth(2).unwrap(),
                    side: rec.lines().count(),
                    rec: parse_grid(rec),
                    all_paths: all_paths,
                }
            }
            _ => panic!(),
        }
    }

    fn all_shortest_paths(mun: &Grid, side: usize) -> HashMap<Dir, HashMap<Dir, Edge>> {
        let mid = (side as i64 - 1) / 2;
        let mut exit_by_entry = HashMap::new();
        for (sy, sx, dir) in [
            (0, mid, Dir::Top),
            (mid, 0, Dir::Left),
            (side as i64 - 1, mid, Dir::Bottom),
            (mid, side as i64 - 1, Dir::Right),
        ] {
            exit_by_entry.insert(
                dir,
                find_shortest_paths_for_one_mun_tile(&Pos::new(sy, sx), side, mun),
            );
        }
        exit_by_entry
    }
}

fn parse_rooms(contents: &str) -> HashMap<char, Room> {
    contents
        .split("\n\n\n")
        .map(|b| Room::parse(b))
        .map(|r| (r.name, r))
        .collect()
}

type Delta = Pos;
type CostMap = HashMap<(char, Dir), HashMap<Dir, (Delta, usize)>>;
fn a_star_costmap(
    room: &Room,
    start: &Pos,
    start_dir: &Dir,
    goal: &Pos,
    goal_dir: &Dir,
    costmap: &CostMap,
) -> Option<usize> {
    fn h(p: &Pos, goal: &Pos) -> usize {
        ((p.im - goal.im).abs() + (p.re - goal.re).abs()) as usize
    }

    let mut open = BinaryHeap::new();
    let mut g_score = HashMap::new();

    g_score.insert(start.clone(), 0usize);
    open.push(Reverse((
        // f
        h(&start, &goal),
        // start.
        (start.re, start.im, start_dir.clone()),
        // Cost.
        0,
    )));

    while let Some(Reverse((_f, (y, x, dir), cost_till_here))) = open.pop() {
        let current = Pos::new(y, x);

        if current == *goal {
            // We are somewhere inside the last element.
            // We need to find the extra cost (dir -> right).
            let current_c = *room.rec.get(&current).unwrap();
            match costmap.get(&(current_c, dir)) {
                None => {
                    continue;
                }
                Some(s) => match s.get(goal_dir) {
                    Some((_, extra_cost)) => return Some(cost_till_here + extra_cost),
                    None => {
                        continue;
                    }
                },
            }
        }

        if y < 0 || y >= room.side as i64 || x < 0 || x >= room.side as i64 {
            continue;
        }

        let current_c = *room.rec.get(&current).unwrap();
        if !costmap.contains_key(&(current_c, dir.clone())) {
            continue;
        }

        for (next_d, (_del, cost)) in costmap.get(&(current_c, dir)).unwrap() {
            let ndir = matching_dir(next_d);
            let delta = dir_delta(next_d);
            let npos = current + delta;
            let tent_score = g_score
                .get(&current)
                .unwrap_or(&usize::MAX)
                .saturating_add(cost_till_here + cost + 1);
            let hn = h(&npos, goal);
            if tent_score < *g_score.get(&npos).unwrap_or(&usize::MAX) {
                g_score.insert(npos.clone(), tent_score);

                open.push(Reverse((
                    tent_score + hn,
                    (npos.re, npos.im, ndir.clone()),
                    cost_till_here + cost + 1,
                )));
            }
        }
    }
    None
}

fn build_costmaps(rooms: &HashMap<char, Room>) -> HashMap<i64, CostMap> {
    // Step -> CostMap.
    let mut costmaps: HashMap<i64, CostMap> = HashMap::new();

    let depth = 0;
    for (_, room) in rooms {
        for (_, dir_from) in dirs(room.side) {
            for (_, dir_to) in dirs(room.side) {
                if dir_from == dir_to {
                    continue;
                }

                match room.all_paths.get(&dir_from).unwrap().get(&dir_to) {
                    None => {}
                    Some(Edge { delta, cost }) => {
                        let e = costmaps
                            .entry(depth)
                            .or_default()
                            .entry((room.name, dir_from.clone()))
                            .or_default();
                        e.insert(dir_to, (*delta, *cost));
                    }
                }
            }
        }
    }

    for depth in 1..=9 {
        for (_, room) in rooms {
            for (start, dir_from) in dirs(room.side) {
                for (goal, dir_to) in dirs(room.side) {
                    if dir_from == dir_to {
                        continue;
                    }
                    if let Some(cost) = a_star_costmap(
                        room,
                        &start,
                        &dir_from,
                        &goal,
                        &dir_to,
                        costmaps.get(&(depth - 1)).unwrap(),
                    ) {
                        let e = costmaps
                            .entry(depth)
                            .or_default()
                            .entry((room.name, dir_from.clone()))
                            .or_default();
                        e.insert(dir_to, (Pos::new(0, 0), cost));
                    }
                }
            }
        }
    }

    return costmaps;
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();
    let rooms = parse_rooms(&contents);
    let costmaps = build_costmaps(&rooms);
    println!(
        "{}",
        &costmaps
            .get(&9)
            .unwrap()
            .get(&('T', Dir::Left))
            .unwrap()
            .get(&Dir::Right)
            .unwrap()
            .1
    );
}
