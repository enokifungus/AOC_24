use std::collections::{HashSet,HashMap};
use std::io::stdin;

fn solve<I: Iterator<Item=String>>(sc: I) -> (usize,usize) {
    let mut wd = 0;
    let mut ht = 0;
    let mut at = HashMap::new();
    for i in sc {
        wd = i.len() as i32;
        for (j,b) in i.bytes().enumerate() {
            if b != b'.' {
                at.entry(b).or_insert_with(Vec::new).push((ht as i32,j as i32));
            }
        }
        ht += 1;
    }
    let mut p1 = HashSet::new();
    let mut p2 = HashSet::new();
    for v in at.values() {
        for ((r1,c1),(r2,c2)) in (1..v.len()).flat_map(|j| (0..j).map(move |i| (v[i],v[j]))) {
            let (dr,dc) = (r1 - r2,c1 - c2);
            let (mut r,mut c) = (r1,c1);
            let mut b = true;
            loop {
                (r,c) = (r + dr,c + dc);
                if !(0 <= r && r < ht && 0 <= c && c < wd) {
                    break;
                }
                if b {
                    p1.insert((r,c));
                    b = false;
                }
                p2.insert((r,c));
            }
            p2.insert((r1,c1));
            p2.insert((r2,c2));
            let (dr,dc) = (-dr,-dc);
            (r,c) = (r2,c2);
            b = true;
            loop {
                (r,c) = (r + dr,c + dc);
                if !(0 <= r && r < ht && 0 <= c && c < wd) {
                    break;
                }
                if b {
                    p1.insert((r,c));
                    b = false;
                }
                p2.insert((r,c));
            }
        }
    }
    let n1 = p1.len();
    let n2 = p2.len();
    (n1,n2)
}

fn main() {
    let sc = stdin().lines().map(Result::unwrap);
    let (n1,n2) = solve(sc);
    println!("{n1} {n2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA:&str = "............
........0...
.....0......
.......0....
....0.......
......A.....
............
............
........A...
.........A..
............
............";

    #[test]
    fn _1() {
        let sc = DATA.lines().map(str::to_string);
        let (n1,n2) = solve(sc);
        assert_eq!(n1,14);
        assert_eq!(n2,34);
    }
}
