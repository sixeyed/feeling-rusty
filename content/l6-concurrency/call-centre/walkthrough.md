<!-- stage: core -->
Every `Rc` becomes an `Arc`, and nothing else changes:

```rust
use std::sync::Arc;

pub fn desks(prices: &Arc<PriceList>, operators: usize) -> Vec<Arc<PriceList>> {
    (0..operators).map(|_| Arc::clone(prices)).collect()
}

pub fn answer_calls(prices: &Arc<PriceList>, operators: Vec<Vec<Call>>) -> Vec<Vec<Quote>> {
    // as it was: one thread per operator, each moving its desk's handle in
}
```

An `Rc`'s strong count lives in the same allocation as the value, and `Rc::clone` adds one to it with an ordinary read, add and write. Two threads doing that at once could both read 3 and both write 4, and one clone would go uncounted. Then the count reaches zero while a handle still exists, and the list is freed under a desk that's reading it. That's a data race, and in safe Rust a data race doesn't compile. The compiler doesn't look for the race: `Rc` isn't `Send`, `spawn` asks for `Send`, and that's enough.

`Arc` does the same job with atomic operations, an add that the processor carries out as one step however many cores are watching. That makes every clone and drop a little slower than `Rc`'s, which is why both exist: `Rc` when everything stays on one thread, `Arc` when it doesn't. Write `Arc::clone(&x)` for the same reason as `Rc::clone(&x)`: a reader can see that only a count goes up.

`Arc<T>` derefs to `&T`, never `&mut T`, so it gives shared reading and nothing else. That's all the price list needs. The tests' `Arc::ptr_eq` and `Arc::strong_count` check that every desk holds the caller's list. Deriving `Clone` for `PriceList` and giving each thread a copy would also have compiled, and copied the whole list once per operator to save copying a pointer.

One condition comes with `Arc`, and stretch 2 runs into it: an `Arc<T>` can be sent to another thread only if `T` is both `Send` and `Sync`. A `PriceList` is: it's a `HashMap` of `String`s and numbers.

<!-- stage: stretch1 -->
The bound gets `Send` and `'static`, and the script goes behind an `Arc` like the price list:

```rust
struct Desk {
    prices: Arc<PriceList>,
    script: Arc<Script>,
}

// staff: Arc::new for the script, Arc::clone of it for each desk

pub fn go_on_shift<A: Answers + Send + 'static>(
    agent: A,
    calls: Vec<Call>,
) -> JoinHandle<Vec<String>> {
    thread::spawn(move || calls.iter().map(|call| agent.answer(call)).collect())
}
```

Inside `go_on_shift`, `A` is any type at all, so the compiler checks the body against what the bounds promise, not against `Operator`. `spawn` wants a closure that is `Send + 'static`, and a closure is `Send` if everything it captures is: here, `agent` and `calls`. The bounds pass the requirement on to whoever calls `go_on_shift`, which is where the type becomes known and the check can be made.

