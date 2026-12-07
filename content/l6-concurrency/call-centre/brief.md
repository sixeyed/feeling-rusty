Bellwether's call centre has a floor of operators, and each one answers their own queue of calls on a thread of their own. They all quote from the same price list, which says how many pence a minute each plan costs. The library behind the floor is right about every price. What's wrong is how it shares things between threads, and the compiler errors are the exercise.

<!-- stage: core -->
In Pizza ovens, `thread::spawn` asked for a closure that is `Send`, which "says the closure, and what it returns, can be handed to another thread", and the types that can't were left for this challenge. In Band practice, the walkthrough said that `Rc`, `RefCell` and `Cell` are for one thread, and that Level 6 has the thread-safe pair. This is where the compiler holds you to that.

`src/lib.rs` has the floor's types:

```rust
pub struct PriceList                                  // fields private: each plan's rate
impl PriceList {
    pub fn new(rates: &[(&str, u32)]) -> PriceList    // (plan, pence a minute) pairs
    pub fn rate(&self, plan: &str) -> Option<u32>
}

pub struct Call { pub caller: String, pub plan: String, pub minutes: u32 }   // Call::new("Ada", "Evening", 12)
pub struct Quote { pub caller: String, pub pence: Option<u32> }              // None: no such plan

pub fn quote(prices: &PriceList, call: &Call) -> Quote
```

and two functions that put the price list on every operator's desk and set the operators to work:

```rust
pub fn desks(prices: &Arc<PriceList>, operators: usize) -> Vec<Arc<PriceList>>
pub fn answer_calls(prices: &Arc<PriceList>, operators: Vec<Vec<Call>>) -> Vec<Vec<Quote>>
```

- `desks` gives each operator a handle to the price list: the caller's list, shared, not a copy.
- `answer_calls` has one `Vec<Call>` for each operator. Each operator answers their calls in order on a thread of their own, quoting from their desk's handle, and the quotes come back in operator order.

The starter has both with `Rc` where the tests expect `Arc`:

```rust
let prices = Arc::new(PriceList::new(&[("Daytime", 12), ("Evening", 5)]));
let handed_out = desks(&prices, 3);
Arc::ptr_eq(&handed_out[0], &prices)    // true
Arc::strong_count(&prices)              // 4: the caller and three desks
answer_calls(&prices, vec![vec![Call::new("Ada", "Evening", 12)], vec![Call::new("Bo", "Daytime", 1)]])
// [[Quote { caller: "Ada", pence: Some(60) }], [Quote { caller: "Bo", pence: Some(12) }]]
```

The first build has one error:

- **E0277** "`Rc<PriceList>` cannot be sent between threads safely", at the closure in `answer_calls`, labelled "within this `{closure@...}`", with the help "within `{closure@...}`, the trait `Send` is not implemented for `Rc<PriceList>`", and two notes: "required because `desk` is used within this closure" and "required by a bound in `spawn`".

The `Send` in `spawn`'s bounds is what refuses it. An `Rc` keeps its count in a plain number, and `Rc::clone` and dropping an `Rc` change it with an ordinary read, add and write. If two threads did that to the same count at the same moment, one change could be lost: the price list freed while a desk still used it, or never freed at all. So the compiler won't let an `Rc` reach another thread, and refuses the program rather than let it run and hope. It doesn't suggest a fix.

`std::sync::Arc` ("atomically reference counted") is the pointer that can. Its API is `Rc`'s, and it changes its counts with atomic operations, which the processor carries out whole, so no thread ever sees one half-done. They cost a little more than `Rc`'s, which is why `Rc` exists at all. Here it is, on something that isn't a price list:

```rust
use std::sync::Arc;

let timetable = Arc::new(vec!["08:15", "08:45"]);   // count 1
let at_the_stop = Arc::clone(&timetable);            // the same Vec; count 2
Arc::strong_count(&timetable)                        // 2
Arc::ptr_eq(&timetable, &at_the_stop)                // true
```

Like an `Rc`, an `Arc` only lends out `&T`: the operators can read the price list and nobody can change it, which is all they need. Changing a value that several threads share takes something more, and that's the next challenge. One condition comes with `Arc`: an `Arc<T>` can be sent to another thread only if `T` is both `Send` and `Sync`. A `PriceList` is. Leave `PriceList` without `Clone`: one list, shared, is the point.

<!-- stage: stretch1 -->
Operators now have a script to read from as well as a price list, and a shift can be worked by anything that answers calls. Add this line to `src/lib.rs`:

```rust
pub mod stretch1;
```

The crate stops compiling, core tests included, until `src/stretch1.rs` is fixed. It has:

