use std::fs::File;
use std::io::{self, BufRead, BufReader};
fn main() -> io::Result<()> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);

    let mut forest: Vec<Vec<char>> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        forest.push(line.chars().collect());
    }
    let p1 = part1(&forest);

    println!("{p1}");

    let p2 = part2(&forest);

    println!("ans: {p2}");

    Ok(())
}

fn part1(forest: &Vec<Vec<char>>) -> i32 {
    let mut count = 0;
    for i in 0..forest.len() {
        for j in 0..forest[i].len() {
            if forest[i][j] == '#' {
                for k in j + 1..forest[i].len() {
                    if forest[i][k] == '#' {
                        let dist = k - j;
                        if i + dist >= forest.len() {
                            break;
                        }
                        if forest[i + dist][j] == '#' && forest[i + dist][k] == '#' {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    count
}

fn part2(forest: &Vec<Vec<char>>) -> i64 {
    let mut count = 0;
    for i in 0..forest.len() {
        for j in 0..forest[i].len() {
            if forest[i][j] == '#' {
                for k in j + 1..forest[i].len() {
                    for d in i..forest[i].len() {
                        if forest[d][k] == '#' {
                            let disth = k - j;
                            let distv = d - i;
                            if d + disth >= forest.len() {
                                break;
                            }
                            if k < distv {
                                break;
                            }

                            if j < distv {
                                break;
                            }
                            if i + disth >= forest.len() {
                                break;
                            }
                            if forest[d + disth][k - distv] == '#'
                                && forest[i + disth][j-distv] == '#'
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    count
}
