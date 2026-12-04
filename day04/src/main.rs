use std::collections::HashSet;

fn find_min_rep_prefix(s: &str) -> usize {
    for prefix_size in 1..s.len() {
        // Build possible values for each position.
        let mut heisen_chars: Vec<HashSet<char>> = Vec::new();
        for c in s[..prefix_size].chars() {
            if c == '?' {
                heisen_chars.push("roybvg".chars().collect());
            } else {
                heisen_chars.push(HashSet::from([c]));
            }
        }

        for (pos, c) in s[prefix_size..].char_indices() {
            let l = heisen_chars.len();
            let heisen_char = heisen_chars.get_mut(pos % l).unwrap();

            if c != '?' {
                if !heisen_char.contains(&c) {
                    break;
                }
                heisen_char.clear();
                heisen_char.insert(c);
            }

            if pos == s.len() - prefix_size - 1 {
                return prefix_size;
            }
        }
    }
    s.len()
}

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    // Pt1.
    let count: usize = contents.lines().map(find_min_rep_prefix).sum();
    println!("{count}");

    // Pt2.
    let long_code: String = contents.lines().collect();
    println!("{}", find_min_rep_prefix(&long_code));
}
