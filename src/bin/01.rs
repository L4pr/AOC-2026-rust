advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = [0u16; 1024];
    let (lines, _) = input.as_bytes().as_chunks::<4>();

    for &[a, b, c, _newline] in lines {
        counts[parse3(a, b, c)] += 1;
    }

    let mut top = [(0u16, 0usize); 3];
    for (id, &c) in counts.iter().enumerate() {
        if c > top[2].0 {
            top[2] = (c, id);
            if top[2].0 > top[1].0 {
                top.swap(1, 2);
            }
            if top[1].0 > top[0].0 {
                top.swap(0, 1);
            }
        }
    }
    Some(top.iter().map(|&(_, id)| id as u64).product())
}

#[inline(always)]
fn parse3(a: u8, b: u8, c: u8) -> usize {
    let n = (a.wrapping_sub(b'0') as usize) * 100
        + (b.wrapping_sub(b'0') as usize) * 10
        + (c.wrapping_sub(b'0') as usize);
    n & 1023
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = [0u16; 1024];
    let (lines, _) = input.as_bytes().as_chunks::<4>();

    for &[a, b, c, _newline] in lines {
        counts[parse3(a, b, c)] += 1;
    }

    let mut top = [(1000u16, 0usize); 3];
    for (id, &c) in counts.iter().enumerate() {
        if c == 0 {
            continue;
        }
        if c < top[2].0 {
            top[2] = (c, id);
            if top[2].0 < top[1].0 {
                top.swap(1, 2);
            }
            if top[1].0 < top[0].0 {
                top.swap(0, 1);
            }
        }
    }
    Some(top.iter().map(|&(_, id)| id as u64).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
