//! `serialisable!(SomeType)` is `true` when the type implements serde's `Serialize` in this
//! build and `false` when it doesn't, so a test can check either way without failing to compile.
//!
//! It works by method lookup: Rust tries the receiver `&&Probe<T>` before `&Probe<T>`, and the
//! first trait only has a method for `&&Probe<T>` when `T: Serialize`.

// Only one of the two traits is used in any one build.
#![allow(dead_code)]

use std::marker::PhantomData;

pub struct Probe<T>(pub PhantomData<T>);

pub trait IsSerialisable {
    fn serialisable(&self) -> bool {
        true
    }
}

impl<T: serde::Serialize> IsSerialisable for &Probe<T> {}

pub trait NotSerialisable {
    fn serialisable(&self) -> bool {
        false
    }
}

impl<T> NotSerialisable for Probe<T> {}

macro_rules! serialisable {
    ($t:ty) => {{
        #[allow(unused_imports)]
        use $crate::probe::{IsSerialisable, NotSerialisable};
        (&&$crate::probe::Probe::<$t>(::std::marker::PhantomData)).serialisable()
    }};
}

pub(crate) use serialisable;
