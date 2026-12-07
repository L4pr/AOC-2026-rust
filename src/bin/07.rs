use std::collections::{HashMap, VecDeque};
use nalgebra::DMatrix;

advent_of_code::solution!(7);

pub fn part_one(input: &str) -> Option<u64> {
    let mut queue = input.lines().collect::<VecDeque<_>>();
    let mut coordinates: HashMap<&str, (usize, usize)> = HashMap::new();

    loop {
        let line = queue.pop_front().unwrap();
        let parts = line.split_once(" is ").unwrap();
        let mut coordinate = None;
        if parts.1.starts_with("between") {
            let parts2 = parts.1.split_once("between ").unwrap().1.split_once(" and ").unwrap();
            let cord1 = coordinates.get(parts2.0);
            let cord2 = coordinates.get(parts2.1);
            if !cord1.is_none() && !cord2.is_none() {
                let cord1 = cord1.unwrap();
                let cord2 = cord2.unwrap();
                coordinate = Some(((cord1.0 + cord2.0) / 2, (cord1.1 + cord2.1) / 2));
            }
        } else if parts.1.starts_with("at") {
            let cords = parts.1.split_once("at ").unwrap().1.split_once(',').unwrap();
            let cord1 = cords.0.parse::<usize>().unwrap();
            let cord2 = cords.1.parse::<usize>().unwrap();
            coordinate = Some((cord1, cord2));
        } else {
            let parts2 = parts.1.split_once(" from ").unwrap();
            let from = coordinates.get(parts2.1);
            if from.is_some() {
                let cord_divs = parts2.0.split_once(',').unwrap();
                let plus_minus1 = cord_divs.0.starts_with('+');
                let plus_minus2 = cord_divs.1.starts_with('+');
                let div1 = cord_divs.0[1..].parse::<usize>().unwrap() as isize;
                let div2 = cord_divs.1[1..].parse::<usize>().unwrap() as isize;
                let from = *from.unwrap();
                let mut from = (from.0 as isize, from.1 as isize);
                from.0 += if plus_minus1 { div1 } else { -div1 };
                from.1 += if plus_minus2 { div2 } else { -div2 };
                coordinate = Some((from.0 as usize, from.1 as usize));
            }
        }

        if coordinate.is_some() {
            if parts.0 == "SHOVEL" {
                println!("{:?}", coordinate.unwrap());
                break;
            }
            coordinates.insert(parts.0, coordinate.unwrap());
        } else {
            queue.push_back(line);
        }
    }




    Some(0)
}

