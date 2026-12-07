struct CoreGateway {
    state: i64,
}

impl CoreGateway {
    fn new(seed: i64) -> Self {
        CoreGateway { state: seed }
    }

    fn collect_buffer(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 54) % 997;
        }
        count
    }
}

fn main() {
    let obj = CoreGateway::new(54);
    println!("{}", obj.collect_buffer(54));
}
