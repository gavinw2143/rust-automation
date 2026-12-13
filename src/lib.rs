use std::collections::VecDeque;

pub struct JobQueue<T> {
    jobs: VecDeque<T>,
    capacity: usize,
}

impl<T> JobQueue<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            jobs: VecDeque::new(),
            capacity,
        }
    }

    pub fn enqueue(&mut self, job: T) -> Result<(), T> {
        if self.jobs.len() == self.capacity {
            return Err(job);
        }
        self.jobs.push_back(job);
        Ok(())
    }

    pub fn dequeue(&mut self) -> Option<T> {
        self.jobs.pop_front()
    }

    pub fn len(&self) -> usize {
        self.jobs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.jobs.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }
}
