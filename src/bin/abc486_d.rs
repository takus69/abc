use proconio::input;

fn main() {
    input! {
        n: usize,
        lp: [(usize, usize); n],
    }
    let mut dp: Vec<Vec<usize>> = vec![vec![usize::MAX; n+1]; n+1];
    dp[0][1] = 0;
    for i in 0..(n-1) {
        let (l, p) = lp[i];
        for j in 0..n {
            dp[i+1][j] = dp[i][j];
        }
        for j in l..n {
            if dp[i][j] == usize::MAX { continue; }
            dp[i+1][j+1] = dp[i+1][j+1].min(dp[i][j] + p);
        }
    }

    let (l, p) = lp[n-1];
    if l > n || dp[n-1][l] == usize::MAX {
        println!("-1");
    } else {
        println!("{}", dp[n-1][l]+p);
    }
}