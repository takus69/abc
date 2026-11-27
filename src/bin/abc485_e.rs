use proconio::input;
use std::collections::VecDeque;

fn main() {
    input! {
        n:usize,
        m:usize,
        uvc: [(usize, usize, usize); m],
    }
    let mut graph: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n+1];
    for &(u, v, c) in &uvc {
        graph[u].push((v, c));
    }

    let mut que: VecDeque<(usize, usize, usize)> = VecDeque::new();
    let mut visited: Vec<Vec<usize>> = vec![Vec::new(); n+1];
    que.push_back((1, 0, 0));

    while let Some((u, c, cnt)) = que.pop_front() {
        for &(v, c2) in graph[u].iter() {
            // println!("u: {}, c: {} => v: {}, c2: {}, cnt: {}", u, c, v, c2, cnt);
            if c == c2 { continue; }
            if v == n {
                println!("{}", cnt+1);
                return;
            }
            if visited[v].len() > 1 || visited[v].contains(&c2) { continue; }
            que.push_back((v, c2, cnt+1));
            visited[v].push(c2);
        }
    }
    println!("-1");
}