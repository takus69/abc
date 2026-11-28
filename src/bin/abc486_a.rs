use proconio::{input, marker::Chars};
use itertools::Itertools;

fn main() {
    input! {
        n: usize,
        s: Chars,
    }
    let mut ans: Vec<&str> = Vec::new();
    for &si in &s {
        let tmp = match si {
            'A' => { "Alpha" },
            'B' => { "Bravo" },
            'C' => { "Charlie" },
            _ => { "" },
        };
        ans.push(tmp);
    }

    println!("{}", ans.iter().join(" "));
}