use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("inputs/day01.txt")?;
    let input = BufReader::new(file)
        .lines()
        .map(|line| Ok(line?.parse::<i64>()?))
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
    let m = count_ids(&input);
    println!("part 1: {}", part1(&m));
    println!("part 2: {}", part2(&m));
    Ok(())
}

fn count_ids(input: &[i64]) -> HashMap<i64, usize> {
    input.iter().fold(HashMap::new(), |mut acc, &id| {
        let entry = acc.entry(id);
        let count: &mut usize = entry.or_insert(0);
        *count += 1;
        acc
    })
}

fn part1(m: &HashMap<i64, usize>) -> i64 {
    let mut counts: Vec<(&i64, &usize)> = m.iter().collect();
    counts.sort_unstable_by(|x, y| y.1.cmp(x.1));
    counts.truncate(3);
    counts.iter().fold(1, |acc, &(&id, _)| acc * id)
}

fn part2(m: &HashMap<i64, usize>) -> i64 {
    let mut counts: Vec<(&i64, &usize)> = m.iter().collect();
    counts.sort_unstable_by(|x, y| x.1.cmp(y.1));
    counts.truncate(3);
    counts.iter().fold(1, |acc, &(&id, _)| acc * id)
}

#[test]
fn check() {
    let input = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43,
        78, 57, 45, 57, 76, 43, 43, 76,
    ];
    let m = count_ids(&input);
    assert_eq!(part1(&m), 186276);
    assert_eq!(part2(&m), 193050);
}
