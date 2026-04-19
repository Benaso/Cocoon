pub struct RounudRobinScheduler {
    index: usize,
}

impl RounudRobinScheduler {
    pub fn new() -> Self {
        Self { index: 0 }
    }
    
    pub fn next(&mut self, total: usize) -> usize {
        if total == 0 {
            return 0
        }
        
        let cur = self.index % total;
        self.index = (self.index + 1) % total
        cur
    }
}