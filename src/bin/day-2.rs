use std::{
    cmp,
    io::{self, Read},
};

fn color_rank(color: u8) -> i8 {
    match color {
        b'r' => 6,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!(),
    }
}

fn main() {
    let mut stdin = io::stdin().lock();
    let mut instrs = Vec::new();
    stdin.read_to_end(&mut instrs).unwrap();
    let mut instrs: Vec<i8> = instrs
        .into_iter()
        .filter(|c| !c.is_ascii_whitespace())
        .map(color_rank)
        .collect();

    let mut dist: usize = 0;
    let mut pos: i8 = 0;

    for &instr in &instrs {
        let new_dist = (instr - pos).rem_euclid(6).cast_unsigned();
        let new_dist = if new_dist == 0 { 6 } else { new_dist };
        dist += usize::from(new_dist);
        pos = instr;
    }

    instrs.sort_by_key(|&k| cmp::Reverse(k));

    let mut max_dist: usize = 0;
    let mut pos: i8 = 0;

    for &instr in &instrs {
        let new_dist = (instr - pos).rem_euclid(6).cast_unsigned();
        let new_dist = if new_dist == 0 { 6 } else { new_dist };
        max_dist += usize::from(new_dist);
        pos = instr;
    }

    println!("{dist} {max_dist}");
}