```rust
pub trait Answers {
    fn answer(&self, call: &Call) -> String;
}

pub struct Operator                                   // fields private: a name, and a desk with the price list and the script
impl Operator {
    pub fn name(&self) -> &str
}
impl Answers for Operator

pub fn staff(prices: &Arc<PriceList>, greeting: &str, names: &[&str]) -> Vec<Operator>
pub fn go_on_shift<A: Answers>(agent: A, calls: Vec<Call>) -> JoinHandle<Vec<String>>   // plus whatever A needs
```

- `staff` gives each name an `Operator`, all sharing the one price list and the one script, which is the greeting.
- `go_on_shift` starts a thread on which `agent` answers each call, in order, and returns without joining it. Joining gives what each caller heard.

```rust
let team = staff(&prices, "Thanks for calling Bellwether", &["Ana", "Ben"]);
team[0].answer(&Call::new("Ada", "Evening", 12))
// "Thanks for calling Bellwether, Ana speaking. Ada: 12 minutes on Evening is 60p."
go_on_shift(recording, calls)   // a recorded message, which the tests write, goes on shift too
```

Core's error came from `Send`, one of two traits that every type has or hasn't got:

- `T: Send` means a value of type `T` may be moved to another thread.
- `T: Sync` means a `&T` may be shared between threads. Put exactly: `T` is `Sync` when `&T` is `Send`, so a reference can be sent to another thread exactly when what it points at is `Sync`.

Like the marker trait in Museum labels' walkthrough, they have no methods; they say something about a type. You've never written them because the compiler works them out for every type from what it's made of: a struct is `Send` if all its fields are, and `Sync` if all its fields are. Numbers, `String`, `Vec` and `HashMap` of such things, and your own structs built from them, are both. `Rc` is neither. `Cell` and `RefCell` are `Send`, when what they hold is, but never `Sync`: one can be moved to another thread, as long as only one thread can reach it. Raw pointers are neither.

The tests use two helpers to check a type's traits without starting a thread: `fn assert_send<T: Send>() {}` and the same for `Sync`. `assert_send::<Operator>()` compiles only if `Operator` is `Send`, and does nothing when it runs. A test can only check that a type has a trait, never that it hasn't: a test that doesn't compile is a broken build, not a failing test.

A type parameter's bound can name several traits and a lifetime, joined with `+`. Here is one, on a function that isn't `go_on_shift`:

```rust
fn file_away<T: Debug + Send + 'static>(item: T) -> Box<dyn Debug + Send> {
    Box::new(item)
}
```

The first build has one error, and fixing it brings the next:

- **E0277** "`A` cannot be sent between threads safely", at the closure in `go_on_shift`, with the notes "required because `agent` is used within this closure" and "required by a bound in `spawn`", and the help "consider further restricting type parameter `A` with trait `Send`". Take it. It writes `std::marker::Send`; plain `Send` is the same trait.
- **E0310** "the parameter type `A` may not live long enough", with "the parameter type `A` must be valid for the static lifetime..." and the help "consider adding an explicit lifetime bound". In Sale day you were told not to take this help, because the real fix there was `move`. Here the closure already has `move`, and the help is right.

Then the library compiles and the tests don't, three times over:

- **E0277** "`Rc<stretch1::Script>` cannot be sent between threads safely", at `assert_send::<Operator>()` and at each call to `go_on_shift`, with the help "within `Operator`, the trait `Send` is not implemented for `Rc<stretch1::Script>`", and a chain of notes, printed innermost first: the first, "required because it appears within the type `stretch1::Desk`", names the struct that holds the `Rc`; the next, "required because it appears within the type `Operator`", the type that holds that struct; and the last is the bound, "required by a bound in `assert_send`" or "required by a bound in `go_on_shift`", which points at the `Send` you just wrote.

The bound is doing its job, so leave it. Read the chain from the bottom up, from the type the test sent to the struct whose field is at fault, and fix that field.

<!-- stage: stretch2 -->
At the end of a shift the supervisor wants each operator's quotes, and how many minutes the whole floor spent on each plan. Add the next module to `lib.rs`:

```rust
pub mod stretch2;
```

```rust
pub struct ShiftReport {
    pub quotes: Vec<Vec<Quote>>,                  // each operator's, in operator order
    pub minutes_by_plan: HashMap<String, u32>,    // across every operator
}

pub fn run_shift(prices: &Arc<PriceList>, operators: Vec<Vec<Call>>) -> ShiftReport
```

Every call's minutes count towards its plan, even a call on a plan that isn't on the price list. A plan nobody called about isn't in the map.

```rust
run_shift(&prices, vec![
    vec![Call::new("Ada", "Evening", 12), Call::new("Bo", "Daytime", 2)],
    vec![Call::new("Cy", "Evening", 3)],
]).minutes_by_plan
// {"Evening": 15, "Daytime": 2}
```

