<!-- stage: core -->
The two wrapped errors need nothing at all: `?` boxes them. The three variants that held data become messages.

```rust
use std::error::Error;

pub fn apply_line(settings: &mut Settings, line: &str) -> Result<(), Box<dyn Error>> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(());
    }
    let (key, value) = line
        .split_once('=')
        .ok_or_else(|| format!("no '=' in {line:?}"))?;
    let (key, value) = (key.trim(), value.trim());
    match key {
        "workers" => settings.workers = number(key, value, 1, 64)?,
        "timeout" => settings.timeout = number(key, value, 1, 300)?,
        "verbose" => settings.verbose = value.parse()?,
        _ => return Err(format!("unknown setting {key:?}").into()),
    }
    Ok(())
}

fn number(key: &str, value: &str, min: u32, max: u32) -> Result<u32, Box<dyn Error>> {
    let number: u32 = value.parse()?;
    if number < min || number > max {
        return Err(format!("{key} must be from {min} to {max}, not {number}").into());
    }
    Ok(number)
}

// load is unchanged, apart from its return type
```

`?` on an `Err(e)` returns `Err(From::from(e))`. The starter needed a `From` impl for each error it wrapped; now the standard library's `impl<'a, E: Error + 'a> From<E> for Box<dyn Error + 'a>` covers every error type there is, in one blanket impl. `From<String>` and `From<&str>` wrap a message in a small error type of the standard library's own, so a message is an error too.

A `Box<dyn Error>` is a trait object, as `Box<dyn Rule>` was: a pointer to the error on the heap and a pointer to its vtable. Boxing an error allocates, unless the error takes no space, and printing it goes through the vtable. For errors, which are rare and mostly printed, that cost rarely matters.

One thing that looks odd: `Box<dyn Error>` doesn't implement `Error` itself. If it did, the blanket impl would also give `From<Box<dyn Error>> for Box<dyn Error>`, which collides with the standard `impl<T> From<T> for T`. So you can't box a box, and you never need to.

What's gone is everything the enum knew. A caller can't `match` on the kinds of failure, tests can only compare messages, and the numbers in an out-of-range error are now inside a sentence. That's often a fine trade for an application. It's why `fn main() -> Result<(), Box<dyn Error>>` is so common: `main` reports the error and stops. Code that sends errors between threads asks for `Box<dyn Error + Send + Sync>`; that's Level 6.

<!-- stage: stretch1 -->
Two structs, a `Display` each, and an `impl Error` each. `number` is the only part of the loader that changes.

```rust
impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} must be from {} to {}, not {}",
            self.key, self.min, self.max, self.value
        )
    }
}

impl Error for OutOfRange {}

impl fmt::Display for BadNumber {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} is not a valid number", self.key)
    }
}

