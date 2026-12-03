use std::collections::HashMap;

type Pos = (i32, i32);
type Grid = HashMap<Pos, char>;

fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&filename).unwrap();

    // (y, x) => '#'.
    let grid: Grid = contents
        .lines()
        .enumerate()
        .flat_map(|(y, row)| {
            row.char_indices()
                .map(move |(x, c)| ((y as i32, x as i32), c))
        })
        .collect::<Grid>();

    let h = grid.keys().map(|(y, _)| *y + 1).max().unwrap();
    let w = grid.keys().map(|(x, _)| *x + 1).max().unwrap();

    let mut count = 0;
    for y0 in 0..h - 1 {
        for x0 in 0..w - 1 {
            for d in 1..h - x0 {
                if [(y0, x0), (y0, x0 + d), (y0 + d, x0), (y0 + d, x0 + d)]
                    .iter()
                    .all(|pos| *grid.get(pos).unwrap_or(&'.') == '#')
                {
                    count += 1;
                }
            }
        }
    }
    println!("{count}");

    let mut count = 0;
    for y0 in 0..h - 1 {
        for x0 in 0..w - 1 {
            for dy in 0..h {
                for dx in 1..w {
                    if [
                        (y0, x0),
                        (y0 + dy, x0 + dx),
                        (y0 + dy + dx, x0 + dx - dy),
                        (y0 + dx, x0 - dy),
                    ]
                    .iter()
                    .all(|pos| *grid.get(pos).unwrap_or(&'.') == '#')
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    println!("{count}");
}
