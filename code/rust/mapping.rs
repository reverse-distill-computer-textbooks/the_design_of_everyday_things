use std::collections::{HashSet,VecDeque};
type Cell=(i32,i32);
const KEYS:[Cell;4]=[(-1,0),(1,0),(0,-1),(0,1)];
fn next_cell((x,y):Cell,(dx,dy):Cell,w:i32,h:i32)->Cell {
    let (nx,ny)=(x+dx,y+dy);
    if (0..w).contains(&nx) && (0..h).contains(&ny) {(nx,ny)} else {(x,y)}
}
fn steps(a:Cell,b:Cell,w:i32,h:i32)->u32 {
    let mut work=VecDeque::from([(a,0)]);
    let mut seen=HashSet::from([a]);
    while let Some((c,n))=work.pop_front() {
        if c==b { return n; }
        for key in KEYS {
            let nxt=next_cell(c,key,w,h);
            if seen.insert(nxt) { work.push_back((nxt,n+1)); }
        }
    }
    panic!("target outside the layout");
}
fn main() {
    let (mut pairs,mut layouts)=(0,0);
    for (w,h) in [(4,1),(2,2),(1,4)] {
        let cells:Vec<Cell>=(0..h).flat_map(|y|(0..w).map(move |x|(x,y))).collect();
        for &a in &cells {
            for &b in &cells {
                assert_eq!(steps(a,b,w,h),a.0.abs_diff(b.0)+a.1.abs_diff(b.1));
                pairs+=1;
            }
        }
        let mut scores=vec![];
        for &a in &cells { for &b in &cells { for &c in &cells { for &d in &cells {
            let pos=[a,b,c,d]; // zoom-in, zoom-out, reset, fit
            if pos.iter().collect::<HashSet<_>>().len()!=4 { continue; }
            let score:u32=[(0,1,6),(2,3,3),(3,0,1)].into_iter()
                .map(|(a,b,weight)|weight*steps(pos[a],pos[b],w,h)).sum();
            scores.push(score);
            layouts+=1;
        } } } }
        let best=*scores.iter().min().unwrap();
        assert_eq!(best,10);
        println!("{w}x{h}: weighted effort from {best} to {}",scores.iter().max().unwrap());
    }
    assert_eq!(next_cell((3,0),(1,0),4,1),(3,0));
    println!("{pairs} shortest-path comparisons and {layouts} label assignments verified");
}
