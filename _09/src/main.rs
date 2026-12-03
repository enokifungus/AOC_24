use std::io::{stdin,Read};

fn part1(sc:&[u8], mut fi:usize, mut fx:usize, mut ck:i64) -> i64 {
    let mut gi = 1;
    let mut gx = sc[0] as usize;
    let mut gq = sc[gi];
    let mut fq = sc[fi];
    while gi < fi {
        if gq == 0 {
            gx += sc[gi + 1] as usize;
            gi += 2;
            gq = sc[gi];
        } else if fq == 0 {
            fi -= 2;
            fx -= sc[fi + 1] as usize;
            fq = sc[fi];
        } else {
            fx -= 1;
            ck -= (fi/2) as i64 * (fx - gx) as i64;
            gx += 1;
            gq -= 1;
            fq -= 1;
        }
    }
    ck
}

fn part2(sc:&mut Vec<u8>, mut fi:usize, mut fx:usize, mut ck:i64) -> i64 {
    for i in (0..=fi).step_by(2) { sc[i] *= 11; }
    fx -= (sc[fi]/10) as usize;
    while fi > 0 {
        let mut gi = 1;
        let mut gx = (sc[0]/10) as usize;
        let su = loop {
            if gi > fi {
                break false;
            }
            if sc[gi] >= sc[fi]%10 {
                break true;
            }
            gx += (sc[gi] + sc[gi + 1]/10) as usize;
            gi += 2;
        };
        if su {
            ck -= (fi/2) as i64 * (sc[fi]%10) as i64 * (fx - gx) as i64;
            sc[gi - 1] += sc[fi]%10*10;
            sc[gi] -= sc[fi]%10;
        }
        fi -= 2;
        fx -= (sc[fi]/10 + sc[fi + 1]) as usize;
    }
    ck
}

fn solve<I>(sc:I) -> (i64,i64)
    where
        I: Iterator<Item = u8>,
{
    let mut sc:Vec<u8> = sc.map(|b| b - b'0').collect();
    let fi = (sc.len() - 1) & !1;
    let mut fx = 0;
    let mut ck:i64 = 0;
    for i in 0..=fi {
        if i&1 == 0 {
            for _ in 0..sc[i] {
                ck += (i/2) as i64 * fx as i64;
                fx += 1;
            }
        } else {
            fx += sc[i] as usize;
        }
    }
    let n1 = part1(&sc,fi,fx,ck);
    let n2 = part2(&mut sc,fi,fx,ck);
    (n1,n2)
}

fn main() {
    let sc = stdin().lock().bytes().map(Result::unwrap);
    let (n1,n2) = solve(sc);
    println!("PART1: {n1}");
    println!("PART2: {n2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn _1() {
        let sc = b"2333133121414131402".iter().copied();
        let (n1,n2) = solve(sc);
        assert_eq!(n1,1928);
        assert_eq!(n2,2858);
    }
}
