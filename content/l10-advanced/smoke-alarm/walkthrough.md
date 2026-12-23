<!-- stage: core -->
Five attributes, and none of them changes what the code does:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Alert {
    Quiet,
    Smoke,
    CarbonMonoxide,
    Heat,
}

#[must_use = "an alert nobody looks at is an alarm that never sounds"]
pub fn check(&self, reading: &Reading) -> Alert { ... }

#[deprecated(
    since = "0.4.0",
    note = "use `check`, which reports carbon monoxide and heat as well"
)]
pub fn is_smoky(&self, reading: &Reading) -> bool { ... }
```

```rust
#[expect(dead_code, reason = "only the celsius feature reads it")]
celsius_tenths: i16,

#[expect(
    clippy::too_many_arguments,
    reason = "the arguments are the frame's eight fields, in the sensor's order"
)]
pub fn from_frame(...) -> Reading { ... }
```

What they change is what the compiler says, and to whom. `#[must_use]` and `#[deprecated]` give the caller a warning at their own line, with your message in it, which is the only place a library can reach them. `#[must_use]` could go on `Alert` instead, covering every function that returns one; on `check` the message can be about checking. A deprecation note that names the replacement turns "this is old" into "do this instead".

`#[non_exhaustive]` is a promise about the future. Without it, adding `Alert::Gas` next year breaks every `match` in the hub's code, so it would be a major version. With it, the hub's `_` arm is already there. Inside this crate it changes nothing, which is why the tests are in another crate and use a deny of `unreachable_patterns` to see it.

`#[expect]` is `#[allow]` with a tripwire. Both silence the lint, but when stretch 1 starts reading `celsius_tenths`, an `#[allow]` would go on silencing nothing for ever, and an `#[expect]` says "this lint expectation is unfulfilled". The `reason` is for the next reader: the lint's message is shown with it, and clippy's `allow_attributes_without_reason` makes leaving it out a warning.

The clippy lints at the top of `lib.rs` are restriction lints, off unless a crate asks for them, which is why the starter turns them on. A crate can set the same in `Cargo.toml`'s `[lints.clippy]` table, from Level 8; this stage's tests rule out an `allow` there, since it would silence a lint for the whole crate with no item to hang a reason on.

<!-- stage: stretch1 -->
The feature is one line in `Cargo.toml`, and each item it adds carries the `cfg`:

```toml
[features]
celsius = []
```

```rust
impl Reading {
    /// The temperature in degrees Celsius, as the sensor measured it.
    #[cfg(feature = "celsius")]
    pub fn celsius(&self) -> f32 {
        f32::from(self.celsius_tenths) / 10.0
    }
}

impl Alarm {
    /// Sounds for a temperature at or over `degrees` Celsius.
    #[cfg(feature = "celsius")]
    pub fn heat_limit_c(self, degrees: f32) -> Alarm {
        self.heat_limit_f(degrees * 9.0 / 5.0 + 32.0)
    }
}
```

`#[cfg]` works straight after parsing: when the condition is false, the item is removed before any name in it is looked up or any type checked. It has to be valid syntax, and that's all. So without the feature there's no `celsius` to call, to document or to keep compatible, and the stand-in trait in `tests/stretch1.rs` is what answers instead.

`heat_limit_c` converts once, when the alarm is set up, and leaves `check` alone, so there's still one comparison and one field, and a Celsius limit behaves exactly like the same limit in Fahrenheit. The Fahrenheit limit on the alarm and the Celsius reading on the frame are two different things, which is why the frame carries both.

Features are additive. If another crate in the same build turns `celsius` on, cargo builds your library once, with it on, for everyone, so code written without the feature has to keep working with it. That's why the feature only adds methods and never changes what `fahrenheit` or `check` do. A feature that removed something, or two features that couldn't both be on, would break a build that one of your users can't control.

The warning from the core's `#[expect]` is the tripwire doing its job. With the feature on, `celsius_tenths` is read, the `dead_code` lint doesn't fire, and the expectation goes unfulfilled. In the build the `clippy` check makes, without the feature, the field is still unread, so the expectation is right there. It's right in one build and wrong in the other.

<!-- stage: stretch2 -->
Each build gets the attribute that fits it:

```rust
pub fn build_info() -> String {
    let celsius = if cfg!(feature = "celsius") { "on" } else { "off" };
    let checks = if cfg!(debug_assertions) { "on" } else { "off" };
    format!(
        "smoke alarm {}, celsius {celsius}, sequence checks {checks}",
        env!("CARGO_PKG_VERSION")
    )
}
```

