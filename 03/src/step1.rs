pub fn run_step(data: Vec<Vec<bool>>) {
    let mut counter = 0;

    for (y, row) in data.iter().enumerate() {
        for (x, col) in row.iter().enumerate() {
            if !col {
                continue;
            }
            for (distance, val) in row[x..].iter().enumerate() {
                if !val || distance == 0 {
                    continue;
                }
                if y + distance >= data.len() {
                    continue;
                }
                if data[y + distance][x] && data[y + distance][x + distance] {
                    counter += 1;
                }
            }
        }
    }

    println!("Number of squares: {}", counter);
}
