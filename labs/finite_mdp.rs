fn row(s: usize, a: usize, p: i64) -> [i64;2] {
    if s==a {[p,4-p]} else {[4-p,p]}
}
fn reward(s:usize,a:usize,c:i64)->i64 {3*s as i64-c*a as i64}
fn solve(h:u32,p:i64,c:i64)->[i64;2] {
    let mut v=[0,0];
    for t in 0..h {
        v=std::array::from_fn(|s| (0..2).map(|a| {
            let [w,z]=row(s,a,p);
            reward(s,a,c)*4_i64.pow(t+1)+w*v[0]+z*v[1]
        }).max().unwrap());
    }
    v
}
fn walk(k:usize,s:usize,t:u32,p:i64,c:i64)->i64 {
    if t==0 {return 0;}
    let a=(k>>(2*(t-1) as usize+s))&1;
    let [w,z]=row(s,a,p);
    reward(s,a,c)*4_i64.pow(t)+w*walk(k,0,t-1,p,c)+z*walk(k,1,t-1,p,c)
}
fn main() {
    if std::env::args().any(|a| a=="--test") {
        let mut count=0;
        for h in 0..5 { for p in 0..5 { for c in -2..4 {
            for (s,v) in solve(h,p,c).into_iter().enumerate() {
                assert_eq!(v,(0..(1_usize<<(2*h))).map(|k|walk(k,s,h,p,c)).max().unwrap());
                count+=1;
            }
        }}}
        println!("{count} exact comparisons passed");
    } else {
        let [x,y]=solve(3,3,1);
        println!("scaled values: {x} {y} denominator: 64");
    }
}
