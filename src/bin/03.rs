advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let bytes = input.as_bytes();
    let width = bytes
        .iter()
        .position(|&c| c == b'\n')
        .unwrap_or(bytes.len());
    let stride = width + 1;
    let height = (bytes.len() + 1) / stride;
    let is_tree = |r: usize, c: usize| bytes[r * stride + c] == b'#';

    let mut result = 0u64;
    let mut cols: Vec<usize> = Vec::with_capacity(width);

    for x in 0..height {
        cols.clear();
        let row = &bytes[(x * stride)..(x * stride + width)];
        cols.extend(
            row.iter()
                .enumerate()
                .filter(|&(_, &c)| c == b'#')
                .map(|(j, _)| j),
        );

        let max_d = height - 1 - x;
        for (a, &y) in cols.iter().enumerate() {
            for &y2 in &cols[a + 1..] {
                let d = y2 - y;
                if d > max_d {
                    break;
                }
                if is_tree(x + d, y) && is_tree(x + d, y2) {
                    result += 1;
                }
            }
        }
    }
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let bytes = input.as_bytes();
    let width = bytes
        .iter()
        .position(|&c| c == b'\n')
        .unwrap_or(bytes.len());
    let stride = width + 1;
    let height = (bytes.len() + 1) / stride;
    let get_value = |r: usize, c: usize| bytes[r * stride + c];

    let rows: Vec<Vec<usize>> = (0..height)
        .map(|r| {
            bytes[r * stride..r * stride + width]
                .iter()
                .enumerate()
                .filter(|&(_, &c)| c == b'#')
                .map(|(j, _)| j)
                .collect()
        })
        .collect();

    let mut result = 0u64;

    for x in 0..height {
        for dx in 1..height - x {
            let row = &rows[x + dx];
            let mut start = 0;
            for &y in &rows[x] {
                if y + dx >= width {
                    break;
                }
                while start < row.len() && row[start] < y {
                    start += 1;
                }
                let max_dy = x.min(width - 1 - y - dx);
                for &jy in &row[start..] {
                    let dy = jy - y;
                    if dy > max_dy {
                        break;
                    }
                    result += (get_value(x + dx - dy, y + dy + dx) & get_value(x - dy, y + dx) & 1)
                        as u64;
                }
            }
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
