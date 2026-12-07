struct SharedCollector {
    state: i64,
}

impl SharedCollector {
    fn new(seed: i64) -> Self {
        SharedCollector { state: seed }
    }

    fn compute_handler(&self, count: i64) -> i64 {
        let mut acc = 0;
        for i in 0..count {
            acc += (self.state + i * 28) % 997;
        }
        acc
    }
}

fn main() {
    let obj = SharedCollector::new(28);
    println!("{}", obj.compute_handler(28));
}