`'static` on a type parameter doesn't mean the value lives for ever. It means the type holds no borrow that could run out: `String`, `Operator` and `Recording` are all `'static`, and a `&str` borrowed from a local isn't. A thread can outlive the function that started it, so it mustn't hold such a borrow. In Sale day the E0310s came from a missing `move`, and `move` made them go; here the closure owns everything already, and the bound is the real requirement: whatever `A` is, it has to be safe to keep after `go_on_shift` returns.

The tests' errors show how `Send` is worked out. `Operator` isn't `Send` because `Desk` isn't, because `Rc<Script>` isn't. The notes print that chain innermost first: `Desk`, then `Operator`, then the bound. Read them from the bottom up, from the type you sent to the struct that holds the `Rc`, and that struct's field is the one to change. `Send` and `Sync` are *auto traits*: the compiler implements them for every type whose parts all have them. They're also `unsafe` to implement by hand, because a wrong one would let a data race compile, and you'll almost never need to.

A `Script` held directly in each `Desk` would have worked too, with a copy of the greeting per operator. `Arc` keeps the one script, as the price list is kept. `Operator` is a `String` and a `Desk`, and the `Desk` is two `Arc`s of types that are `Send` and `Sync`, so `Operator` is both. Had it held a `Cell<u32>` call count, it would still be `Send`, since moving it moves the only way to reach the `Cell`, but no longer `Sync`.

<!-- stage: stretch2 -->
Each thread keeps a tally of its own and hands it back with its quotes; the calling thread adds them up:

```rust
pub fn run_shift(prices: &Arc<PriceList>, operators: Vec<Vec<Call>>) -> ShiftReport {
    let handles: Vec<JoinHandle<(Vec<Quote>, Tally)>> = operators
        .into_iter()
        .map(|calls| {
            let prices = Arc::clone(prices);
            thread::spawn(move || {
                let mut quotes = Vec::new();
                let mut tally = Tally::new();
                for call in &calls {
                    *tally.entry(call.plan.clone()).or_insert(0) += call.minutes;
                    quotes.push(quote(&prices, call));
                }
                (quotes, tally)
            })
        })
        .collect();

    let mut report = ShiftReport { quotes: Vec::new(), minutes_by_plan: Tally::new() };
    for handle in handles {
        let (quotes, tally) = handle.join().expect("an operator's thread panicked");
        report.quotes.push(quotes);
        for (plan, minutes) in tally {
            *report.minutes_by_plan.entry(plan).or_insert(0) += minutes;
        }
    }
    report
}
```

(`Tally` is the file's name for `HashMap<String, u32>`.)

`Arc<T>` is `Send` only when `T` is `Send + Sync`. The `Send` is needed because whichever thread drops the last `Arc` drops the `T`, on that thread. The `Sync` is needed because every thread holding a clone can reach `&T`, at the same time. A `RefCell` hands out `borrow_mut` through a `&RefCell`, and checks it with a counter as unguarded as `Rc`'s, so two threads could both be told they had the only mutable borrow. That's why it isn't `Sync`, and so `Arc<RefCell<...>>` isn't `Send`.

The shared map was never needed. No thread reads another's minutes, and the report is only built after every join, so each thread can count on its own with no sharing at all, and no waiting either: a lock would have made the threads queue to update one map, call by call. Keeping per-thread results and combining them at the end is the usual first answer in concurrent code. Counting on the calling thread before spawning would also have passed, at the cost of a second pass over every call.

Sometimes threads really must change one value while they run: a board on the wall that shows the floor's minutes as they happen, or seats that two threads mustn't both sell. That needs a lock, the `Mutex` or the `RwLock` the note suggested, and that's Box office.

<!-- stage: stretch3 -->
The body goes inside `thread::scope`, and the handles are joined before the scope ends:

```rust
pub fn price_queues<'a>(prices: &PriceList, queues: &'a [Vec<Call>]) -> Vec<Vec<Priced<'a>>> {
    thread::scope(|scope| {
        let handles: Vec<_> = queues
            .iter()
            .map(|queue| {
                scope.spawn(move || {
                    queue
                        .iter()
                        .map(|call| Priced {
                            call,
                            pence: prices.rate(&call.plan).map(|rate| rate * call.minutes),
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("an operator's thread panicked"))
            .collect()
    })
}
```

`thread::spawn` needs `'static` because nothing stops a thread outliving the function that started it. `thread::scope` stops it: it doesn't return until every thread spawned on its scope has finished, joined by you or, at the end, by `scope` itself. So anything that was alive before `scope` was called is still alive when the last thread ends, and the threads may borrow it. The compiler knows this from `scope`'s signature, which ties what the threads borrow to a lifetime, `'scope`, that ends before `scope` returns.

`move` is still there, and it copies two references into each closure: `queue`, a `&Vec<Call>` from the caller's slice, and `prices`. References are `Copy`, so every thread gets its own copy of the pointer and the data stays where it is. Each `Priced` holds a `&'a Call` taken from `queue`, which is why the results can leave the scope and the function: they borrow from the caller, not from a thread.

The threads share `&PriceList` with no `Arc`, which needs `PriceList: Sync`. It is, by the rules from stretch 1. An `Arc` would have needed an owned `PriceList` to put in it, and this function was only lent one. Neither could the threads hand back references into copies of the queues: the copies would be gone with the threads.

Use `thread::scope` when the threads' work ends before the function does, which is often. Use `spawn` and `Arc` when the threads outlive the caller, like Pizza ovens' `start_oven`, or when they're handed around afterwards.
