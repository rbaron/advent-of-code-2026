use std::collections::{HashMap, HashSet, VecDeque};

use num_complex::Complex;

type Pos = Complex<i32>;
type Grid = HashMap<Pos, char>;

fn is_determined(p: &Pos, g: &Grid) -> Option<char> {
    if *g.get(p).unwrap_or(&'#') != '.' {
        return None;
    }

    let getc = |np| g.get(&np).copied().unwrap_or('#');
    let [n, e, w, s] = [(-1, 0), (0, 1), (0, -1), (1, 0)].map(|(y, x)| getc(p + Pos::new(y, x)));

    let matches_2 = |up: &str, right: &str, left: &str, down: &str| -> Option<char> {
        match [
            up.contains(n),
            right.contains(e),
            left.contains(w),
            down.contains(s),
        ]
        .as_slice()
        {
            [true, true, false, false] => Some('L'),
            [false, true, true, false] => Some('-'),
            [false, false, true, true] => Some('7'),
            [true, false, true, false] => Some('J'),
            [true, false, false, true] => Some('|'),
            [false, true, false, true] => Some('F'),
            _ => None,
        }
    };

    matches_2("|7F", "-7J", "-LF", "|LJ").or(matches_2(".|7F", ".-7J", ".-LF", ".|LJ"))
}

fn populate(g: &Grid) -> Grid {
    let mut g = g.clone();
    let mut missing: HashSet<Pos> = g
        .iter()
        .filter_map(|(p, c)| if *c == '.' { Some(p.clone()) } else { None })
        .collect();
    loop {
        let mut populated = false;
        missing.retain(|p| match is_determined(p, &g) {
            Some(c) => {
                g.insert(*p, c);
                populated = true;
                false
            }
            None => true,
        });
        if !populated {
            return g;
        }
    }
}

fn char_print_time(p: &Pos, c: char) -> usize {
    (match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        '.' | '#' => 0,
        _ => panic!(),
    } as usize)
        * (1 + (p.re as usize + p.im as usize * 1000usize))
}

fn print_time(g: &Grid) -> usize {
    g.iter().map(|(p, c)| char_print_time(p, *c)).sum()
}

fn print_grid(g: &Grid) {
    let maxy = g.keys().map(|p| p.re).max().unwrap();
    let maxx = g.keys().map(|p| p.im).max().unwrap();

    for y in 0..maxy + 1 {
        for x in 0..maxx + 1 {
            print!("{}", g.get(&Pos::new(y, x)).unwrap())
        }
        println!();
    }
}

fn parse_grid(s: &str) -> Grid {
    Grid::from_iter(s.lines().enumerate().flat_map(|(y, l)| {
        l.chars()
            .enumerate()
            .map(move |(x, c)| (Pos::new(y as i32, x as i32), c))
    }))
}

#[derive(Debug, Clone)]
struct UnionFind {
    char_by_pos: HashMap<Pos, char>,
    idx_by_pos: HashMap<Pos, usize>,
    idx_by_idx: HashMap<usize, usize>,
    idx: usize,
    len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InsertResult {
    None,
    Failure,
    New(usize),
    Extend(usize),
    Join(usize, usize),
}

impl UnionFind {
    pub fn new() -> Self {
        Self {
            char_by_pos: HashMap::new(),
            idx_by_pos: HashMap::new(),
            idx_by_idx: HashMap::new(),
            idx: 0,
            len: 0,
        }
    }

    pub fn getc(&self, p: &Pos) -> char {
        *self.char_by_pos.get(p).unwrap_or(&'#')
    }

    pub fn find(&self, p: &Pos) -> Option<usize> {
        match self.idx_by_pos.get(p) {
            None => None,
            Some(&i) => {
                let mut i = i;
                while let Some(&new_i) = self.idx_by_idx.get(&i) {
                    i = new_i;
                }
                Some(i)
            }
        }
    }

    pub fn insert(&mut self, c: char, p: &Pos, check: bool) -> InsertResult {
        if c == '.' {
            self.char_by_pos.insert(p.clone(), c);
            return InsertResult::None;
        }

        if c == '#' {
            self.char_by_pos.insert(p.clone(), c);
            self.len += 1;
            return InsertResult::None;
        }

        if check {
            if *self.char_by_pos.get(p).unwrap_or(&'.') != '.' {
                return InsertResult::Failure;
            }

            if !self.verify_neighbors(c, p) {
                return InsertResult::Failure;
            }
        }

        let neighbors: [Pos; 2] = match c {
            '|' => [(-1, 0), (1, 0)],
            '-' => [(0, -1), (0, 1)],
            '7' => [(0, -1), (1, 0)],
            'F' => [(0, 1), (1, 0)],
            'L' => [(0, 1), (-1, 0)],
            'J' => [(0, -1), (-1, 0)],
            _ => panic!("Unexpected char: {c}"),
        }
        .map(|(dy, dx)| p + Pos::new(dy, dx));

        match neighbors.map(|n| self.find(&n)) {
            [None, None] => {
                self.len += 1;
                self.idx += 1;
                self.char_by_pos.insert(p.clone(), c);
                self.idx_by_pos.insert(p.clone(), self.idx);
                InsertResult::New(self.idx)
            }
            [Some(idx), None] | [None, Some(idx)] => {
                self.len += 1;
                self.char_by_pos.insert(p.clone(), c);
                self.idx_by_pos.insert(p.clone(), idx);
                InsertResult::Extend(self.idx)
            }
            [Some(idx_a), Some(idx_b)] => {
                self.len += 1;
                self.idx += 1;
                self.char_by_pos.insert(p.clone(), c);
                self.idx_by_pos.insert(p.clone(), self.idx);
                self.idx_by_idx.insert(idx_a, self.idx);
                self.idx_by_idx.insert(idx_b, self.idx);
                InsertResult::Join(idx_a, idx_b)
            }
        }
    }

