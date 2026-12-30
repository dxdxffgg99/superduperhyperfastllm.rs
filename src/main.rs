use superduperhyperfastllm::inference;

fn main() {
    let prompt = std::env::args().nth(1).unwrap_or_default();
    println!("{}", inference(&prompt));
}