pub fn part_two(input: &str) -> Option<u64> {
    // let mut queue = input.lines().collect::<VecDeque<_>>();
    // let mut coordinates: HashMap<&str, (isize, isize)> = HashMap::new();
    //
    // loop {
    //     let line = queue.pop_front().unwrap();
    //     let parts = line.split_once(" is ").unwrap();
    //     let mut coordinate = None;
    //     if parts.1.starts_with("between") {
    //         let parts2 = parts.1.split_once("between ").unwrap().1.split_once(" and ").unwrap();
    //         let cord1 = coordinates.get(parts2.0);
    //         let cord2 = coordinates.get(parts2.1);
    //         if cord1.is_some() && cord2.is_some() {
    //             let cord1 = cord1.unwrap();
    //             let cord2 = cord2.unwrap();
    //             coordinate = Some(((cord1.0 + cord2.0) / 2, (cord1.1 + cord2.1) / 2));
    //             if check_coordinates(&mut coordinates, &mut queue, parts.0, coordinate, line) {
    //                 break;
    //             }
    //         } else {
    //             let cord3 = coordinates.get(parts.0);
    //             if cord3.is_some() {
    //                 let cord3 = cord3.unwrap();
    //                 if cord1.is_some() {
    //                     let cord1 = cord1.unwrap();
    //                     coordinate = Some(((cord3.0 + cord3.0 - cord1.0), (cord3.1 + cord3.1 - cord1.1)));
    //                     if check_coordinates(&mut coordinates, &mut queue, parts2.1, coordinate, line) {
    //                         break;
    //                     }
    //                 } else if cord2.is_some() {
    //                     let cord2 = cord2.unwrap();
    //                     coordinate = Some(((cord3.0 - (cord2.0 - cord3.0)), (cord3.1 - (cord2.1 - cord3.1))));
    //                     if check_coordinates(&mut coordinates, &mut queue, parts2.0, coordinate, line) {
    //                         break;
    //                     }
    //                 } else {
    //                     if check_coordinates(&mut coordinates, &mut queue, parts.0, coordinate, line) {
    //                         break;
    //                     }
    //                 }
    //             } else {
    //                 if check_coordinates(&mut coordinates, &mut queue, parts.0, coordinate, line) {
    //                     break;
    //                 }
    //             }
    //         }
    //     } else if parts.1.starts_with("at") {
    //         let cords = parts.1.split_once("at ").unwrap().1.split_once(',').unwrap();
    //         let cord1 = cords.0.parse::<isize>().unwrap();
    //         let cord2 = cords.1.parse::<isize>().unwrap();
    //         coordinate = Some((cord1, cord2));
    //         if check_coordinates(&mut coordinates, &mut queue, parts.0, coordinate, line) {
    //             break;
    //         }
    //     } else {
    //         let parts2 = parts.1.split_once(" from ").unwrap();
    //         let from = coordinates.get(parts2.1);
    //         if from.is_some() {
    //             let cord_divs = parts2.0.split_once(',').unwrap();
    //             let plus_minus1 = cord_divs.0.starts_with('+');
    //             let plus_minus2 = cord_divs.1.starts_with('+');
    //             let div1 = cord_divs.0[1..].parse::<isize>().unwrap();
    //             let div2 = cord_divs.1[1..].parse::<isize>().unwrap();
    //             let from = *from.unwrap();
    //             let mut from = (from.0, from.1);
    //             from.0 += if plus_minus1 { div1 } else { -div1 };
    //             from.1 += if plus_minus2 { div2 } else { -div2 };
    //             coordinate = Some((from.0, from.1));
    //             if check_coordinates(&mut coordinates, &mut queue, parts.0, coordinate, line) {
    //                 break;
    //             }
    //         } else {
    //             let from = coordinates.get(parts.0);
    //             if from.is_some() {
    //                 let cord_divs = parts2.0.split_once(',').unwrap();
    //                 let plus_minus1 = cord_divs.0.starts_with('+');
    //                 let plus_minus2 = cord_divs.1.starts_with('+');
    //                 let div1 = cord_divs.0[1..].parse::<isize>().unwrap();
    //                 let div2 = cord_divs.1[1..].parse::<isize>().unwrap();
    //                 let from = *from.unwrap();
    //                 let mut from = (from.0, from.1);
    //                 from.0 += if plus_minus1 { -div1 } else { div1 };
    //                 from.1 += if plus_minus2 { -div2 } else { div2 };
    //                 coordinate = Some((from.0, from.1));
    //                 if check_coordinates(&mut coordinates, &mut queue, parts2.1, coordinate, line) {
    //                     break;
    //                 }
    //             } else {
    //                 if check_coordinates(&mut coordinates, &mut queue, parts.0, coordinate, line) {
    //                     break;
    //                 }
    //             }
    //         }
    //
    //     }
    // }

    let target = "X";

    let mut equations: Vec<(Vec<(&str, f64)>, f64, f64)> = Vec::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let (a, rest) = line.split_once(" is ").unwrap();
        if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = coords.split_once(',').unwrap();
            equations.push((vec![(a, 1.0)], x.parse().unwrap(), y.parse().unwrap()));
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (b, c) = pair.split_once(" and ").unwrap();
            equations.push((vec![(a, 2.0), (b, -1.0), (c, -1.0)], 0.0, 0.0));
        } else {
            let (offset, b) = rest.split_once(" from ").unwrap();
            let (dx, dy) = offset.split_once(',').unwrap();
            equations.push((vec![(a, 1.0), (b, -1.0)], dx.parse().unwrap(), dy.parse().unwrap()));
        }
    }

    let mut ids: HashMap<&str, usize> = HashMap::new();
    for (terms, _, _) in &equations {
        for &(name, _) in terms {
            let next = ids.len();
            ids.entry(name).or_insert(next);
        }
    }

    let mut matrix = DMatrix::<f64>::zeros(equations.len(), ids.len());
    let mut rhs = DMatrix::<f64>::zeros(equations.len(), 2);
    for (row, (terms, x, y)) in equations.iter().enumerate() {
        for &(name, coef) in terms {
            matrix[(row, ids[name])] += coef;
        }
        rhs[(row, 0)] = *x;
        rhs[(row, 1)] = *y;
    }

    let solution = matrix.svd(true, true).solve(&rhs, 1e-9).unwrap();
    let col = ids[target];
    let (x, y) = (solution[(col, 0)].round() as i64, solution[(col, 1)].round() as i64);
    println!("{x},{y}");

    Some(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(0));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
