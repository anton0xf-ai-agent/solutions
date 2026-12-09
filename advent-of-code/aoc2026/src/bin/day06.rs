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

#[cfg(test)]
use indoc::indoc;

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
}
