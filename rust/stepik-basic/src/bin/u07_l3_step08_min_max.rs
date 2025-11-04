fn main() {
    let xs = [3, 1, 0, -5, -1, 300, 4, 2];
    let mut min_i: usize = 0;
    let mut max_i: usize = 0;
    for i in 1..xs.len() {
        if xs[i] > xs[max_i] {
            max_i = i;
        }
        if xs[i] < xs[min_i] {
            min_i = i;
        }
    }
    let (min_i_exp, max_i_exp) = (readn(), readn());
    show_correct("мин", min_i == min_i_exp);
    show_correct("макс", max_i == max_i_exp);
}

fn show_correct(name: &str, correct: bool) {
    println!("Считанный {name}.индекс {}корректный", if correct {""} else {"не"});
}

fn readn() -> usize {
    let mut s = String::new();
    std::io::stdin().read_line(&mut s).expect("read err");
    s.trim().parse().expect("parse err")
}
