//! How long it takes to read and check the content: cargo run --release -p knell-sim --example load
fn main() {
    for _ in 0..5 {
        let t = std::time::Instant::now();
        let c = knell_sim::Content::game().expect("the content");
        println!("{} areas in {} ms", c.areas.len(), t.elapsed().as_millis());
    }
}
