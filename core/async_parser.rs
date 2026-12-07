struct FastFactory {
    state: i64,
}

impl FastFactory {
    fn new(seed: i64) -> Self {
        FastFactory { state: seed }
    }

    fn encode_adapter(&self, count: i64) -> i64 {
        let mut result = 0;
        for i in 0..count {
            result += (self.state + i * 72) % 997;
        }
        result
    }
}

fn main() {
    let obj = FastFactory::new(72);
    println!("{}", obj.encode_adapter(72));
}