The starter keeps the floor's minutes in a `RefCell`, behind an `Arc`, and every operator's thread adds to it. The first build has one error:

- **E0277** "`RefCell<HashMap<String, u32>>` cannot be shared between threads safely", at the closure in `run_shift`, with the help "the trait `Sync` is not implemented for `RefCell<HashMap<String, u32>>`" and the notes "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` instead", "required for `Arc<RefCell<HashMap<String, u32>>>` to implement `Send`", "required because `floor` is used within this closure" and "required by a bound in `spawn`".

The note "required for `Arc<RefCell<HashMap<String, u32>>>` to implement `Send`" is the one to understand. The thread is sent an `Arc`, and an `Arc<T>` is `Send` only if `T` is both `Send` and `Sync`: every thread that holds a clone can get a `&T` from it, so sending an `Arc` to a thread shares its `T` with that thread. A `RefCell` keeps count of its borrows in a plain number, as `Rc` keeps its count, so it isn't `Sync`. `Cell` isn't either, and swapping it in gets the same error with `Cell` in it; an `Rc` gets core's error back.

Don't take the `RwLock` note. A lock is the right tool when threads really must change one value while they run, and locks are the next challenge. This tally doesn't need one. Fix it so that no thread shares anything it changes: the stage checks that `src/stretch2.rs` has no `RefCell`, `Mutex` or `RwLock` in it, comments aside.

<!-- stage: stretch3 -->
Add the last module to `lib.rs`:

```rust
pub mod stretch3;
```

The supervisor wants the queues priced without handing them over: each price should point at the caller's own call, in the caller's own queue.

```rust
pub struct Priced<'a> {
    pub call: &'a Call,
    pub pence: Option<u32>,
}

pub fn price_queues<'a>(prices: &PriceList, queues: &'a [Vec<Call>]) -> Vec<Vec<Priced<'a>>>
```

- Each queue is priced on a thread of its own, and the results come back in queue order.
- `prices` is a plain borrowed `PriceList`, not an `Arc`, and each `Priced` borrows its call from `queues`. The tests check that with `std::ptr::eq(a, b)`, which is `true` when two references point at the same place, as `Arc::ptr_eq` is for two `Arc`s.

```rust
let queues = vec![vec![Call::new("Ada", "Evening", 12)], vec![Call::new("Cy", "Platinum", 4)]];
let priced = price_queues(&prices, &queues);
priced[1][0].pence                          // None
std::ptr::eq(priced[0][0].call, &queues[0][0])   // true
```

The starter starts each thread with `thread::spawn`, and the first build has three errors:

- **E0521** "borrowed data escapes outside of function", at the `thread::spawn` call, with "`queues` is only valid in the function body", "`queues` escapes the function body here" and "argument requires that `'a` must outlive `'static`", and the note "`'static` lifetime requirement from `spawn` introduced here".
- The same **E0521** for `prices`, ending "argument requires that `'1` must outlive `'static`".
- "one or more lifetime errors were found in this item", at `price_queues`, with the help "replace `'a` with `'static`".

Don't take that help. It moves the error to the tests, whose queues and price lists are local variables: **E0597** "`queues` does not live long enough", with "argument requires that `queues` is borrowed for `'static`". The tests are right to borrow: `price_queues` joins every thread before it returns, so nothing the threads borrow could be gone while they use it. Pizza ovens' walkthrough said why `spawn` asks for `'static` anyway: it has no way to know the thread will be joined.

`std::thread::scope` does know. It calls a closure with a scope, `s`, and `s.spawn` starts a thread, as `thread::spawn` does, that may borrow anything that outlives the `scope` call. Here it is on something that isn't a queue:

```rust
use std::thread;

let readings = vec![12.5, 13.0, 11.75];
let (highest, count) = thread::scope(|s| {
    let high = s.spawn(|| readings.iter().copied().fold(f64::MIN, f64::max));
    let count = s.spawn(|| readings.len());
    (high.join().unwrap(), count.join().unwrap())
});
println!("{count} readings, the highest {highest}");   // readings is still here
```

- `s.spawn` returns a `ScopedJoinHandle`, and its `join` works as `JoinHandle`'s does.
- `thread::scope` returns what its closure returns, and not before every thread spawned in it has finished. Any thread you haven't joined is joined for you at the end, and if one of those panicked, `scope` panics too.

Wrapping the price list in an `Arc` would need a `PriceList` of the function's own, and it was only lent one. Cloning the queues into `move` closures copies every call, and a `Priced` has to point into the caller's queues, not into a copy. So this stage checks that `src/stretch3.rs` uses `thread::scope`, written out like that: a `use std::thread::scope;` with a bare `scope(...)` call won't satisfy it.
