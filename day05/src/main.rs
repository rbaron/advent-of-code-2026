use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy)]
enum Op {
    Append(i32),
    Mul(i32),
    Div(i32),
    Rep(char, char),
    Oct,
    Bksp,
}

fn parse(op: &str) -> Option<Op> {
    if op.starts_with("*") {
        Some(Op::Mul(op[1..].parse::<i32>().ok()?))
    } else if op.starts_with("/") {
        Some(Op::Div(op[1..].parse::<i32>().ok()?))
    } else if op.contains("->") {
        let (from, to) = op.split_once("->")?;
        Some(Op::Rep(from.chars().next()?, to.chars().next()?))
    } else if op == "oct" {
        Some(Op::Oct)
    } else if op == "bksp" {
        Some(Op::Bksp)
    } else {
        Some(Op::Append(op.parse().ok()?))
    }
}

fn apply(n: i32, op: Op) -> i32 {
    let new_n = match op {
        Op::Append(v) => n * 10 + v,
        Op::Mul(v) => n * v,
        Op::Div(v) => n / v,
        Op::Rep(from, to) => format!("{n}")
            .replace(from, &to.to_string())
            .parse()
            .unwrap(),
        Op::Oct => format!("{n:o}").parse().unwrap(),
        Op::Bksp => n / 10,
    };
    // Part 2: skip op if it wouldn't fit the display.
    if new_n >= 10000 { n } else { new_n }
}

fn all_numbers(
    n: i32,
    ops: &Vec<Op>,
    max_steps: Option<usize>,
    seen: &mut HashSet<(i32, usize)>,
) -> HashSet<i32> {
    let mut seen: HashSet<i32> = HashSet::new();

    // n, steps.
    let mut q: VecDeque<(i32, usize)> = VecDeque::from([(n, 0)]);

    while !q.is_empty() {
        let (n, steps) = q.pop_front().unwrap();

        if max_steps == Some(steps - 1) {
            break;
        }

        if seen.contains(&n) {
            continue;
        }
        seen.insert(n);

        for op in ops {
            q.push_back((apply(n, *op), steps + 1));
        }
    }
    seen
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();
    let ops: Vec<Op> = contents
        .split(" ")
        .map(|d| parse(&d[1..d.len() - 1]).unwrap())
        .collect();

    let ns = all_numbers(0, &ops, Some(3), &mut HashSet::new());
    println!("{}", HashSet::<i32>::from_iter(ns).iter().sum::<i32>());

    let ns = all_numbers(0, &ops, None, &mut HashSet::new());
    println!("{}", HashSet::<i32>::from_iter(ns).iter().sum::<i32>());
}
