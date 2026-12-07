# Plan: finish Level 6, "Concurrency"

Status: proposed.

## Goal

Level 6 has one challenge (Log crunch) and 15 planned topics, 8 of them with no challenge. Log crunch meets threads, `Arc<Mutex<_>>`, channels, scoped threads and `RwLock` for the first time, all in one sitting. This plan adds six challenges that each introduce part of the level, and keeps Log crunch as the capstone, reviewed for repetition once the others are written, as Playlist and Highlighter were.

It keeps the shape of Levels 2 to 5: one core plus three stretches, 30 to 50 minutes, std only.

## Decision needed: rayon

`rayon` is listed as a Level 6 topic, but it is an external crate, and the authoring guide keeps Levels 1 to 6 to the standard library ("external crates are fine from level 7 up"). This plan moves the `rayon` topic to Level 7, "Working in the ecosystem", where it sits with the other crates everyone uses, and a Level 7 challenge can turn a Level 6 thread pool into a `par_iter`. The alternative is to allow one external crate in Level 6.

## Not in this plan

- Levels 7 to 9. Async, futures and runtimes are Level 8: this level is OS threads only.
- `unsafe`, and writing `Send` or `Sync` impls by hand (Level 8). Here the learner reads the two traits and meets them through compiler errors.
- A release.

## The challenges

| Order | Id | Kind | Topics | Idea |
|---|---|---|---|---|
| 10 | `l6-pizza-ovens` | write | threads, join handles, `move` closures | A pizzeria bakes orders on several ovens at once: start a thread per oven, hand each its orders, and collect what comes out. |
| 20 | `l6-call-centre` | fix-compile | `Send` and `Sync`, `Arc`, scoped threads | A call centre's code shares its price list between operators with `Rc`, and the compiler refuses to send it to another thread. |
| 30 | `l6-box-office` | fix-bug | `Arc<Mutex<_>>`, `RwLock` | A box office sells the same seat twice, because the check and the sale are two separate locks. |
| 40 | `l6-harbour` | write | channels | Ships arrive, cranes unload: producers and consumers joined by a channel, which closes when the last sender has gone. |
| 50 | `l6-canal-lock` | fix-bug | deadlocks, `Condvar` and `Barrier` | Two boats each hold one gate and wait for the other. Then: waiting for a signal without spinning. |
| 60 | `l6-toll-booth` | refactor | atomics, `OnceLock` and `LazyLock`, thread-locals | A toll booth counts cars behind a `Mutex` and rebuilds its price table on every call. Use the lighter tools. |
| 70 | `l6-log-crunch` | write | (exists) | The capstone: threads, shared state, channels and scoped borrows in one program. |

Prerequisites chain in order: each challenge lists the one before it, and Pizza ovens lists `l5-highlighter`.

### Stages

**Pizza ovens** (write)
- core: `thread::spawn` and `join`: one thread per oven, and getting a value back through the `JoinHandle`.
- stretch1: `move` closures: why a spawned thread must own what it uses (E0373), building on Sale day.
- stretch2: many handles: spawn in a loop, join in order, results in a `Vec`.
- stretch3: when a thread panics: `join` returns `Err`, and the pizzeria carries on with the other ovens.

**Call centre** (fix-compile)
- core: `Rc` across threads: E0277 "`Rc<...>` cannot be sent between threads safely", and `Arc` as the fix. Band practice said this was coming.
- stretch1: `Send` and `Sync` as the two rules behind that error: what each means, which types have them, and that the compiler works them out.
- stretch2: `RefCell` behind an `Arc` is refused too (`Sync`); the stage ends at "this needs a lock", which is Box office.
- stretch3: scoped threads: borrowing instead of `Arc` when the threads finish before the function returns.

**Box office** (fix-bug)
- core: `Arc<Mutex<_>>`: `lock()`, the guard, and unlocking by dropping it.
- stretch1: the check and the sale under two separate locks: a seat sold twice. Hold one lock across both.
- stretch2: a poisoned mutex: what `lock()` returns after a thread panicked while holding it, and what to do about it.
- stretch3: `RwLock`: many readers of the seating plan, one writer.

**Harbour** (write)
- core: `mpsc::channel`: one producer, one consumer, `send` and `recv`.
- stretch1: the channel closes when every sender is dropped, and `for item in rx` ends there.
- stretch2: several producers: `tx.clone()`, and the bug of keeping an extra sender alive so the loop never ends.
- stretch3: `sync_channel`: a bounded queue, and a producer that waits when the quay is full.

**Canal lock** (fix-bug)
- core: two mutexes taken in opposite orders by two threads: a deadlock. Fix it with one order.
- stretch1: `Barrier`: starting threads together.
- stretch2: `Condvar`: waiting for a condition without spinning, with the wait in a loop.
- stretch3: a missed wake-up: the condition changed before the wait began. Check under the lock.

**Toll booth** (refactor)
- core: `AtomicU64` in place of `Mutex<u64>`: `fetch_add` and `load`, and `Ordering` at the level of "use `SeqCst` until you have a reason not to".
- stretch1: `OnceLock`: build the price table once, on first use, from any thread.
- stretch2: `LazyLock`: the same for a `static`.
- stretch3: `thread_local!`: a per-thread scratch buffer or lane number, with no sharing at all.

**Log crunch** (exists)
- Reviewed after the six are written, for repetition: what its briefs can stop explaining, whether any stage should be harder, and whether its hints meet the standard.
- `order = 70`, prerequisites and topics updated.

## Tests that involve timing

Concurrency bugs depend on timing, and a challenge's tests have to fail on the starter every run and pass on the solution every run. So:

- **No test relies on luck or on sleeping.** Where a bug needs a particular interleaving, the test forces it with a `Barrier` or a channel.
- **A deadlock must fail fast.** The runner stops a stage's tests after 30 seconds. A test for a deadlock runs the code on its own thread and waits for the result with a timeout of a second or two, so the learner sees "still waiting after 2 seconds: is something deadlocked?" and not a half-minute wait.
- **Tests finish in a few seconds** and use a handful of threads, not hundreds.
- Each starter's failing tests are run 20 times, and each solution's passing tests 50 times, before the challenge is accepted.

## Checks beyond tests

Only where one construct is the stage's teaching point and tests can't pin it, each stated in the brief. Expected:

| Challenge | Stage | Rule |
|---|---|---|
| Toll booth | core | forbids `Mutex` in the stage's file |
| Toll booth | stretch3 | needs `thread_local!` |
| Call centre | stretch3 | needs `thread::scope` |

Any added or dropped during the build are listed under "As built".

## Other work

- Move the `rayon` topic to Level 7 (if agreed).
- A `title` and reading links for the 14 Level 6 topics.
- `ready = true` for Level 6, and the README status (41 challenges across Levels 1 to 6).

## Done when

- `scripts/check.sh` passes, with `rusty verify` printing `ok` for all seven Level 6 challenges and no uncovered Level 6 topic.
- Level 6 opens in the app without `--all-levels`.

## Other shapes considered

- **Deadlocks inside Box office.** Rejected: the lost-sale bug and the two-lock deadlock are different lessons, and `Condvar` needs a home.
- **A separate challenge for `Send` and `Sync`.** Rejected: on their own they are definitions. Met through the `Rc` error and the `RefCell` error, they explain something the learner has just hit.
- **Keep `rayon` in Level 6.** See the decision above.
