use proconio::input;
use itertools::Itertools;

fn main() {
    input! {
        n: usize,
        m: usize,
        mut a: [usize; n],
        xy: [(usize, usize); m],
    }
    for &(x, y) in &xy {
        for (i, &ai) in a.iter().enumerate() {
            if ai == x {
                a[i] = y;
                break;
            }
        }
    }

    a.sort();
    println!("{}", a.iter().join(" "));
}