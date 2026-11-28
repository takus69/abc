use proconio::{input, marker::Chars};

fn main() {
    input! {
        n: usize,
        k: usize,
        s: Chars,
    }
    let mut on: Vec<bool> = vec![false; n];
    let mut ans = 0;
    for i in 0..n {
        if s[i] == '.' || on[i] { continue; }
        ans += 1;
        let mut j = i;
        while s[j] == 'o' {
            on[j] = true;
            j += k;
            if j >= n { break; }
        }
    }

    println!("{}", ans);
}