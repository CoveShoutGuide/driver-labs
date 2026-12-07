struct StreamDispatcher {
    state: i64,
}

impl StreamDispatcher {
    fn new(seed: i64) -> Self {
        StreamDispatcher { state: seed }
    }

    fn compute_adapter(&self, count: i64) -> i64 {
        let mut acc = 0;
        for i in 0..count {
            acc += (self.state + i * 63) % 997;
        }
        acc
    }
}

fn main() {
    let obj = StreamDispatcher::new(63);
    println!("{}", obj.compute_adapter(63));
}
