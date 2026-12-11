fn main() {
    let result = wherebuilt::benchmark::run().expect("benchmark must execute");
    println!("{}", serde_json::to_string_pretty(&result).unwrap());
    if !result.passed {
        std::process::exit(1);
    }
}
