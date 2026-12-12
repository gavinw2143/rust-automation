The following document specifies a behavioral contract for a generic `JobQueue<T>` in Rust.

When encountering "PRE" or "POST" labels, assume that they specify conditions that must hold, respectively, before and after performing the operation above as specified in the public interface.

# Public Interface 

pub fn new(capacity: usize) -> Self;
- PRE: Caller has the implementation of `JobQueue<T>`, for a specific type `Q`, in scope, such that `<Q as JobQueue>::<T>::new` may be used in a call expression. 
- POST: `<Q as JobQueue>::<T>::new()` returns a value of type `Q`, transferring ownership of that value to a binding defined in caller scope.

pub fn enqueue(&mut self, job: T) -> Result<(), T>;
- PRE: Caller may access a binding of type `Q: JobQueue<T>` and methods defined on it. The queue instance contains internal state corresponding to a queue of type `T` jobs. Type `T` is in scope such that an instance of it may be provided as an argument to `enqueue`.
- POST: If the queue is not at capacity, a job of the type `T` is enqueued in the `Q` variable's internal state, and `Ok(())` is returned. Otherwise, return `Err(T)`. Jobs must appear in this queue with respect to the order their corresponding `enqueue` was called. Internal state should also increment an integer length counter if `enqueue` was called and returned `Ok(())`.

pub fn dequeue(&mut self) -> Option<T>;
- PRE: Similar to enqueue: the queue and job type must exist and be accessible to the caller.
- POST: If the queue is nonempty, the first queued job that has yet to be dequeued is removed from the queue, and an `Option::Some` is returned with the job value as the variant field. If the queue is empty, return `Option::None`. Decrement the internal state's length counter if `dequeue` was called and returned `Some(T)`.

pub fn len(&self) -> usize;
- PRE: The queue and job type must be in the caller's scope. Internal state must contain a length counter as outlined in `enqueue` and `dequeue`. 
- POST: Return the value of the integer length.

pub fn is_empty(&self) -> bool;
- PRE: Internal state must contain the length counter.
- POST: Return true if the length counter compares equal to `0`. Return false otherwise.

pub fn capacity(&self) -> usize;
- PRE: Internal state must have an integer field that binds to the `new` argument `capacity`.
- POST: The capacity field is returned to the caller.


