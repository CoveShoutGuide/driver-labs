struct HybridFactory {
    state: i64,
}

impl HybridFactory {
    fn new(seed: i64) -> Self {
        HybridFactory { state: seed }
    }

    fn build_collector(&self, count: i64) -> i64 {
        let mut value = 0;
        for i in 0..count {
            value += (self.state + i * 37) % 997;
        }
        value
    }
}

fn main() {
    let obj = HybridFactory::new(37);
    println!("{}", obj.build_collector(37));
}