    fn verify_neighbors(&self, c: char, pos: &Pos) -> bool {
        assert!(c != '.');
        let up = ("|7F", Pos::new(-1, 0));
        let down = ("|JL", Pos::new(1, 0));
        let left = ("-LF", Pos::new(0, -1));
        let right = ("-7J", Pos::new(0, 1));

        let any = |(chars, delta): &(&str, Pos), allow_dot: bool| {
            let npos = pos + delta;
            let c = self.getc(&npos);
            if allow_dot && c == '.' {
                return true;
            }
            chars.contains(c)
        };

        let has = |v| any(v, true);
        let nhas = |v| !any(v, false);

        match c {
            '|' => has(&up) && has(&down) && nhas(&left) && nhas(&right),
            'J' => has(&up) && nhas(&down) && has(&left) && nhas(&right),
            'L' => has(&up) && nhas(&down) && nhas(&left) && has(&right),
            '7' => nhas(&up) && has(&down) && has(&left) && nhas(&right),
            'F' => nhas(&up) && has(&down) && nhas(&left) && has(&right),
            '-' => nhas(&up) && nhas(&down) && has(&left) && has(&right),
            '#' => nhas(&up) && nhas(&down) && nhas(&left) && nhas(&right),
            _ => panic!("Unable to verify: {c}"),
        }
    }
}

fn build_base_uf(g: &Grid) -> UnionFind {
    let mut uf = UnionFind::new();
    for (p, c) in g {
        assert!(uf.insert(*c, p, false) != InsertResult::Failure, "{c}");
    }
    uf
}

fn max_loop(uf: &UnionFind) -> usize {
    let maxy = uf.char_by_pos.keys().map(|p| p.re).max().unwrap();
    let maxx = uf.char_by_pos.keys().map(|p| p.im).max().unwrap();
    let n = (maxy as usize + 1) * (maxx as usize + 1);
    let mut q = VecDeque::from([(uf.clone(), 0)]);
    for y in 0..=maxy {
        for x in 0..=maxx {
            let p = Pos::new(y, x);
            if uf.getc(&p) != '.' {
                continue;
            }
            let mut newq = VecDeque::new();
            while let Some((uf, steps)) = q.pop_front() {
                for c in "|-JF7L".chars() {
                    if !uf.verify_neighbors(c, &p) {
                        continue;
                    }

                    let mut new_uf = uf.clone();
                    match new_uf.insert(c, &p, true) {
                        InsertResult::New(_) | InsertResult::Extend(_) => {
                            newq.push_back((new_uf, steps + 1));
                        }
                        InsertResult::Join(a, b) => {
                            if a == b {
                                if new_uf.len == n {
                                    return print_time(&new_uf.char_by_pos);
                                }
                                continue;
                            }
                            newq.push_back((new_uf, steps + 1));
                        }
                        _ => {}
                    }
                }
            }
            q = newq;
        }
    }

    match q.pop_front() {
        Some((uf, _)) => {
            println!("Found uf: {uf:?}");
            print_time(&uf.char_by_pos)
        }
        _ => panic!("Nothing found"),
    }
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    let grid = parse_grid(&contents);
    let g = populate(&grid);
    println!("{}", print_time(&g));

    let uf = build_base_uf(&g);
    let cost = max_loop(&uf);
    println!("{}", cost);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid_e1() -> Grid {
        parse_grid(&"..\n..")
    }

    fn grid_p1() -> Grid {
        parse_grid(&"F.\n..")
    }

    fn grid_p2() -> Grid {
        parse_grid(&"F.\n.J")
    }

    fn grid_p3() -> Grid {
        parse_grid(&"F#\n.#")
    }

    #[test]
    fn empty_uf() {
        let uf = build_base_uf(&grid_e1());
        assert_eq!(uf.len, 0);
    }

    #[test]
    fn partial_uf_p1() {
        let mut uf = build_base_uf(&grid_p1());
        assert_eq!(uf.len, 1);

        print_grid(&uf.char_by_pos);
        dbg!(&uf.char_by_pos);
        assert!(!uf.verify_neighbors('|', &Pos::new(1, 0)));
        assert!(uf.verify_neighbors('L', &Pos::new(1, 0)));
        assert!(uf.verify_neighbors('#', &Pos::new(1, 1)));
        assert!(!uf.verify_neighbors('#', &Pos::new(1, 0)));

        let fidx = uf.find(&Pos::new(0, 0)).unwrap();

        assert_eq!(uf.insert('|', &Pos::new(1, 0), true), InsertResult::Failure);
        assert_eq!(
            uf.insert('L', &Pos::new(1, 0), true),
            InsertResult::Extend(fidx)
        );
    }

    #[test]
    fn partial_uf_p2() {
        let mut uf = build_base_uf(&grid_p2());
        assert_eq!(uf.len, 2);

        let fidx = uf.find(&Pos::new(0, 0)).unwrap();
        let jidx = uf.find(&Pos::new(1, 1)).unwrap();

        assert_eq!(uf.insert('|', &Pos::new(1, 0), true), InsertResult::Failure);
        assert!(match uf.insert('L', &Pos::new(1, 0), true) {
            InsertResult::Join(a, b) => (a == fidx && b == jidx) || (a == jidx && b == fidx),
            _ => false,
        });
        assert_eq!(uf.find(&Pos::new(1, 0)), Some(3));
    }

    #[test]
    fn partial_uf_p3() {
        let uf = build_base_uf(&grid_p3());
        assert_eq!(uf.len, 3);
    }
}