```rust
pub struct Alarm {
    // ...
    #[cfg(debug_assertions)]
    last_sequence: Cell<Option<u32>>,
}

pub fn check(&self, reading: &Reading) -> Alert {
    #[cfg(debug_assertions)]
    self.check_sequence(reading.sequence());
    // ... as before
}

#[cfg(debug_assertions)]
fn check_sequence(&self, sequence: u32) {
    if let Some(last) = self.last_sequence.get() {
        assert!(sequence >= last, "reading {sequence} arrived after reading {last}");
    }
    self.last_sequence.set(Some(sequence));
}
```

```rust
#[cfg_attr(
    not(feature = "celsius"),
    expect(dead_code, reason = "only the celsius feature reads it")
)]
celsius_tenths: i16,

#[cfg(test)]
mod tests {
    use super::tenths;

    #[test]
    fn tenths_become_degrees() {
        assert_eq!(tenths(986), 98.6);
        assert_eq!(tenths(-55), -5.5);
    }
}
```

`cfg!` suits `build_info` because both answers are ordinary strings that compile everywhere. It couldn't call `reading.celsius()`: `cfg!` only becomes `true` or `false`, so the code in both branches is still compiled, and without the feature the method isn't there.

The sequence check is the other way round. The field doesn't exist in a release build, so everything that touches it has to be removed with it, by the same `cfg`, and that's the trap: a debug build checks only the debug code. Forget the `cfg` on the line in `new` and `cargo test` is perfectly happy, while `cargo build --release` stops with E0560. Anything behind a `cfg`, beyond its syntax, is only checked in the build that turns it on, so a crate with features and debug-only code needs each combination built, which is what a CI matrix is for. `debug_assert!` is the shorthand when the check needs no state of its own.

`#[cfg_attr]` keeps the field and makes the expectation true in both builds: expected without the feature, no attribute at all with it. Putting `#[cfg(feature = "celsius")]` on the field instead would work too, but `from_frame` would then need a `cfg` on its struct literal and an unused parameter in one build.

The unit test reaches `tenths`, which is private, because a module inside `src/` can see its parent's private items. `#[cfg(test)]` keeps it, and anything only it uses, out of the library that other crates get.

<!-- stage: stretch3 -->
```rust
type Hook = Arc<dyn Fn(&PanicHookInfo<'_>) + Send + Sync + 'static>;

pub fn crash_line(info: &PanicHookInfo<'_>) -> String {
    let place = match info.location() {
        Some(location) => format!("{}:{}", location.file(), location.line()),
        None => String::from("an unknown place"),
    };
    let message = info.payload_as_str().unwrap_or("no message");
    let backtrace = match Backtrace::capture().status() {
        BacktraceStatus::Captured => "captured",
        BacktraceStatus::Disabled => "disabled",
        BacktraceStatus::Unsupported => "unsupported",
        _ => "unknown",
    };
    format!("crashed at {place}: {message} (backtrace {backtrace})")
}

pub fn report_crashes<R>(
    log: &CrashLog,
    work: impl FnOnce() -> R + UnwindSafe,
) -> thread::Result<R> {
    let previous: Hook = Arc::from(panic::take_hook());

    let log = log.clone();
    let also = Arc::clone(&previous);
    panic::set_hook(Box::new(move |info| {
        log.write(crash_line(info));
        also(info);
    }));

    let outcome = panic::catch_unwind(work);

    drop(panic::take_hook());
    panic::set_hook(Box::new(move |info| previous(info)));
    outcome
}
```

The hook is a global: one per process, called on whichever thread panics, and kept until someone replaces it. So it must be `Send + Sync + 'static`, owning a clone of the log rather than borrowing it, and anything it calls must not panic, which is why `CrashLog::write` gets past a poisoned lock instead of unwrapping it.

Chaining matters. A hook that only wrote the log would swallow the usual message, and with it every failing test's output in a test binary. Calling the hook from before keeps whatever it did, whether that's libtest's default or another library's hook. The `Arc` is there because that hook is needed twice; `take_hook` afterwards drops your closure, and its clones of the `Arc` and the log with it.

`crash_line` takes the file and line separately, since `Location`'s own `Display` adds the column. `payload_as_str` covers both `&str` and `String` payloads, so a formatted message comes through in full. `Backtrace::capture` costs almost nothing when the environment says no, which is why it, and not `force_capture`, belongs in a hook that runs in production. The frames themselves differ between platforms and between debug and release builds, so the report records only whether there was one; a real alarm would write the full `{backtrace}` to a file of its own.

`catch_unwind` only catches a panic that unwinds. A build with `panic = "abort"` still runs the hook, then ends the process, which is exactly when a crash report is worth having.
