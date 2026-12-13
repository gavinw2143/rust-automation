# JobQueue Behavioral Specification

## Public Interface

`JobQueue<T>` is a generic, bounded, first-in-first-out (FIFO) queue.

```rust
pub fn new(capacity: usize) -> Self;
pub fn enqueue(&mut self, job: T) -> Result<(), T>;
pub fn dequeue(&mut self) -> Option<T>;
pub fn len(&self) -> usize;
pub fn is_empty(&self) -> bool;
pub fn capacity(&self) -> usize;
```

No additional trait bounds on `T` are required.

## Abstract State Model

The abstract state of a queue is $S = (J, C)$, where:

- $J \in T^*$ is a finite ordered sequence of jobs, ordered from oldest to newest.
- $C \in \mathbb{N}_0$ is the logical capacity of the queue.

Notation:

- $J'$ and $C'$ denote the corresponding state components following an operation.
- $\epsilon$ denotes the empty sequence.
- $|J|$ denotes the length of $J$.
- $\cdot$ denotes sequence concatenation.
- $[x]$ denotes a singleton sequence containing job $x$.

The abstract state model does not prescribe an internal representation.

## Global Invariants

The following properties must hold for every valid queue state:

$$0 \leq |J| \leq C$$

$$\operatorname{len}() = |J|$$

$$\operatorname{is\_empty}() \iff |J| = 0$$

$$\operatorname{capacity}() = C$$

All operations following construction preserve capacity:

$$C' = C$$

## Operation Contracts

### `new(capacity)`

**PRE:** True.

**POST:**

- Returns a newly constructed queue.
- $J' = \epsilon$
- $C' = \text{capacity}$

Construction with capacity zero is valid.

### `enqueue(job)`

**PRE:** The global invariants hold.

**POST:**

If $|J| < C$:

- $J' = J \cdot [\text{job}]$
- Returns `Ok(())`.

If $|J| = C$:

- $J' = J$
- Returns `Err(job)`, containing the original supplied job.

In both cases, $C' = C$.

### `dequeue()`

**PRE:** The global invariants hold.

**POST:**

If $J = [x] \cdot R$ for some job $x$ and remaining sequence $R$:

- $J' = R$
- Returns `Some(x)`, containing the removed job.

If $J = \epsilon$:

- $J' = J$
- Returns `None`.

In both cases, $C' = C$.

### `len()`

**PRE:** The global invariants hold.

**POST:**

- Returns $|J|$.
- $S' = S$

### `is_empty()`

**PRE:** The global invariants hold.

**POST:**

- Returns `true` if and only if $|J| = 0$.
- $S' = S$

### `capacity()`

**PRE:** The global invariants hold.

**POST:**

- Returns $C$.
- $S' = S$

## Ownership Semantics

- Successful enqueue transfers ownership of the supplied job into the queue.
- Rejected enqueue returns ownership of the original supplied job to the caller.
- Successful dequeue transfers ownership of the removed job to the caller.

Operations must preserve the supplied job values without requiring cloning or copying.

## Implementation Freedom

The concrete representation of the queue is unspecified.

Logical capacity is independent of the allocation capacity of any underlying storage mechanism.

No particular allocation strategy, internal length counter, or algorithm is prescribed by this specification.
