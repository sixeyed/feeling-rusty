use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

/// What the timer and its ringer share.
#[derive(Default)]
struct Shared {
    rung: bool,
    waker: Option<Waker>,
}

/// A future that is ready once its [`Ringer`] has rung, from any thread.
pub struct EggTimer {
    shared: Arc<Mutex<Shared>>,
}

/// The other half of an [`EggTimer`]: ringing it finishes the timer.
pub struct Ringer {
    shared: Arc<Mutex<Shared>>,
}

impl EggTimer {
    /// A timer that rings when its ringer is rung.
    pub fn new() -> (EggTimer, Ringer) {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let ringer = Ringer {
            shared: Arc::clone(&shared),
        };
        (EggTimer { shared }, ringer)
    }

    /// A timer that rings by itself once `time` has passed, counted by a
    /// thread of its own that starts now.
    pub fn start(time: Duration) -> EggTimer {
        let (timer, ringer) = EggTimer::new();
        thread::spawn(move || {
            thread::sleep(time);
            ringer.ring();
        });
        timer
    }
}

impl Ringer {
    /// Finishes the timer, and wakes the task that last polled it.
    pub fn ring(self) {
        let waker = {
            let mut shared = self.shared.lock().unwrap();
            shared.rung = true;
            shared.waker.take()
        };
        // Woken outside the lock, so a task that polls straight away
        // doesn't find it held.
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl Future for EggTimer {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut shared = self.shared.lock().unwrap();
        if shared.rung {
            return Poll::Ready(());
        }
        // Keep the waker from this poll, the only one that counts, unless
        // the one already kept wakes the same task.
        match &shared.waker {
            Some(waker) if waker.will_wake(cx.waker()) => {}
            _ => shared.waker = Some(cx.waker().clone()),
        }
        Poll::Pending
    }
}
