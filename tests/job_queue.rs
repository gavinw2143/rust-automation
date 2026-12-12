use dispatch::JobQueue;

#[derive(Debug, PartialEq, Eq)]
struct Job {
    id: u32,
}

struct OpaqueJob;

fn assert_state<T>(queue: &JobQueue<T>, expected_len: usize, expected_capacity: usize) {
    assert_eq!(queue.len(), expected_len);
    assert_eq!(queue.capacity(), expected_capacity);
    assert_eq!(queue.is_empty(), expected_len == 0);
    assert!(queue.len() <= queue.capacity());
}

#[test]
fn test_construction() {
    let queue = JobQueue::<i32>::new(3);
    assert_state(&queue, 0, 3);
}

#[test]
fn test_enqueue_accept() {
    let mut queue = JobQueue::<Job>::new(3);
    assert_state(&queue, 0, 3);
    let job = Job { id: 21 };
    assert_eq!(queue.enqueue(job), Ok(()));
    assert_state(&queue, 1, 3);
    assert_eq!(queue.dequeue(), Some(Job { id: 21 }));
    assert_state(&queue, 0, 3);
}

#[test]
fn test_enqueue_reject() {
    let mut queue = JobQueue::<Job>::new(1);
    assert_state(&queue, 0, 1);
    assert_eq!(queue.enqueue(Job { id: 21 }), Ok(()));
    assert_state(&queue, 1, 1);
    let job = Job { id: 22 };
    assert_eq!(queue.enqueue(job), Err(Job { id: 22 }));
    assert_state(&queue, 1, 1);
    assert_eq!(queue.dequeue(), Some(Job { id: 21 }));
    assert_state(&queue, 0, 1);
    assert_eq!(queue.dequeue(), None);
    assert_state(&queue, 0, 1);
}

#[test]
fn test_dequeue_accept() {
    let mut queue = JobQueue::<Job>::new(3);
    assert_state(&queue, 0, 3);
    assert_eq!(queue.enqueue(Job { id: 21 }), Ok(()));
    assert_state(&queue, 1, 3);
    assert_eq!(queue.enqueue(Job { id: 22 }), Ok(()));
    assert_state(&queue, 2, 3);
    assert_eq!(queue.enqueue(Job { id: 23 }), Ok(()));
    assert_state(&queue, 3, 3);
    assert_eq!(queue.dequeue(), Some(Job { id: 21 }));
    assert_state(&queue, 2, 3);
    assert_eq!(queue.dequeue(), Some(Job { id: 22 }));
    assert_state(&queue, 1, 3);
    assert_eq!(queue.dequeue(), Some(Job { id: 23 }));
    assert_state(&queue, 0, 3);
}

#[test]
fn test_dequeue_reject() {
    let mut queue = JobQueue::<Job>::new(3);
    assert_state(&queue, 0, 3);
    assert_eq!(queue.enqueue(Job { id: 21 }), Ok(()));
    assert_state(&queue, 1, 3);
    assert_eq!(queue.enqueue(Job { id: 22 }), Ok(()));
    assert_state(&queue, 2, 3);
    assert_eq!(queue.enqueue(Job { id: 23 }), Ok(()));
    assert_state(&queue, 3, 3);
    assert_eq!(queue.dequeue(), Some(Job { id: 21 }));
    assert_state(&queue, 2, 3);
    assert_eq!(queue.dequeue(), Some(Job { id: 22 }));
    assert_state(&queue, 1, 3);
    assert_eq!(queue.dequeue(), Some(Job { id: 23 }));
    assert_state(&queue, 0, 3);
    assert_eq!(queue.dequeue(), None);
    assert_state(&queue, 0, 3);
}

#[test]
fn test_new_zero_capacity() {
    let mut queue = JobQueue::<Job>::new(0);
    assert_state(&queue, 0, 0);
    let job = Job { id: 21 };
    assert_eq!(queue.enqueue(job), Err(Job { id: 21 }));
    assert_state(&queue, 0, 0);
}

#[test]
fn test_capacity_reuse() {
    let mut queue = JobQueue::<Job>::new(1);
    assert_state(&queue, 0, 1);
    assert_eq!(queue.enqueue(Job { id: 21 }), Ok(()));
    assert_state(&queue, 1, 1);
    assert_eq!(queue.enqueue(Job { id: 22 }), Err(Job { id: 22 }));
    assert_state(&queue, 1, 1);
    assert_eq!(queue.dequeue(), Some(Job { id: 21 }));
    assert_state(&queue, 0, 1);
    assert_eq!(queue.enqueue(Job { id: 22 }), Ok(()));
    assert_state(&queue, 1, 1);
    assert_eq!(queue.dequeue(), Some(Job { id: 22 }));
    assert_state(&queue, 0, 1);
}

#[test]
fn test_unconstrained_job_type() {
    let mut queue = JobQueue::<OpaqueJob>::new(1);
    assert!(queue.enqueue(OpaqueJob {}).is_ok());
    assert!(queue.enqueue(OpaqueJob {}).is_err());
    assert!(queue.dequeue().is_some());
}
