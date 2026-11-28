use crate::cap::CSpace;

#[derive(Clone)]
pub struct Thread {
    pub id: u64,
    pub cspace: CSpace,
    pub asid: u16,
    pub priority: u8,
}

#[derive(Clone)]
pub struct Scheduler {
    threads: [Option<Thread>; 16],
    count: usize,
    current: usize,
    ticks: u64,
}

impl Scheduler {
    pub const fn new() -> Self {
        Self {
            threads: [const { None }; 16],
            count: 0,
            current: 0,
            ticks: 0,
        }
    }
    pub fn spawn(&mut self, mut thread: Thread) -> Result<(), &'static str> {
        if self.count >= self.threads.len() {
            return Err("scheduler full");
        }
        thread.cspace.populate_bootstrap()?;
        self.threads[self.count] = Some(thread);
        self.count += 1;
        Ok(())
    }
    pub fn tick(&mut self) {
        self.ticks = self.ticks.wrapping_add(1);
        if self.count > 0 {
            self.current = (self.current + 1) % self.count;
        }
    }
    pub fn current(&self) -> Option<&Thread> {
        self.threads.get(self.current)?.as_ref()
    }
    pub fn ticks(&self) -> u64 {
        self.ticks
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}
