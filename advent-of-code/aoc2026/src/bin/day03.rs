use std::cmp::min;

fn main() {
    let content = std::fs::read_to_string("inputs/day03.txt").expect("read error");
    let input: Vec<_> = parse_content(&content);
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

fn parse_content(content: &str) -> Vec<Vec<bool>> {
    content.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> Vec<bool> {
    line.chars().map(|ch| ch == '#').collect()
}

fn part1(m: &[Vec<bool>]) -> i64 {
    let mut count = 0_i64;
    for (i, row) in m.iter().enumerate() {
        let js: Vec<usize> = row
            .iter()
            .enumerate()
            .filter_map(|(j, &b)| b.then_some(j))
            .collect();
        for (ji, &j) in js.iter().enumerate() {
            for &k in &js[(ji + 1)..] {
                let l = i + (k - j);
                if l < m.len() && m[l][j] && m[l][k] {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part2(m: &[Vec<bool>]) -> i64 {
    let h = m.len();
    let mut count = 0_i64;

    // debug
    // let mut d: Vec<Vec<char>> = m
    //     .iter()
    //     .map(|row| row.iter().map(|&b| if b { '0' } else { '.' }).collect())
    //     .collect();

    for (i, row) in m.iter().enumerate() {
        let w = row.len();
        for j in row.iter().enumerate().filter_map(|(j, &b)| b.then_some(j)) {
            for dj in 1..min(w - j, h - i) {
                for di in 0..(h - i - dj) {
                    let b1 = m[i + di][j + dj];
                    let b2 = j + dj >= di && m[i + di + dj][j + dj - di];
                    let b3 = j >= di && m[i + dj][j - di];
                    if b1 && b2 && b3 {
                        // debug
                        // inc_char(&mut d[i][j]);
                        // inc_char(&mut d[i + di][j + dj]);
                        // inc_char(&mut d[i + di + dj][j + dj - di]);
                        // inc_char(&mut d[i + dj][j - di]);

                        count += 1;
                    }
                }
            }
        }
    }
    // debug
    // println!(
    //     "debug:\n{}",
    //     d.iter()
    //         .map(|row| row.iter().collect::<String>())
    //         .collect::<Vec<_>>()
    //         .join("\n")
    // );

    count
}

// debug
// fn inc_char(cell: &mut char) {
//     *cell = (*cell as u8 + 1) as char;
// }

#[cfg(test)]
use indoc::indoc;

#[test]
fn check1() {
    assert_eq!(part1(&parse_content("#.#\n...\n#.#")), 1);
}

#[test]
fn check2() {
    let m0 = parse_content(indoc! {"
        .#..
        ...#
        #...
        ..#.
    "});
    assert_eq!(part2(&m0), 1);

    let m1 = parse_content(indoc! {"
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
    "});
    assert_eq!(part1(&m1), 5);
    assert_eq!(part2(&m1), 6);

    let m2 = parse_content(indoc! {"
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
    "});
    assert_eq!(part2(&m2), 6);
}
