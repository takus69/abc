use proconio::input;
use itertools::Itertools;

fn main() {
    input! {
        n: usize,
        c: [usize; n],
    }

    let mut ans: Vec<usize> = vec![usize::MAX; n];
    let mut flg = false;
    let mut pre_i = 0;
    let mut pre_c = c[pre_i];
    for i in 0..n {
        // println!("1 pre_c: {}, pre_i: {}, c: {}, i: {}", pre_c, pre_i, c[i], i);
        if pre_c != c[i] {
            ans[i] = ans[i].min(1);
            pre_c = c[i];
            pre_i = i-1;
            flg = true;
        } else if flg {
            ans[i] = ans[i].min(i-pre_i);
        }
    }

    let mut flg = false;
    let mut pre_i = n-1;
    let mut pre_c = c[pre_i];
    for i in (0..n).rev() {
        // println!("2 pre_c: {}, pre_i: {}, c: {}, i: {}", pre_c, pre_i, c[i], i);
        if pre_c != c[i] {
            ans[i] = ans[i].min(1);
            pre_c = c[i];
            pre_i = i+1;
            flg = true;
        } else if flg {
            ans[i] = ans[i].min(pre_i-i);
        }
    }
    println!("{}", ans.iter().join(" "));
}