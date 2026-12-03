pub fn run_step(data: Vec<Vec<bool>>) {
    let mut counter = 0;

    for (y, row) in data.iter().enumerate() {
        for (x, col) in row.iter().enumerate() {
            if !col {
                continue;
            }
            for (y_dist, row) in data[y..].iter().enumerate() {
                for (x_dist, val) in row[x..].iter().enumerate() {
                    if !*val || (x_dist == 0) {
                        continue;
                    }

                    if y + x_dist >= data.len()
                        || y_dist > x
                        || y + x_dist + y_dist >= data[0].len()
                        || x + x_dist - y_dist >= data[0].len()
                    {
                        continue;
                    }
                    if data[y + x_dist][x - y_dist]
                        && data[y + x_dist + y_dist][x + x_dist - y_dist]
                    {
                        counter += 1;
                    }
                }
            }
        }
    }

    println!("Number of squares: {}", counter);
}
