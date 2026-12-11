use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let file = File::open("inputs/day06.txt").expect("read err");
    let reader = BufReader::new(file);
    let graph = parse(reader);
    println!("part 1: {}", part1(&graph));

    let locs = HashMap::from([
        (1, Loc::new(47, 30)),
        (2, Loc::new(29, 59)),
        (3, Loc::new(56, 35)),
    ]);

    println!("part 2: {}", part2(&graph, &locs, 2026));
}

type Graph = HashMap<u64, HashSet<u64>>;

fn parse(reader: impl BufRead) -> Graph {
    let mut res = Graph::new();
    for line in reader.lines().map(|l| l.unwrap()) {
        let (x, ys) = parse_line(&line);
        for y in ys {
            res.entry(x).or_default().insert(y);
            res.entry(y).or_default().insert(x);
        }
    }
    res
}

fn parse_line(line: &str) -> (u64, Vec<u64>) {
    let (id, ids) = line.split_once('-').expect("parse err");
    let x = id.parse().expect("parse id err");
    let ys: Vec<u64> = ids
        .split(',')
        .map(|id| id.parse().expect("parse ids err"))
        .collect();
    (x, ys)
}

fn part1(g: &Graph) -> u64 {
    // start BFS from corners
    let mut q: VecDeque<u64> = g
        .iter()
        .filter(|&(_, ys)| ys.len() == 2)
        .map(|(&x, _)| x)
        .collect();
    let mut visited = HashSet::<u64>::new();
    let mut last: u64 = 0;
    while let Some(x) = q.pop_front() {
        if visited.contains(&x) {
            continue;
        }
        visited.insert(x);
        last = x;
        for &y in &g[&x] {
            q.push_back(y);
        }
    }
    last
}

#[derive(PartialEq, Copy, Clone, Display, Debug)]
#[display("{x},{y}")]
struct Loc {
    x: i64,
    y: i64,
}

impl Loc {
    fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    fn plus(&self, o: &Loc) -> Loc {
        Loc::new(self.x + o.x, self.y + o.y)
    }

    fn minus(&self, o: &Loc) -> Loc {
        Loc::new(self.x - o.x, self.y - o.y)
    }
}

type Locs = HashMap<u64, Loc>;

fn part2(g: &Graph, locs: &Locs, id: u64) -> Loc {
    let mut grid = place(g);
    for _ in 0..4 {
        for m in vec!(&grid, &mirror(&grid)) {
            if let Some(lx) = try_locate(m, locs) {
                return lx[&id];
            }
        }
        grid = rotate(&grid);
    }
    panic!("solution not found");
}

fn place(g: &Graph) -> Vec<Vec<u64>> {
    let mut visited: HashSet<u64> = HashSet::new();

    // start from corner
    let (&x, xs) = g
        .iter()
        .find(|&(_, xs)| xs.len() == 2)
        .expect("corner not found");

    let mut res: Vec<Vec<u64>> = Vec::new();

    let mut row: Vec<u64> = Vec::new();
    visited.insert(x);
    row.push(x);

    let mut ys: HashSet<u64> = xs.clone();
    while ys.len() > 1 {
        // go along the side
        let &y = ys
            .iter()
            .find(|&&y| neighbours(g, &visited, y).len() <= 2)
            .expect("cannot continue");
        visited.insert(y);
        row.push(y);
        ys = neighbours(g, &visited, y);
    }
    res.push(row);

    // follow the neighbours of the first line etc.
    loop {
        let prev = res.last().expect("no prev row");
        if let Some(_) = neighbours(g, &visited, prev[0]).iter().next() {
            let next: Vec<u64> = prev
                .iter()
                .map(|&x| follow_neighbour(g, &mut visited, x))
                .collect();
            res.push(next);
        } else {
            break;
        }
    }
    res
}

fn neighbours(g: &Graph, visited: &HashSet<u64>, x: u64) -> HashSet<u64> {
    g[&x]
        .iter()
        .filter(|&t| !visited.contains(t))
        .map(|&t| t)
        .collect()
}

fn follow_neighbour(g: &Graph, visited: &mut HashSet<u64>, x: u64) -> u64 {
    let xs = neighbours(g, visited, x);
    let res = xs.iter().next().map(|&t| t).expect("a neighbour expected");
    visited.insert(res);
    res
}

fn mirror(m: &[Vec<u64>]) -> Vec<Vec<u64>> {
    m.iter().rev().cloned().collect()
}

// rotate clockwise
fn rotate(m: &[Vec<u64>]) -> Vec<Vec<u64>> {
    let rows = m.len();
    let cols = m[0].len();
    let mut res: Vec<Vec<u64>> = Vec::new();
    for j in 0..cols {
        let mut row: Vec<u64> = Vec::new();
        for i in 0..rows {
            row.push(m[rows - 1 - i][j]);
        }
        res.push(row);
    }
    res
}

fn try_locate(m: &[Vec<u64>], locs: &Locs) -> Option<Locs> {
    if locs.is_empty() {
        return None;
    }
    let init: Locs = m
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(move |(j, &id)| (id, Loc::new(j as i64, i as i64)))
        })
        .collect();
    let shifts: Vec<Loc> = locs.iter().map(|(x, lx)| lx.minus(&init[x])).collect();
    let shift = shifts.iter().next().expect("empty shifts");
    if !shifts.iter().all(|s| *s == *shift) {
        return None;
    }
    Some(init.iter().map(|(&x, lx)| (x, lx.plus(shift))).collect())
}

#[cfg(test)]
use indoc::indoc;
use parse_display::Display;

#[test]
fn test() {
    let graph = parse(
        indoc! {"
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        "}
        .as_bytes(),
    );
    assert_eq!(graph[&8], HashSet::from([3, 6, 7]));
    assert_eq!(part1(&graph), 6);

    println!("place: {:?}", place(&graph));

    let locs: Locs = HashMap::from([
        (1, Loc::new(11, 20)),
        (2, Loc::new(10, 22)),
        (3, Loc::new(12, 20)),
    ]);
    assert_eq!(part2(&graph, &locs, 7), Loc::new(12,22));
}
