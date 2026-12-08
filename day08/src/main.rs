fn compute_password(seed: &str, start: usize, len: usize) -> String {
    let mut prng = String::from(seed);
    for step in 0usize.. {
        if prng.chars().count() >= start + len + 1 {
            return prng[start - 1..start - 1 + len].to_string();
        }
        let s = &prng[step..step + step + 1]
            .chars()
            .rev()
            .collect::<String>();

        prng.push_str(&s);
    }
    panic!()
}

fn strpos_for_newpos(pos: usize) -> usize {
    // I found that:
    // In step N (0-indexed), we compute new chars (ie. new chars, excluding the seed size) with indices:
    // [ N(N-1)/2, N(N-1)/2 + N]

    // First we find in which step `pos` would be computed:
    let step = (0usize..)
        .find(|&n| pos >= (n * (n + 1)) / 2 && pos <= (n * (n + 1)) / 2 + n)
        .unwrap();

    // How many digits would we compute in step `step`?
    let step_size = step + 1;

    // How many digits were computed cumulatively until the previous step?
    let prev_size = (step * (step + 1)) / 2;

    // In this step, what's the position of `pos`?
    let pos_in_step = (pos - prev_size).rem_euclid(step_size);

    // In this step N, we refer to previous positions in the string: [N, 2* N], but reversed:
    // So we find 2*N - pos_in_step: this is the position in the string that `pos` copies from.
    let prev_pos = 2 * step - pos_in_step;

    prev_pos
}

fn find_original_char_for_pos(pos: usize, seed: &str) -> char {
    if pos < seed.len() {
        return seed.chars().nth(pos).unwrap();
    }
    let newpos = pos - seed.len();
    let pos = strpos_for_newpos(newpos);
    find_original_char_for_pos(pos, seed)
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    let mut values = contents.lines().map(|l| l.split(" ").last().unwrap());
    let mut nxt = || values.next().unwrap();
    let seed = nxt();
    let start: usize = nxt().parse().unwrap();
    let len: usize = nxt().parse().unwrap();

    println!("{}", compute_password(seed, start, len));

    let start = start + 100000000000000;

    let mut pass = String::new();
    for pos in start - 1..start - 1 + len {
        pass.push(find_original_char_for_pos(pos, seed));
    }
    println!("{pass}");
}
