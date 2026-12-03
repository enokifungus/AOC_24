use std::collections::{HashSet,HashMap};
use std::io::{stdin,read_to_string};

fn find_height(sc:&[&[u8]], h:u8) -> Vec<(i8,i8)> {
    let z:Vec<_> = (0..sc.len())
        .flat_map(|r| (0..sc[r].len()).filter_map(move |c| (sc[r][c] == h).then_some((r as i8,c as i8))))
        .collect();
    z
}

fn main() {
    let sc = "89010123
78121874
87430965
96549874
45678903
32019012
01329801
10456732";
    let sc = read_to_string(stdin()).unwrap();
    let sc:Vec<_> = sc.lines().map(str::as_bytes).collect();
    let mut ts:HashMap<_,_> = find_height(&sc,b'9').into_iter().map(|x| (x,vec![x])).collect();
    for h in (0..9).map(|i| b'8'-i) {
        let xs:HashMap<_,_> = find_height(&sc,h).into_iter()
            .map(|(r,c)| {
                let mut w = HashSet::new();
                for (y,x) in [(-1,0),(0,1),(1,0),(0,-1)] {
                    if let Some(v) = ts.get(&(r+y,c+x)) {
                        w.extend(v.iter());
                    }
                }
                let w:Vec<_> = w.into_iter().collect();
                ((r,c),w)
            })
            .collect();
        ts = xs;
    }
    let n1 = ts.values().map(|v| v.len()).sum::<usize>();
    println!("{n1}");
}
