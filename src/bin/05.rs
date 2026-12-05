advent_of_code::solution!(5);

#[derive(Clone, Copy)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|t| {
            let t = t.trim_matches(['[', ']']);
            match t {
                "oct" => Button::Oct,
                "bksp" => Button::Bksp,
                _ if t.starts_with('*') => Button::Mul(t[1..].parse().unwrap()),
                _ if t.starts_with('/') => Button::Div(t[1..].parse().unwrap()),
                _ if t.contains("->") => {
                    let (a, b) = t.split_once("->").unwrap();
                    Button::Replace(a.parse().unwrap(), b.parse().unwrap())
                }
                _ => Button::Append(t.parse().unwrap()),
            }
        })
        .collect()
}

#[inline]
fn press(v: u32, b: Button) -> u32 {
    match b {
        Button::Oct if v > 4095 => return u32::MAX,
        Button::Append(_) if v > 999 => return u32::MAX, 
        _ => {}
    }
    match b {
        Button::Append(a) => v * 10 + a,
        Button::Mul(a) => v * a,
        Button::Div(a) => v / a,
        Button::Replace(from, to) => {
            if v == 0 {
                return if from == 0 { to } else { 0 };
            }
            let (mut v, mut res, mut place) = (v, 0, 1);
            while v > 0 {
                let d = v % 10;
                res += (if d == from { to } else { d }) * place;
                place *= 10;
                v /= 10;
            }
            res
        }
        Button::Oct => {
            let (mut v, mut res, mut place) = (v, 0, 1);
            while v > 0 {
                res += (v % 8) * place;
                place *= 10;
                v /= 8;
            }
            res
        }
        Button::Bksp => v / 10,
    }
}

fn reachable_sum(input: &str, max_presses: usize) -> u64 {
    let buttons = parse(input);
    let mut seen = [false; 10_000];
    seen[0] = true;
    let mut frontier = vec![0u32];
    let mut sum = 0u64;

    for _ in 0..max_presses {
        let mut next = Vec::new();
        for &v in &frontier {
            for &b in &buttons {
                let n = press(v, b);
                if n <= 9999 && !seen[n as usize] {
                    seen[n as usize] = true;
                    sum += n as u64;
                    next.push(n);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    sum
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(reachable_sum(input, 3))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(reachable_sum(input, usize::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
