use std::{
    cmp::min,
    io::{self, BufRead},
};

fn cell_to_tree(cell: u8) -> bool {
    match cell {
        b'.' => false,
        b'#' => true,
        _ => panic!(),
    }
}

fn main() {
    let stdin = io::stdin().lock();

    // [y][x]
    let map: Vec<Vec<_>> = stdin
        .lines()
        .map(|l| {
            l.unwrap()
                .into_bytes()
                .into_iter()
                .map(cell_to_tree)
                .collect()
        })
        .collect();

    let height = map.len();
    let width = map[0].len();
    for row in &map[1..] {
        assert_eq!(row.len(), width);
    }

    let mut squares: usize = 0;
    let mut rotated_squares: usize = 0;

    for x in 0..(width - 1) {
        for y in 0..(height - 1) {
            if !map[y][x] {
                continue;
            }

            for rotate in 0..min(x + 1, height - y - 1) {
                let xr = x - rotate;
                for offset in (rotate + 1)..(min(width - xr, height - y)) {
                    if map[y + offset - rotate][xr]
                        && map[y + rotate][xr + offset]
                        && map[y + offset][xr + offset - rotate]
                    {
                        if rotate == 0 {
                            squares += 1;
                        } else {
                            rotated_squares += 1;
                        }
                    }
                }
            }
        }
    }

    rotated_squares += squares;

    println!("{squares} {rotated_squares}")
}
