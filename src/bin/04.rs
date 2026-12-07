advent_of_code::solution!(4);

const SMALLEST_PERIOD: [u8; 128] = {
    let mut table = [0u8; 128];
    let mut conflict_mask = 0;
    while conflict_mask < 128 {
        let mut period = 1;
        'try_period: while period < 8 {
            let mut distance = period;
            while distance < 8 {
                if conflict_mask & (1 << (distance - 1)) != 0 {
                    period += 1;
                    continue 'try_period;
                }
                distance += period;
            }
            break;
        }
        table[conflict_mask] = period as u8;
        conflict_mask += 1;
    }
    table
};

fn min_instructions(barcode: &[u8]) -> u64 {
    let length = barcode.len();
    let mut conflict_mask = 0u32;
    for first in 0..length {
        let first_colour = barcode[first];
        for second in first + 1..length {
            let second_colour = barcode[second];
            let is_conflict =
                (first_colour != b'?') & (second_colour != b'?') & (first_colour != second_colour);
            let distance = second - first;
            conflict_mask |= (is_conflict as u32) << (distance - 1);
        }
    }
    let period = SMALLEST_PERIOD[conflict_mask as usize] as usize;
    period.min(length) as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .as_bytes()
            .split(|&byte| byte == b'\n')
            .filter(|barcode| !barcode.is_empty())
            .map(min_instructions)
            .sum(),
    )
}

fn quickly_rejected(barcode: &[u8], period: usize) -> bool {
    (0..period.min(2)).any(|start| {
        let mut colour: Option<u8> = None;
        !(start..barcode.len())
            .step_by(period)
            .all(|i| match barcode[i] {
                b'?' => true,
                c => match colour {
                    None => {
                        colour = Some(c);
                        true
                    }
                    Some(seen) => seen == c,
                },
            })
    })
}

fn fits(barcode: &[u8], period: usize, colours: &mut Vec<u8>) -> bool {
    colours.clear();
    colours.resize(period, b'?');
    for chunk in barcode.chunks(period) {
        let mut conflict = false;
        for (colour, &c) in colours.iter_mut().zip(chunk) {
            let first = if *colour == b'?' { c } else { *colour };
            conflict |= (c != b'?') & (c != first);
            *colour = first;
        }
        if conflict {
            return false;
        }
    }
    true
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut barcode = input.as_bytes().to_vec();
    barcode.retain(|&b| b != b'\n');

    let mut colours = Vec::new();
    for period in 1..barcode.len() {
        if !quickly_rejected(&barcode, period) && fits(&barcode, period, &mut colours) {
            return Some(period as u64);
        }
    }
    Some(barcode.len() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
