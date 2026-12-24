//! Only the App-owned service reserves stdin. Standalone Web keeps its own lifecycle.
use std::io::{self, Read};
use std::sync::{Arc, Condvar, Mutex};

#[derive(Default)]
struct State {
    closing: bool,
    active: usize,
}

/// Share with dispatchers before starting the listener. Hold a permit through
/// the final write or confirmed safe cancellation, including asynchronous work.
#[derive(Clone, Default)]
pub struct Parent(Arc<(Mutex<State>, Condvar)>);

#[must_use]
pub struct Permit(Parent);

impl Drop for Permit {
    fn drop(&mut self) {
        let (lock, idle) = &*self.0 .0;
        let mut state = lock.lock().unwrap();
        state.active -= 1;
        if state.active == 0 {
            idle.notify_all();
        }
    }
}

impl Parent {
    /// Call once at process entry. None leaves stdin untouched.
    pub fn from_env() -> Option<Self> {
        (std::env::var_os("MACARON_APP_PARENT").as_deref() == Some("stdin".as_ref()))
            .then(Self::default)
    }

    pub fn admit(&self) -> Option<Permit> {
        let mut state = self.0 .0.lock().unwrap();
        if state.closing {
            return None;
        }
        state.active += 1;
        Some(Permit(self.clone()))
    }

    /// On the owned service main thread, call wait(std::io::stdin(), stop_listener)
    /// then return from main. No bytes are expected on this dedicated pipe.
    pub fn wait(&self, mut pipe: impl Read, stop_listener: impl FnOnce()) -> io::Result<()> {
        let result = loop {
            match pipe.read(&mut [0]) {
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Ok(0) => break Ok(()),
                Ok(_) => break Err(io::ErrorKind::InvalidData.into()),
                Err(e) => break Err(e),
            }
        };
        let (lock, idle) = &*self.0;
        lock.lock().unwrap().closing = true;
        stop_listener();
        drop(
            idle.wait_while(lock.lock().unwrap(), |s| s.active > 0)
                .unwrap(),
        );
        result
    }
}
