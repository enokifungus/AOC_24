use std::collections::HashMap;

fn solve(sc:&str) -> (u64,u64) {
    let sc:Vec<_> = sc.split(' ').map(|s| s.parse().unwrap()).collect();
    let mut sv:HashMap<(u8,u64),u64> = HashMap::new();
    let mut eval = |bk| {
        let mut ev:Vec<_> = sc.iter().map(|x| (bk,*x)).collect();
        while let Some((t,s)) = ev.pop() {
            if t == 0 {
                sv.insert((t,s),1);
                continue;
            }
            if sv.contains_key(&(t,s)) {
                continue;
            }
            if s == 0 {
                if let Some(&v) = sv.get(&(t - 1,1)) {
                    sv.insert((t,s),v);
                    continue;
                }
                ev.push((t,s));
                ev.push((t - 1,1));
            } else if s.ilog10() & 1 != 0 {
                let d = 10u64.pow((s.ilog10() + 1) / 2);
                if let Some(&v) = sv.get(&(t - 1,s / d)) {
                    if let Some(&w) = sv.get(&(t - 1,s % d)) {
                        sv.insert((t,s),v + w);
                        continue;
                    }
                }
                ev.push((t,s));
                ev.push((t - 1,s / d));
                ev.push((t - 1,s % d));
            } else {
                if let Some(&v) = sv.get(&(t - 1,2024 * s)) {
                    sv.insert((t,s),v);
                    continue;
                }
                ev.push((t,s));
                ev.push((t - 1,2024 * s));
            }
        }
        sc.iter().map(|x| sv[&(bk,*x)]).sum::<u64>()
    };
    let n1 = eval(25);
    let n2 = eval(75);
    (n1,n2)
}

fn main() {
    let (n1,n2) = solve("1950139 0 3 837 6116 18472 228700 45");
    println!("PART1: {n1}");
    println!("PART2: {n2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn _1() {
        let (n1,_) = solve("125 17");
        assert_eq!(n1,55312);
    }
}
