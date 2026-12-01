use std::{
    cmp,
    io::{self, BufRead},
    str::FromStr,
};

use indexmap::{IndexMap, map::Entry};

fn main() {
    let stdin = io::stdin().lock();
    let ids = stdin.lines().map(|l| u32::from_str(&l.unwrap()).unwrap());

    let mut map: IndexMap<u32, usize> = IndexMap::new();
    for id in ids {
        match map.entry(id) {
            Entry::Occupied(mut occupied_entry) => *occupied_entry.get_mut() += 1,
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(1);
            }
        }
    }

    map.sort_unstable_by_key(|_, &v| cmp::Reverse(v));

    let max_product: u32 = map.keys().copied().take(3).product();
    let min_product: u32 = map.keys().rev().copied().take(3).product();

    println!("{max_product} {min_product}")
}
