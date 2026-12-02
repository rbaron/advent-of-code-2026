use std::collections::HashMap;

fn dist(from: char, to: char) -> i32 {
    fn dist_from_red(wp: char) -> i32 {
        match wp {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Unknown wp {wp}"),
        }
    }
    if from == to {
        return 6;
    }
    (dist_from_red(to) - dist_from_red(from)).rem_euclid(6)
}

fn run_prog(program: &Vec<char>) -> i32 {
    let mut total_dist = 0;
    let mut curr_wp = 'r';
    for next_wp in program {
        let new_dist = dist(curr_wp, *next_wp);
        total_dist += new_dist;
        curr_wp = *next_wp;
    }
    total_dist
}

fn build_rank_by_wp() -> HashMap<char, Vec<char>> {
    static WPS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut rank_by_wp = HashMap::new();

    // Rank for red.
    let mut wps: Vec<char> = "rvbgyo".chars().collect();
    for wp in WPS {
        rank_by_wp.insert(wp, wps.clone());
        wps.rotate_right(1);
    }
    rank_by_wp
}

fn rearrange_program(prog: &Vec<char>) -> i32 {
    let mut budget: HashMap<char, i32> = HashMap::new();
    for c in prog {
        *budget.entry(*c).or_default() += 1;
    }

    let rank_by_wp = build_rank_by_wp();

    let mut curr_wp = 'r';
    let mut total_dist = 0;

    for _ in 0..prog.len() {
        for nxt_wp in rank_by_wp.get(&curr_wp).unwrap() {
            let avail = budget.entry(*nxt_wp).or_default();
            if *avail > 0 {
                *avail -= 1;
                total_dist += dist(curr_wp, *nxt_wp);
                curr_wp = *nxt_wp;
                break;
            }
        }
    }
    total_dist
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let program = std::fs::read_to_string(&filename)
        .unwrap()
        .chars()
        .collect();

    println!("{}", run_prog(&program));
    println!("{}", rearrange_program(&program));
}
