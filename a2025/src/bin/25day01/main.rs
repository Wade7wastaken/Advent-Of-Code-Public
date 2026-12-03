use lib::{IteratorExt, num::Integer};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

fn parse_instr(l: &str) -> (&str, i32) {
    let (a, b) = l.split_at(1);
    (a, b.parse::<i32>().unwrap())
}

fn move_dial(dial: i32, (dir, n): (&str, i32)) -> i32 {
    match dir {
        "R" => (dial + n).rem_euclid(100),
        "L" => (dial - n).rem_euclid(100),
        _ => panic!(),
    }
}

fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(parse_instr)
        .apply(50, move_dial)
        .count_where(|dial| dial == 0) as u32
}

const fn custom_div(mut x: i32) -> (i32, i32) {
    let mut quot = 0;

    while x < 0 {
        quot += 1;
        x += 100;
    }
    (quot, x)
}

fn part2(input: &str) -> i32 {
    let mut dial = 50i32;

    let mut at_0 = 0;

    for inst in input.lines() {
        let (a, b) = inst.split_at(1);
        let n = b.parse::<i32>().unwrap();

        match a {
            "R" => {
                let (crosses, new_dial) = (dial + n).div_rem(&100);
                at_0 += crosses;
                dial = new_dial;
            }
            "L" => {
                if dial == 0 {
                    at_0 -= 1;
                }

                let (crosses, new_dial) = custom_div(dial - n);
                at_0 += crosses;
                dial = new_dial;

                if new_dial == 0 {
                    at_0 += 1;
                }
            }
            _ => panic!(),
        }
    }

    at_0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), 1158);
        assert_eq!(part2(input), 6860);
    }
}
