use proconio::input;

fn main() {
    input! {
        h: usize,
        w: usize,
        n: usize,
        q: usize,
        mut rc: [(usize, usize); n],
    }
    let mut row_cnt: Vec<(usize, usize)> = vec![(0, 0)];  // (r, cnt)
    rc.sort();
    for &(r, _) in &rc {
        let i = row_cnt.len()-1;
        let (pre, cnt) = row_cnt[i];
        if pre == r {
            row_cnt[i].1 += 1;
        } else {
            row_cnt.push((r, cnt+1));
        }
    }

    let mut col_cnt: Vec<(usize, usize)> = vec![(0, 0)];  // (c, cnt)
    rc.sort_by(|a, b| a.1.cmp(&b.1));
    for &(_, c) in &rc {
        let i = col_cnt.len()-1;
        let (pre, cnt) = col_cnt[i];
        if pre == c {
            col_cnt[i].1 += 1;
        } else {
            col_cnt.push((c, cnt+1));
        }
    }
    // println!("row_cnt: {:?}", row_cnt);
    // println!("col_cnt: {:?}", col_cnt);

    for _ in 0..q {
        input! {
            k: usize,
        }
        let ans = if k == 1 {
            input! {
                u: usize,
                d: usize,
            }
            let di = row_cnt.partition_point(|x| x.0 <= d);
            let ui = row_cnt.partition_point(|x| x.0 < u);
            row_cnt[di-1].1 - row_cnt[ui-1].1
        } else {
            input! {
                l: usize,
                r: usize,
            }
            let ri = col_cnt.partition_point(|x| x.0 <= r);
            let li = col_cnt.partition_point(|x| x.0 < l);
            col_cnt[ri-1].1 - col_cnt[li-1].1
        };

        println!("{}", ans);
    }

}