//mod step1;
mod step2;

fn main() {
    let data = get_input();
    //step1::run_step(data);
    step2::run_step(data);
}

fn get_input() -> Vec<u32> {
    let input = include_str!("input.txt");
    input
        .lines()
        .map(|line| line.parse::<u32>().unwrap())
        .collect()
}
