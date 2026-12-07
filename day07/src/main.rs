use num_complex::Complex;
use std::collections::HashMap;
use z3::Solver;
use z3::ast::Real;

type Pos = Complex<i32>;
type Dist = Complex<i32>;
type Label = String;

#[derive(Debug)]
enum Instr {
    At(Pos),
    From(Dist, Label),
    Between(Label, Label),
}

type Map = HashMap<Label, Instr>;

fn parse_instr(instr: &str) -> Option<(Label, Instr)> {
    fn parse_pos(p: &str) -> Option<Pos> {
        let (x, y) = p.split_once(",")?;
        Some(Pos::new(x.parse().ok()?, y.parse().ok()?))
    }
    Some(match instr.split(" ").collect::<Vec<&str>>().as_slice() {
        [label, "is", "at", p] => (label.to_string(), Instr::At(parse_pos(*p)?)),
        [label, "is", d, "from", from] => (
            label.to_string(),
            Instr::From(parse_pos(*d)?, from.to_string()),
        ),
        [label, "is", "between", a, "and", b] => (
            label.to_string(),
            Instr::Between(a.to_string(), b.to_string()),
        ),
        _ => panic!("{}", instr),
    })
}

fn find_loc(label: &Label, map: &Map) -> Pos {
    let instr = map.get(label).expect(&format!("Not found: {label}!"));
    match instr {
        Instr::At(pos) => *pos,
        Instr::From(dist, other) => dist + find_loc(other, map),
        Instr::Between(a, b) => (find_loc(a, map) + find_loc(b, map)) / 2,
    }
}

fn to_z3(instrs: &Vec<(Label, Instr)>) -> Solver {
    fn xy(label: &Label) -> (Real, Real) {
        (
            Real::new_const(format!("{label}_x")),
            Real::new_const(format!("{label}_y")),
        )
    }

    fn r(n: i32) -> Real {
        Real::from_rational(n as i64, 1)
    }

    let s = Solver::new();
    for (label, instr) in instrs {
        let (x, y) = xy(label);
        match instr {
            Instr::At(p) => {
                s.assert(x.eq(r(p.re)));
                s.assert(y.eq(r(p.im)));
            }
            Instr::From(dist, other) => {
                let (ox, oy) = xy(other);
                s.assert((x - ox).eq(r(dist.re)));
                s.assert((y - oy).eq(r(dist.im)));
            }
            Instr::Between(a, b) => {
                let (ax, ay) = xy(a);
                let (bx, by) = xy(b);
                s.assert((x * r(2)).eq(ax + bx));
                s.assert((y * r(2)).eq(ay + by));
            }
        }
    }
    s
}

fn fmt_int(r: &Real) -> i64 {
    match r.as_rational() {
        Some((v, 1)) => v,
        _ => panic!("{}", r),
    }
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    let map = contents
        .lines()
        .map(parse_instr)
        .into_iter()
        .collect::<Option<HashMap<Label, Instr>>>()
        .unwrap();

    let shovel_pos = find_loc(&String::from("SHOVEL"), &map);
    println!("{},{}", shovel_pos.re, shovel_pos.im);

    let instrs: Vec<(Label, Instr)> = contents
        .lines()
        .map(parse_instr)
        .into_iter()
        .collect::<Option<Vec<_>>>()
        .unwrap();

    let s = to_z3(&instrs);
    let target = "X";
    for [x, y] in s.solutions(
        [
            Real::new_const(format!("{target}_x")),
            Real::new_const(format!("{target}_y")),
        ],
        false,
    ) {
        println!("{},{}", fmt_int(&x), fmt_int(&y));
    }
}
