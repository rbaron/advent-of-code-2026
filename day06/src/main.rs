use std::collections::{HashMap, HashSet};

type G = HashMap<i32, HashSet<i32>>;
// (y, x).
type Pos = (i32, i32);

type Grid = HashMap<Pos, i32>;

fn parse(input: &str) -> Option<G> {
    let mut g = G::new();
    for l in input.lines() {
        let (from, tos) = l.split_once("-")?;
        let from_n = from.parse().ok()?;
        for to in tos.split(",") {
            let to_n = to.parse().ok()?;
            g.entry(from_n).or_default().insert(to_n);
            g.entry(to_n).or_default().insert(from_n);
        }
    }
    Some(g)
}

fn remove_border(g: &mut G) {
    let border: HashSet<i32> = g
        .iter()
        .filter_map(|(&k, v)| if v.len() == 4 { None } else { Some(k) })
        .collect();
    for b in &border {
        g.remove(&b);
    }
    for v in g.values_mut() {
        v.retain(|e| !border.contains(e));
    }
}

fn build_grid(g: &G) -> Option<HashMap<Pos, i32>> {
    let mut node_by_pos = HashMap::new();

    // Elect first corner to be (0, 0).
    let corner = g.iter().filter(|(_, v)| v.len() == 2).next()?.0;
    node_by_pos.insert((0, 0), *corner);

    let mut seen: HashSet<i32> = HashSet::new();
    seen.insert(*corner);

    fn populate_pos(
        pos: &Pos,
        seen: &mut HashSet<i32>,
        node_by_pos: &mut HashMap<(i32, i32), i32>,
        g: &G,
    ) -> Option<()> {
        let (y, x) = *pos;
        let top_neigh = g.get(node_by_pos.get(&(y - 1, x))?)?;
        let left_neigh = g.get(node_by_pos.get(&(y, x - 1))?)?;
        let common = top_neigh & left_neigh;
        let unseen = common.difference(&seen);
        let n = unseen.cloned().next()?;
        seen.insert(n);
        node_by_pos.insert((y, x), n);
        Some(())
    }

    for side_len in 1..(g.len().isqrt()) as i32 {
        // Topmost pos from currently growing column.
        let top = g
            .get(node_by_pos.get(&(0, side_len - 1))?)?
            .difference(&seen)
            .copied()
            .next()?;
        seen.insert(top);
        node_by_pos.insert((0, side_len), top);

        // Leftmost pos from currently growing row.
        let left = g
            .get(node_by_pos.get(&(side_len - 1, 0))?)?
            .difference(&seen)
            .copied()
            .next()?;
        seen.insert(left);
        node_by_pos.insert((side_len, 0), left);

        for i in 1..side_len {
            populate_pos(&(side_len, i), &mut seen, &mut node_by_pos, g);
            populate_pos(&(i, side_len), &mut seen, &mut node_by_pos, g);
        }
        // Add corner.
        populate_pos(&(side_len, side_len), &mut seen, &mut node_by_pos, g);
    }

    Some(node_by_pos)
}

fn add((y1, x1): &Pos, (y2, x2): &Pos) -> Pos {
    (y1 + y2, x1 + x2)
}

fn mul((y, x): &Pos, factor: i32) -> Pos {
    (factor * y, factor * x)
}

fn rot_90_cw((y, x): &Pos) -> Pos {
    (-1 * x, *y)
}

fn translate_grid(grid: &Grid, delta: &Pos) -> Grid {
    grid.iter().map(|(pos, v)| (add(pos, delta), *v)).collect()
}

// Rotates grid 90deg clockwise around (0, 0).
fn rotate_grid_90_cw(grid: &Grid) -> Grid {
    grid.iter().map(|(pos, v)| (rot_90_cw(pos), *v)).collect()
}

fn flip_horiz(grid: &Grid) -> Grid {
    let side = (grid.len().isqrt()) as i32;
    let minx = grid.keys().map(|k| k.1).min().unwrap();
    let miny = grid.keys().map(|k| k.0).min().unwrap();
    let mut g = Grid::new();
    for y in miny..miny + side {
        let mut xs = Vec::new();
        let mut vs = Vec::new();
        for x in minx..minx + side {
            xs.push(x);
            vs.push(grid.get(&(y, x)).unwrap());
        }
        for (x, v) in xs.iter().zip(vs.iter().rev()) {
            g.insert((y, *x), **v);
        }
    }
    g
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    let g = parse(&contents).unwrap();

    // Part 1. Remove borders until single element.
    {
        let mut g = g.clone();
        while g.len() != 1 {
            remove_border(&mut g);
        }
        println!("{}", g.keys().next().unwrap());
    }

    fn get_pos(grid: &Grid, id: i32) -> Pos {
        grid.iter().find(|&(_, i)| *i == id).unwrap().0.clone()
    }

    // Test case.
    // let p1 = (11, 20);
    // let p2 = (10, 22);
    // let p3 = (12, 20);
    // let target = 7;

    let p1 = (47, 30);
    let p2 = (29, 59);
    let p3 = (56, 35);
    let target = 2026;

    let p2 = add(&p2, &mul(&p1, -1));
    let p3 = add(&p3, &mul(&p1, -1));

    let grid = build_grid(&g).unwrap();
    for g in [&grid, &flip_horiz(&grid)] {
        let n1 = get_pos(&g, 1);
        let mut g = translate_grid(&g, &mul(&n1, -1));

        for _ in 0..4 {
            if get_pos(&g, 2) == p2 && get_pos(&g, 3) == p3 {
                let target_pos = add(&p1, &get_pos(&g, target));
                println!("{},{}", target_pos.0, target_pos.1);
                return;
            }
            g = rotate_grid_90_cw(&g);
        }
    }
}