impl Error for BadNumber {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

fn number(key: &str, value: &str, min: u32, max: u32) -> Result<u32, Box<dyn Error>> {
    let number: u32 = value.parse().map_err(|cause| BadNumber {
        key: key.to_string(),
        cause,
    })?;
    if number < min || number > max {
        return Err(Box::new(OutOfRange {
            key: key.to_string(),
            value: number,
            min,
            max,
        }));
    }
    Ok(number)
}
```

`impl Error for OutOfRange {}` is a complete impl. `Error` asks for nothing of its own: its supertraits `Debug` and `Display` carry the requirements, and every one of its methods has a default. Leave out the `Display` and you get the same E0277 as Museum labels' supertrait did.

`source` returns `Option<&(dyn Error + 'static)>`: a borrow of the error behind this one, as a trait object, or `None`. `&self.cause` is a `&ParseIntError`, which turns into a `&dyn Error` where one is expected, as a `Box<BodyPhrase>` turned into a `Box<dyn Rule>`. The `'static` is there so the cause can be downcast too, which is the next stage.

The message and the source split the work. `BadNumber` says *which* setting; its cause says *why*. A program that logs errors walks the chain, as the tests do, and prints each message, so a message that repeated its cause's would show up twice.

The `?` after `map_err` still boxes: `map_err` turns the `ParseIntError` into a `BadNumber`, and the blanket `From` puts that in a box. A `From<ParseIntError> for BadNumber` couldn't do this, because a `ParseIntError` doesn't know which key it came from. `Box::new(OutOfRange { .. })` and `OutOfRange { .. }.into()` say the same thing.

<!-- stage: stretch2 -->
`is` for the yes-or-no question, `downcast_ref` when you need the fields.

```rust
pub fn load_or_default(text: &str) -> Result<Settings, Box<dyn Error>> {
    let mut settings = Settings::default();
    for line in text.lines() {
        if let Err(err) = apply_line(&mut settings, line) {
            if !err.is::<OutOfRange>() {
                return Err(err);
            }
        }
    }
    Ok(settings)
}

pub fn advice(err: &(dyn Error + 'static)) -> String {
    if let Some(range) = err.downcast_ref::<OutOfRange>() {
        format!(
            "set {} to a number from {} to {}",
            range.key, range.min, range.max
        )
    } else if let Some(bad) = err.downcast_ref::<BadNumber>() {
        format!("set {} to a whole number", bad.key)
    } else {
        err.to_string()
    }
}
```

How can a trait object say what it is? Every `'static` type has a `TypeId`, a value unique to that type, and the `Error` trait has a hidden method that reports the concrete type's id, so every error's vtable has an entry for it. `downcast_ref::<T>()` compares that id with `T`'s and, if they match, hands back the pointer as a `&T`. That's why the `'static` matters: lifetimes don't exist once the program is compiled, so a `Thing<'a>` and a `Thing<'static>` couldn't be told apart, and a downcast could hand you a reference that outlived its data. The standard library's general version of this is the `Any` trait. Comparing messages instead can't work, as the tests' lookalike shows: a message is text anyone can write.

Now the cost. Say the loader gains an `UnknownKey` error type. `advice` still compiles, and unknown keys quietly fall into the last branch. In Spam filter, adding a variant made the compiler list every `match` that needed to know about it. A downcast is an open question asked of an open set: the compiler can't say which types might be in the box, so it can't tell you when you've missed one. Every chain of downcasts needs that last branch, and nothing checks it.

<!-- stage: stretch3 -->
The internals keep boxing; one `From` impl turns a box into a precise error on the way out.

```rust
impl From<Box<dyn Error>> for LoadError {
    fn from(err: Box<dyn Error>) -> Self {
        let err = match err.downcast::<OutOfRange>() {
            Ok(range) => return LoadError::OutOfRange(*range),
            Err(err) => err,
        };
        let err = match err.downcast::<BadNumber>() {
            Ok(bad) => return LoadError::BadNumber(*bad),
            Err(err) => err,
        };
        match err.downcast::<ParseBoolError>() {
            Ok(bad) => LoadError::BadFlag(*bad),
            Err(err) => LoadError::Other(err.to_string()),
        }
    }
}

pub fn read_settings(text: &str) -> Result<Settings, LoadError> {
    Ok(load(text)?)
}
```

`downcast` owns the box, so on a match it hands back a `Box<OutOfRange>` and `*` moves the error out, with nothing cloned. On a miss it hands the same box back, so the next try can have it. Written with `downcast_ref`, each branch would `clone` what it found, which works because the types derive `Clone`; `downcast` saves the copy.

`Ok(load(text)?)` reads oddly, but it's the conversion: `?` calls `LoadError::from` on the box. `load(text).map_err(LoadError::from)` says the same.

Callers outside the crate now `match` on `LoadError`, as the tests do, and that `match` is checked: add a variant, and every caller's `match` stops compiling until it's handled. Inside the crate, a new error type costs one more `downcast` in one place. Forget it and that error still arrives, as `Other` with its message, not lost. That's the trade written down: the precise type where someone will `match` on it, boxes where errors are only passed along. A library whose callers need to react to failures usually exposes a type they can inspect: an enum, or a struct with a `kind()` like `ParseIntError`'s. Applications often box all the way to `main`. Two popular crates package these two styles, `thiserror` for the enum and `anyhow` for the box; external crates arrive in Level 7.
