advent_of_code::solution!(2);

#[inline]
fn rank(b: u8) -> u8 {
    match b {
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => 0, // 'r'
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let line = input.trim_end().as_bytes();
    let mut wraps = 0u64;
    let mut prev = 0u8;

    let (blocks, rest) = line.as_chunks::<128>();
    for block in blocks {
        let mut r = [0u8; 128];
        for i in 0..128 {
            r[i] = rank(block[i]);
        }

        let mut w = (r[0] <= prev) as u8;
        for i in 1..128 {
            w += (r[i] <= r[i - 1]) as u8;
        }
        wraps += w as u64;
        prev = r[127];
    }

    let mut r = [0u8; 128];
    r[0] = prev;
    for (i, &b) in rest.iter().enumerate() {
        r[i + 1] = rank(b);
    }
    let mut w = 0u8;
    for i in 0..rest.len() {
        w += (r[i + 1] <= r[i]) as u8;
    }
    wraps += w as u64;
    prev = r[rest.len()];

    Some(prev as u64 + 6 * wraps)
}

const PATTERN: [u8; 6] = *b"rvbgyo";

fn count_byte(bytes: &[u8], c: u8) -> u64 {
    bytes
        .chunks(256)
        .map(|chunk| chunk.iter().map(|&b| (b == c) as u8).sum::<u8>() as u64)
        .sum()
}

pub fn part_two(input: &str) -> Option<u64> {
    let bytes = input.as_bytes();
    let totals = PATTERN.map(|c| count_byte(bytes, c));

    let total: u64 = totals.iter().sum();
    let trailing_empty = totals.iter().rev().take_while(|&&n| n == 0).count() as u64;
    Some(6 * total + trailing_empty + 1 - 6)
    // Some(6 * input.len() as u64 - 5)
}

#[allow(dead_code)]
pub fn part_two_old(input: &str) -> Option<u64> {
    let chars: Vec<char> = input.chars().collect();
    let pattern: Vec<char> = "rvbgyo".chars().collect();
    let mut result = 1;
    for color in &pattern {
        let amount = chars.iter().filter(|&x| x == color).count();
        result += amount * 6;
        result -= 1;
    }

    for color in pattern.iter().rev() {
        let amount = chars.iter().filter(|&x| x == color).count();
        if amount == 0 {
            result += 1;
        } else {
            break;
        }
    }

    Some(result as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(33));
    }
}
