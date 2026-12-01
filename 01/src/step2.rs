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

    let mut most_rare = (0, u32::MAX);
    let mut second_most_rare = (0, u32::MAX);
    let mut third_most_rare = (0, u32::MAX);

    for (number, count) in collection {
        if count < most_rare.1 {
            third_most_rare = second_most_rare;
            second_most_rare = most_rare;
            most_rare = (number, count);
        } else if count < second_most_rare.1 {
            third_most_rare = second_most_rare;
            second_most_rare = (number, count);
        } else if count < third_most_rare.1 {
            third_most_rare = (number, count);
        }
    }

    println!(
        "Most rare values: {}, {}, {}",
        most_rare.0, second_most_rare.0, third_most_rare.0
    );
    println!(
        "Total value: {}",
        most_rare.0 * second_most_rare.0 * third_most_rare.0
    );
}
