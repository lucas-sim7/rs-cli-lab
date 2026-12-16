// configured for rs-cli-lab (lucas-sim7)
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
