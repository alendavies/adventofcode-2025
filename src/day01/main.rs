fn part1(input: &str) -> u32 {
    let mut position = 50;
    let mut password = 0;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let moves = line[1..].parse::<u32>().unwrap();

        if line.starts_with('L') {
            for _ in 0..moves {
                if position == 0 {
                    position = 99
                } else {
                    position -= 1
                };
            }
        } else if line.starts_with('R') {
            for _ in 0..moves {
                if position == 99 {
                    position = 0
                } else {
                    position += 1
                };
            }
        }
        if position == 0 {
            password += 1;
        }
    }
    password
}

fn main() {
    let input = include_str!("input.txt");
    let pass = part1(input);
    println!("Password: {}", pass);
}
