use std::collections::HashSet;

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
    max_pushes: Option<usize>,
    seen: &mut HashSet<(i32, usize)>,
) -> Vec<i32> {
    if let Some(0) = max_pushes {
        return vec![n];
    }
    let cache_key = (n, if let Some(p) = max_pushes { p } else { 0 });
    if seen.contains(&cache_key) {
        return vec![n];
    }
    seen.insert(cache_key);
    let mut v = Vec::new();
    for op in ops {
        for sub_n in all_numbers(apply(n, *op), ops, max_pushes.map(|n| n - 1), &mut *seen) {
            v.push(sub_n);
        }
    }
    v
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
