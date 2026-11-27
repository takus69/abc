use proconio::{input, marker::Chars};

fn main() {
    input! {
        s: Chars,
    }
    let mut ans = 0;
    for &si in &s {
        if si == 'o' {
            ans += 1;
        }
    }

    if ans%2 == 1 {
        println!("odd");
    } else {
        println!("even");
    }
}