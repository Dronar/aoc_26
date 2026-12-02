pub fn run_step(data: Vec<char>) {
    let values: Vec<u32> = data
        .iter()
        .map(|c| match c {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => 0,
        })
        .collect();

    let mut steps = 0;
    let mut latest = 1;

    for value in values {
        if value > latest {
            steps += value - latest;
        } else {
            steps += value + 6 - latest;
        }
        latest = value;
    }

    println!("Steps: {}", steps);
}
