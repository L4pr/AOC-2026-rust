use std::collections::{HashMap, VecDeque};

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let lights: Vec<(usize, Vec<usize>)> = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (light, rest) = l.split_once('-').unwrap();
            let targets = rest.split(',').map(|n| n.parse().unwrap()).collect();
            (light.parse().unwrap(), targets)
        })
        .collect();

    let mut connections: HashMap<usize, (usize, Vec<usize>)> = HashMap::new();
    for light in lights {
        let entry = connections.entry(light.0).or_insert((0, Vec::new()));
        entry.0 += light.1.len();
        entry.1.extend(light.1.iter());
        for l in light.1 {
            let e = connections.entry(l).or_insert((0, Vec::new()));
            e.0 += 1;
            e.1.push(light.0);
        }
    }
    let mut dist: HashMap<usize, usize> = HashMap::new();
    let mut queue = VecDeque::new();

    for (&id, (count, _)) in &connections {
        if *count < 4 {
            dist.insert(id, 0);
            queue.push_back(id);
        }
    }

    while let Some(id) = queue.pop_front() {
        let d = dist[&id];
        for &next in &connections[&id].1 {
            if !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }

    let max = *dist.values().max().unwrap();
    let result = dist.iter().find(|d| *d.1 == max).unwrap().0;

    Some(*result as u64)
}

fn steps_from(neighbours: &HashMap<usize, Vec<usize>>, start: usize) -> HashMap<usize, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(id) = queue.pop_front() {
        let d = dist[&id];
        for &next in &neighbours[&id] {
            if !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut neighbours: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let (light, rest) = line.split_once('-').unwrap();
        let light: usize = light.parse().unwrap();
        for target in rest.split(',') {
            let target: usize = target.parse().unwrap();
            neighbours.entry(light).or_default().push(target);
            neighbours.entry(target).or_default().push(light);
        }
    }


    let corners: Vec<usize> = neighbours
        .iter()
        .filter(|(_, n)| n.len() == 2)
        .map(|(id, _)| *id)
        .collect();
    let a = corners[0];
    let from_a = steps_from(&neighbours, a);
    let b = *corners[1..].iter().min_by_key(|c| from_a[c]).unwrap(); // nearest corner: same side as a
    let from_b = steps_from(&neighbours, b);
    let side = from_a[&b] as i64; // width - 1

    let position = |id: usize| {
        let (da, db) = (from_a[&id] as i64, from_b[&id] as i64);
        ((da + db - side) / 2, (da - db + side) / 2)
    };


    let orientations: [(i64, i64, i64, i64); 8] = [
        (1, 0, 0, 1), (0, -1, 1, 0), (-1, 0, 0, -1), (0, 1, -1, 0),
        (1, 0, 0, -1), (-1, 0, 0, 1), (0, 1, 1, 0), (0, -1, -1, 0),
    ];

    let targets = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let wanted = 2026;


    for (a, b, c, d) in orientations {
        let place = |id: usize| {
            let (row, col) = position(id);
            (a * row + b * col, c * row + d * col)
        };
        let (x1, y1) = place(targets[0].0);
        let (dx, dy) = (targets[0].1 .0 - x1, targets[0].1 .1 - y1);
        let fits = targets.iter().all(|&(id, (x, y))| {
            let (px, py) = place(id);
            (px + dx, py + dy) == (x, y)
        });
        if fits {
            let (_px, _py) = place(wanted);
            // println!("{}, {}", _px + dx, _py + dy);
        }
    }

    Some(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(0));
    }
}
