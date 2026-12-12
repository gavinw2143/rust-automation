use std::marker::PhantomData;

pub struct JobQueue<T> {
    _marker: PhantomData<T>,
}

impl<T> JobQueue<T> {
    pub fn new(_capacity: usize) -> Self {
        todo!()
    }

    pub fn enqueue(&mut self, _job: T) -> Result<(), T> {
        todo!()
    }

    pub fn dequeue(&mut self) -> Option<T> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn capacity(&self) -> usize {
        todo!()
    }
}
