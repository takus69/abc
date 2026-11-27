use proconio::{input, marker::Chars};

fn main() {
    input! {
        s: [Chars; 5],
    }
    let mut ans = 5;
    for i in 0..5 {
        let mut tmp = 0;
        for j in 0..5 {
            if s[i][j] == 'o' {
                tmp += 1;
            }
        }
        ans = ans.min(5-tmp);
    }

    for j in 0..5 {
        let mut tmp = 0;
        for i in 0..5 {
            if s[i][j] == 'o' {
                tmp += 1;
            }
        }
        ans = ans.min(5-tmp);
    }

    let mut tmp = 0;
    let mut tmp2 = 0;
    for i in 0..5 {
        if s[i][i] == 'o' {
            tmp += 1;
        }
        if s[4-i][i] == 'o' {
            tmp2 += 1;
        }
    }
    ans = ans.min(5-tmp);
    ans = ans.min(5-tmp2);

    println!("{}", ans);
}