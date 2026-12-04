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

fn find_instruction_length(input: &str) -> usize {
    'outer: for k in 1.. {
        let mut instructions = vec![7; k];

        for (i, c) in input.bytes().enumerate() {
            if c == b'?' {
                continue;
            }
            let m = map(c);
            if instructions[i % k] == 7 {
                instructions[i % k] = m;
            } else if instructions[i % k] != m {
                continue 'outer;
            }
        }

        return k;
    }

    unreachable!()
}

fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(|l| find_instruction_length(l) as u32)
        .sum()
}

fn part2(input: &str) -> u32 {
    let one_line = input.replace(['\r', '\n'], "");
    find_instruction_length(&one_line) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), 7920);
        assert_eq!(part2(input), 1912);
    }
}
