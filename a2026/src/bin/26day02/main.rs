use std::cmp::Reverse;

use lib::{itertools::Itertools, tern};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

fn map(c: u8) -> u32 {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!(),
    }
}

fn part1(input: &str) -> u32 {
    let mut pos = 0;
    for marker_mod in input.bytes().map(map) {
        let pos_mod = pos % 6;
        pos += tern!(
            pos_mod < marker_mod,
            marker_mod - pos_mod,
            6 - pos_mod + marker_mod
        );
    }

    pos
}

fn map2(c: u8) -> u32 {
    match c {
        b'r' => 6,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!(),
    }
}

fn part2(input: &str) -> u32 {
    let mut pos = 0;
    for marker_mod in input.bytes().sorted_by_key(|x| Reverse(map2(*x))).map(map) {
        let pos_mod = pos % 6;
        pos += tern!(
            pos_mod < marker_mod,
            marker_mod - pos_mod,
            6 - pos_mod + marker_mod
        );
    }
    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), 3895);
        assert_eq!(part2(input), 6337);
    }
}
