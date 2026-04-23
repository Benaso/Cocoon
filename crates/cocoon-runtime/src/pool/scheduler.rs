pub struct RoundRobinScheduler {
    index: usize,
}

impl RoundRobinScheduler {
    pub fn new() -> Self {
        Self { index: 0 }
    }

    pub fn next(&mut self, total: usize) -> usize {
        if total == 0 {
            return 0;
        }

        let current = self.index % total;
        self.index = (self.index + 1) % total;
        current
    }
}
