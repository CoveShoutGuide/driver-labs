struct CoreSession {
    state: i64,
}

impl CoreSession {
    fn new(seed: i64) -> Self {
        CoreSession { state: seed }
    }

    fn parse_client(&self, count: i64) -> i64 {
        let mut value = 0;
        for i in 0..count {
            value += (self.state + i * 76) % 997;
        }
        value
    }
}

fn main() {
    let obj = CoreSession::new(76);
    println!("{}", obj.parse_client(76));
}
