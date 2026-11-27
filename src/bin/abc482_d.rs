use proconio::input;

fn main() {
    input! {
        n: usize,
        x: [usize; n],
    }
    for k in 0..n {
        let ans = if k == 0 || k == n-1 {
            (x[n-1] - x[0])/2
        } else {
            let ans1= ((x[k]-x[0])/2).max((x[n-1]-x[k-1])/2);
            let ans2= ((x[n-1]-x[k])/2).max((x[k+1]-x[0])/2);
            ans1.min(ans2)
        };
        println!("{}", ans);
    }

}