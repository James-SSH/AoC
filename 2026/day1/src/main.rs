use std::{fs, ops::MulAssign};

const FILE_NAME: &str = "./input.list";

fn main() {
    let list = fs::read_to_string(FILE_NAME).unwrap();
    let mut id_freq = list
        .lines()
        .map(|l| i32::from_str_radix(l, 10).unwrap())
        .fold(
            std::collections::HashMap::<i32, u32>::new(),
            |mut acc, val| {
                *acc.entry(val).or_default() += 1u32;
                acc
            },
        )
        .into_iter()
        .map(|(k, v)| (k, v))
        .collect::<Vec<(i32, u32)>>();

    id_freq.sort_by(|a, b| a.1.cmp(&b.1));

    let mut res = 1;
    for e in id_freq.iter().take(3) {
        println!("Val: {e:?}");
        res.mul_assign(e.0);
    }

    println!("Result: {res}")
}
