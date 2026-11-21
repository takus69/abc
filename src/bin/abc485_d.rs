use proconio::{input, marker::Chars};

fn main() {
    input! {
        n: usize,
        s: Chars,
    }
    let mut cnt_a = 0;
    let mut cnt_b = 0;
    let mut cnt_c = 0;
    let mut l = usize::MAX;
    for i in 0..n {
        match s[i] {
            'A' => { cnt_a +=1; },
            'B' => { cnt_b +=1; },
            'C' => { cnt_c +=1; },
            _ => { },
        }
        if cnt_a*cnt_b*cnt_c > 0 {
            l = i;
            break;
        }
    }

    let mut cnt_a = 0;
    let mut cnt_b = 0;
    let mut cnt_c = 0;
    let mut r = 0;
    for i in (0..n).rev() {
        match s[i] {
            'A' => { cnt_a +=1; },
            'B' => { cnt_b +=1; },
            'C' => { cnt_c +=1; },
            _ => { },
        }
        if cnt_a*cnt_b*cnt_c > 0 {
            r = i;
            break;
        }
    }
    // println!("l:{},r:{}",l,r);

    if l > r {
        println!("0");
        return;
    }

    let mut ans = 0;
    let mut cnt_a = 0;
    let mut cnt_b = 0;
    let mut cnt_c = 0;
    let mut pre_i = l+1;
    for i in (l+1)..r {
        match s[i] {
            'A' => { cnt_a +=1; },
            'B' => { cnt_b +=1; },
            'C' => { cnt_c +=1; },
            _ => { },
        }
        // println!("i: {}, cnt: ({}, {}, {})", i, cnt_a, cnt_b, cnt_c);

        while cnt_a*cnt_b*cnt_c > 0 {
            // println!("add ans: {}, r: {}, i:{}, cnt: ({}, {}, {})", ans, r, i, cnt_a, cnt_b, cnt_c);
            ans += r-i;
            match s[pre_i] {
                'A' => { cnt_a -=1; },
                'B' => { cnt_b -=1; },
                'C' => { cnt_c -=1; },
                _ => { },
            }
            pre_i += 1;
        }
    }

    println!("{}", ans);
}
