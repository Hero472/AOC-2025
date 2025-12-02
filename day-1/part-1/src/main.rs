use std::{fs::File, io::{self, BufRead}, path::Path};

fn main() {
    let lines = read_file(r"../input.txt");


    let mut circle = 50;
    let mut n = 0;

    for line in lines {
        let (letter, number) = line.split_at(1);

        if letter == "R" {
            circle = circle_sum(circle, number.parse::<i16>().unwrap())
        } else {
            circle = circle_sum(circle, -number.parse::<i16>().unwrap())
        }
        if circle == 0 {
            n += 1;
        }
    }

    println!("{}", n);
}

fn circle_sum(circle: i16, change: i16) -> i16 {
    (circle + change).rem_euclid(100)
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