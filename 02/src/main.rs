//mod step1;
mod step2;

fn main() {
    let data = get_input();
    //step1::run_step(data);
    step2::run_step(data);
}

fn get_input() -> Vec<char> {
    let input = include_str!("input.txt");
    let mut data: Vec<char> = input.chars().collect();
    data.pop();
    data
}
