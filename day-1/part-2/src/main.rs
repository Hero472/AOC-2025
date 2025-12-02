use std::{fs::File, io::{self, BufRead}, path::Path};


fn main() -> io::Result<()> {
    let lines = read_file(r"../input.txt");

    let mut pos: i32 = 50;
    let mut total_zero_hits: i32 = 0;
    let size: i32 = 100;

    for line in lines {
        if line.trim().is_empty() { continue; }
        let (dir, num_str) = line.split_at(1);
        let amount: i32 = num_str.trim().parse().expect("bad number");

        // L means move left (decrease), R means right (increase)
        let change = if dir == "R" { amount } else { -amount };

        // count hits to zero during the rotation (including if the final click lands on 0)
        total_zero_hits += count_zero_hits(pos, change, size);

        // update position
        pos = (pos + change).rem_euclid(size);
    }

    println!("{}", total_zero_hits);
    Ok(())
}

fn count_zero_hits(start: i32, change: i32, size: i32) -> i32 {
    let m = change.abs();
    if m == 0 {
        return 0;
    }

    if change > 0 {
        let mut k0 = (size - (start % size)) % size;
        if k0 == 0 { k0 = size; }
        if k0 > m {
            0
        } else {
            1 + ( (m - k0) / size )
        }
    } else {
        let mut k0 = start % size;
        if k0 == 0 { k0 = size; }
        if k0 > m {
            0
        } else {
            1 + ( (m - k0) / size )
        }
    }
}

fn read_file(filename: &str) -> Vec<String> {
    let mut result = vec![];
    if let Ok(lines) = read_lines(filename) {
        for line in lines.flatten() {
            result.push(line);
        }
    }
    result
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}