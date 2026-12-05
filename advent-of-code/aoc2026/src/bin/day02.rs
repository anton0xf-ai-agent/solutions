fn main() {
    let file_content = std::fs::read_to_string("inputs/day02.txt").expect("read error");
    let input = file_content.lines().next().expect("no data");
    let data = parse_input(input);
    println!("part 1: {}", part1(&data));
    println!("part 2: {}", part2(&data));
}

fn parse_code(c: char) -> i64 {
    "roygbv".find(c).expect("unexpected char") as i64
}

fn parse_input(input: &str) -> Vec<i64> {
    input.chars().map(parse_code).collect()
}

fn dist(w: i64, p: i64) -> i64 {
    let x = p - w % 6;
    if x > 0 { x } else { x + 6 }
}

fn part1(prog: &[i64]) -> i64 {
    prog.iter().fold(0, |w, &p| w + dist(w, p))
}

fn part2(prog: &[i64]) -> i64 {
    let mut counts = [0_usize; 6];
    for &p in prog {
        counts[p as usize] += 1;
    }

    let mut w: i64 = 0;
    let n = counts.iter().filter(|&&n| n > 0).count();
    for _ in 0..n {
        let (p, _) = counts
            .iter()
            .enumerate()
            .filter(|&(_, &n)| n > 0)
            .max_by_key(|&(p, _)| dist(w, p as i64))
            .expect("program is empty");
        w += dist(w, p as i64);
        counts[p] -= 1;

        let pos = (w % 6) as usize;
        let count = counts[pos];
        w += 6 * count as i64;
        counts[pos] = 0;
    }
    w
}

#[test]
fn check1() {
    assert_eq!(part1(&parse_input("obbvb")), 16);
    assert_eq!(part1(&parse_input("roygbv")), 11);
    assert_eq!(part1(&parse_input("vbgyor")), 30);
    assert_eq!(part1(&parse_input("vvvvvv")), 35);
}

#[test]
fn check2() {
    assert_eq!(part2(&parse_input("rybryb")), 32);
    assert_eq!(part2(&parse_input("vrvbvg")), 33);
    assert_eq!(part2(&parse_input("groovyyoyo")), 55);
    assert_eq!(part2(&parse_input("roygbvroygbvroygbv")), 103);
}
