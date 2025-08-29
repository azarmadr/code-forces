use std::io;

fn proc_in() -> io::Result<()> {
    let mut buffer = String::new();

    // read a line into buffer
    io::stdin().read_line(&mut buffer)?;

    let tests: usize = buffer.trim().parse().unwrap();
    for _ in 0..tests {
        buffer.clear();
        io::stdin().read_line(&mut buffer)?;
        let k: usize = buffer.split_whitespace().skip(1).next().unwrap().parse().unwrap();
        let mut parse_vec = || -> io::Result<Vec<usize>> {
        buffer.clear();
        io::stdin().read_line(&mut buffer)?;
        let mut ret: Vec<_> = buffer.split_whitespace()
            .map(|x| x.parse().unwrap())
            .map(|x: usize| {
                let x = x % k;
                if x < (k + 1) / 2 {
                    return x
                }
                x.abs_diff(k)
            })
            .collect();
        ret.sort();
        Ok(ret)
        };
        let s = parse_vec()?;
        let t = parse_vec()?;
        println!("{}", if s == t {"YES"} else {"NO"});
    }
    Ok(())
}

fn main() -> io::Result<()> {
    proc_in()?;
    Ok(())
}
