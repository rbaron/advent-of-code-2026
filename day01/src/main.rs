use std::collections::HashMap;

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    let numbers = contents.lines().map(|l| l.parse::<i32>().unwrap());

    let mut counter: HashMap<i32, i32> = HashMap::new();
    for n in numbers {
        *counter.entry(n).or_default() += 1;
    }

    let mut pairs: Vec<(i32, i32)> = counter.into_iter().collect();
    pairs.sort_by_key(|(_, v)| -v);

    let pt1 = pairs[..3].iter().map(|(k, _)| *k).reduce(|acc, e| acc * e);
    println!("{}", pt1.unwrap());

    let pt2 = pairs[pairs.len() - 3..]
        .iter()
        .map(|(k, _)| *k)
        .reduce(|acc, e| acc * e);
    println!("{}", pt2.unwrap());
}
