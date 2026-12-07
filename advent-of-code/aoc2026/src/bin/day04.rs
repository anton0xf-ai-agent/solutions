use std::{fs::read_to_string, iter::repeat_n};

fn main() {
    let content = read_to_string("inputs/day04.txt").expect("read error");
    let codes = parse(&content);
    println!("part 1: {}", part1(&codes));
    println!("part 2: {}", part2(&codes.join("")));
}

fn parse(content: &str) -> Vec<&str> {
    content.lines().collect()
}

fn part1(codes: &[&str]) -> i64 {
    codes.iter().map(|&row| min_prog(row) as i64).sum()
}

fn part2(code: &str) -> i64 {
    min_prog(code) as i64
}

fn min_prog(code: &str) -> usize {
    if code.is_empty() {
        return 0;
    }
    'n: for n in 1..code.len() {
        let mut ring: Vec<char> = repeat_n('?', n).collect();
        for (i, ch) in code.chars().enumerate() {
            if ch == '?' {
                continue;
            }
            let cell = &mut ring[i % n];
            if *cell == '?' {
                *cell = ch;
            }
            if *cell != ch {
                continue 'n;
            }
        }
        return n;
    }
    code.len()
}

#[cfg(test)]
use indoc::indoc;

#[test]
fn test_min_prog() {
    assert_eq!(min_prog(""), 0);
    assert_eq!(min_prog("r"), 1);
    assert_eq!(min_prog("rrr"), 1);
    assert_eq!(min_prog("rg"), 2);
    assert_eq!(min_prog("rgb"), 3);
    assert_eq!(min_prog("?"), 1);
    assert_eq!(min_prog("??"), 1);
    assert_eq!(min_prog("?r"), 1);
    assert_eq!(min_prog("r?"), 1);
    assert_eq!(min_prog("rb?"), 2);
    assert_eq!(min_prog("?rb"), 2);
    assert_eq!(min_prog("r?b"), 3);
}

#[test]
fn test1() {
    let codes = parse(indoc! {"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    "});
    assert_eq!(part1(&codes), 16);
}

#[test]
fn test2() {
    let code = parse(indoc! {"
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    "}).join("");
    assert_eq!(part2(&code), 16);
}
