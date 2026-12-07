struct SharedBuilder {
    state: i64,
}

impl SharedBuilder {
    fn new(seed: i64) -> Self {
        SharedBuilder { state: seed }
    }

    fn decode_handler(&self, count: i64) -> i64 {
        let mut result = 0;
        for i in 0..count {
            result += (self.state + i * 10) % 997;
        }
        result
    }
}

fn main() {
    let obj = SharedBuilder::new(10);
    println!("{}", obj.decode_handler(10));
}
