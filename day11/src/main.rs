fn n(v: &str) -> i64 {
    v.parse::<i64>().expect("Unable to parse")
}

fn eval_cond(cond: &[&str], acc: i64) -> bool {
    match cond {
        [] => true,
        ["if", "acc", "<", v] => acc < n(v),
        ["if", "acc", ">", v] => acc > n(v),
        _ => panic!("Unknown cond: {:?}", cond),
    }
}

// pt1.
fn eval(instrs: &str, acc0: i64) -> i64 {
    let mut acc = acc0;
    for i in instrs.lines() {
        match i.split(" ").skip(2).collect::<Vec<_>>().as_slice() {
            ["acc", "+", v, cond @ ..] => {
                if eval_cond(cond, acc) {
                    acc += n(v);
                }
            }
            [v, "-", "acc", cond @ ..] => {
                if eval_cond(cond, acc) {
                    acc = n(v) - acc;
                }
            }
            _ => panic!("Unknown instr: {:?}", i),
        }
    }
    acc
}

// Inclusive.
type Range = (i64, i64);

fn overlap(&(alo, ahi): &Range, &(blo, bhi): &Range) -> Range {
    (alo.max(blo), ahi.min(bhi))
}

fn maybe_merge(&(lo1, hi1): &Range, &(lo2, hi2): &Range) -> Option<Range> {
    if lo1 > hi1 || lo2 > hi2 {
        return None;
    }
    return if lo2 == hi1 + 1 {
        Some((lo1, hi2))
    } else if lo1 == hi2 + 1 {
        Some((lo2, hi1))
    } else {
        None
    };
}

fn all_values(r: &Range, instrs: &[&str], depth: usize) -> Vec<Range> {
    let (lo, hi) = *r;
    if hi < lo {
        return Vec::new();
    }
    if instrs.is_empty() {
        return vec![r.clone()];
    }

    let (head, tail) = instrs.split_first().unwrap();

    let recurse_on_merged_ranges = |r1: &Range, r2: &Range| -> Vec<Range> {
        let mut res = Vec::new();
        if let Some(rr) = maybe_merge(&r1, &r2) {
            res.extend(all_values(&rr, tail, depth));
        } else {
            res.extend(all_values(&r1, tail, depth));
            res.extend(all_values(&r2, tail, depth));
        }
        res
    };

    let res = match head.split(" ").skip(2).collect::<Vec<_>>().as_slice() {
        // acc_{n+1} = acc_n + x if acc_n > y
        // acc_{n+1} = acc_n if acc_n <= y
        // Inverts to:
        // acc_n = acc_{n+1} - x if acc_n > y
        // acc_n = acc_{n+1} if acc_n <= y
        ["acc", "+", x, cond @ ..] => {
            match cond {
                ["if", _, ">", y] => {
                    // Range for which accn > y
                    let accn = (lo - n(x), hi - n(x));
                    let rr1 = overlap(&accn, &(n(y) + 1, i64::MAX));
                    // Second split: range for which accn <= y
                    let rr2 = overlap(&r, &(i64::MIN, n(y)));
                    recurse_on_merged_ranges(&rr1, &rr2)
                }
                ["if", _, "<", y] => {
                    // Range for which acc < y
                    let accn = (lo - n(x), hi - n(x));
                    let rr1 = overlap(&accn, &(i64::MIN, n(y) - 1));
                    // Range for which accn >= y
                    let rr2 = overlap(&r, &(n(y), i64::MAX));
                    recurse_on_merged_ranges(&rr1, &rr2)
                }
                _ => all_values(&(lo - n(x), hi - n(x)), tail, depth + 1),
            }
        }
        [x, "-", "acc", cond @ ..] => {
            match cond {
                ["if", _, ">", y] => {
                    // Range for which acc > y
                    let accn = (n(x) - hi, n(x) - lo);
                    let rr1 = overlap(&accn, &(n(y) + 1, i64::MAX));
                    // Range for which accn <= y
                    let rr2 = overlap(&r, &(i64::MIN, n(y)));
                    recurse_on_merged_ranges(&rr1, &rr2)
                }
                ["if", _, "<", y] => {
                    // Range for which acc < y
                    let accn = (n(x) - hi, n(x) - lo);
                    let rr1 = overlap(&accn, &(i64::MIN, n(y) - 1));
                    // Second split: range for which accn >= y
                    let rr2 = overlap(&r, &(n(y), i64::MAX));
                    recurse_on_merged_ranges(&rr1, &rr2)
                }
                _ => all_values(&(n(x) - hi, n(x) - lo), tail, depth + 1),
            }
        }
        _ => panic!("Unknown instr: {:?}", head),
    };
    res
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    let pt1_acc = eval(&contents, 2026);
    println!("{pt1_acc}");

    let rev_instrs = contents.lines().rev().collect::<Vec<_>>();
    let ranges = all_values(&(2026, 2026), &rev_instrs, 0);

    let pt2: i64 = ranges.iter().map(|(lo, hi)| hi - lo + 1).sum::<i64>();
    println!("{pt2}");
}
