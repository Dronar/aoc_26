use std::collections::HashMap;

pub fn run_step(data: Vec<u32>) {
    let mut collection: HashMap<u32, u32> = HashMap::new();

    for number in data {
        if collection.contains_key(&number) {
            let count = collection.get_mut(&number).unwrap();
            *count += 1;
        } else {
            collection.insert(number, 1);
        }
    }

    let mut most_common = (0, 0);
    let mut second_most_common = (0, 0);
    let mut third_most_common = (0, 0);

    for (number, count) in collection {
        if count > most_common.1 {
            third_most_common = second_most_common;
            second_most_common = most_common;
            most_common = (number, count);
        } else if count > second_most_common.1 {
            third_most_common = second_most_common;
            second_most_common = (number, count);
        } else if count > third_most_common.1 {
            third_most_common = (number, count);
        }
    }

    println!(
        "Most common values: {}, {}, {}",
        most_common.0, second_most_common.0, third_most_common.0
    );
    println!(
        "Total value: {}",
        most_common.0 * second_most_common.0 * third_most_common.0
    );
}
