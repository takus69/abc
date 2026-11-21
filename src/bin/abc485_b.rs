use proconio::{input, marker::Chars};

fn main() {
    input! {
        n: usize,
        m: usize,
        s: [Chars; n],
    }
    for i in 0..n {
        let mut flg = true;
        for j in 0..m {
            if s[i][j] == 'o' {
                flg = false;
            }
        }
        if flg {
            println!("Faucet {}", i+1);
            return;
        }
    }

    for j in 0..m {
        let mut flg = true;
        for i in 0..n {
            if s[i][j] == 'o' {
                flg = false;
            }
        }
        if flg {
            println!("Drain {}", j+1);
            return;
        }
    }
}