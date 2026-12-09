use std::{
    collections::{HashSet, VecDeque},
    fs::read_to_string,
};

use parse_display::{Display, FromStr};

use Button::*;

#[derive(Display, FromStr, Clone, PartialEq, Debug)]
enum Button {
    #[display("[{0}]")]
    Append(u8),

    #[display("[*{0}]")]
    Mult(u8),

    #[display("[/{0}]")]
    Div(u8),

    #[display("[{0}->{1}]")]
    Replace(u8, u8),

    #[display("[oct]")]
    Octal,

    #[display("[bksp]")]
    Backspace,
}

fn main() {
    let buttons: Vec<Button> =
        parse(&read_to_string("inputs/day05.txt").expect("read error"));
    println!(
        "buttons: {}",
        buttons
            .iter()
            .map(|btn| format!("{}", btn))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!("part 1: {}", part1(&buttons));
    println!("part 2: {}", part2(&buttons));
}

fn parse(s: &str) -> Vec<Button> {
    s.split_whitespace()
        .map(|s| {
            s.trim()
                .parse()
                .unwrap_or_else(|err| panic!("parse error for '{s}': {err}"))
        })
        .collect()
}

#[test]
fn test_parse() {
    assert_eq!(
        parse("[9] [*9] [/2] [1->9] [oct] [bksp]"),
        vec!(Append(9), Mult(9), Div(2), Replace(1, 9), Octal, Backspace)
    );
}

fn from_num(num: &[u8]) -> u64 {
    let mut res: u64 = 0;
    for &d in num {
        res = res * 10 + d as u64;
    }
    res
}

#[test]
fn test_from_num() {
    assert_eq!(from_num(&vec!(0)), 0);
    assert_eq!(from_num(&vec!(1, 2, 0)), 120);
}

fn to_num(mut n: u64, base: u8) -> Vec<u8> {
    if n == 0 {
        return vec![0];
    }
    let b = base as u64;
    let mut res = VecDeque::new();
    while n > 0 {
        res.push_front((n % b) as u8);
        n /= b;
    }
    res.into()
}

#[test]
fn test_to_num() {
    assert_eq!(to_num(0, 10), vec!(0));
    assert_eq!(to_num(2, 10), vec!(2));
    assert_eq!(to_num(12, 10), vec!(1, 2));
    assert_eq!(to_num(120, 10), vec!(1, 2, 0));
}

fn apply_to(btn: &Button, num: &[u8]) -> Vec<u8> {
    match *btn {
        Append(d) => {
            if num == vec![0] {
                vec![d]
            } else {
                let mut res: Vec<u8> = num.into();
                res.push(d);
                res
            }
        }
        Mult(d) => to_num(from_num(num) * d as u64, 10),
        Div(d) => to_num(from_num(num) / d as u64, 10),
        Replace(f, t) => num.iter().map(|&d| if d == f { t } else { d }).collect(),
        Octal => to_num(from_num(num), 8),
        Backspace => {
            let mut res: Vec<u8> = num.into();
            res.pop();
            if res.is_empty() {
                res.push(0);
            }
            res
        }
    }
}

#[test]
fn test_apply_to() {
    assert_eq!(apply_to(&Append(2), &vec!(0)), vec!(2));
    assert_eq!(apply_to(&Append(2), &vec!(1)), vec!(1, 2));
    assert_eq!(apply_to(&Append(3), &vec!(1, 2)), vec!(1, 2, 3));
    assert_eq!(apply_to(&Mult(2), &vec!(1, 6)), vec!(3, 2));
    assert_eq!(apply_to(&Div(2), &vec!(1, 6)), vec!(8));
    assert_eq!(apply_to(&Div(2), &vec!(1, 3)), vec!(6));
    assert_eq!(
        apply_to(&Replace(2, 3), &vec!(1, 2, 3, 4, 2)),
        vec!(1, 3, 3, 4, 3)
    );
    assert_eq!(apply_to(&Octal, &vec!(1, 2, 3)), vec!(1, 7, 3));
    assert_eq!(apply_to(&Octal, &vec!(1, 7, 3)), vec!(2, 5, 5));
    assert_eq!(apply_to(&Backspace, &vec!(1, 7, 3)), vec!(1, 7));
    assert_eq!(apply_to(&Backspace, &vec!(1, 7)), vec!(1));
    assert_eq!(apply_to(&Backspace, &vec!(7)), vec!(0));
}

fn part1(buttons: &[Button]) -> u64 {
    let mut res: Vec<Vec<u8>> = vec![vec![0]];
    for _ in 0..3 {
        for num in res.clone() {
            for btn in buttons {
                res.push(apply_to(btn, &num));
            }
        }
    }
    let nums: HashSet<u64> = res.into_iter().map(|num| from_num(&num)).collect();
    nums.iter().sum()
}

fn part2(buttons: &[Button]) -> u64 {
    let mut q = VecDeque::from([vec![0_u8]]);
    let mut s = HashSet::<Vec<u8>>::new();
    while let Some(num) = q.pop_front() {
        s.insert(num.clone());
        for btn in buttons {
            let mum = apply_to(btn, &num);
            if mum.len() > 4 {
                continue;
            }
            if !s.contains(&mum) {
                q.push_back(mum);
            }
        }
    }
    s.iter().map(|num| from_num(num)).sum()
}

#[test]
fn test() {
    let buttons = parse("[9] [*9] [/2] [1->9] [oct] [bksp]");
    assert_eq!(part1(&buttons), 4268);
    assert_eq!(part2(&buttons), 35332647);
}
