//! Storage service credentials only.
use crate::credential::{Result, System, Target, Vault};
use std::{cell::RefCell, rc::Rc};
thread_local! {
    static STORE:RefCell<Rc<dyn Vault>>=RefCell::new(Rc::new(System));
}
struct Reset<T: 'static>(&'static std::thread::LocalKey<RefCell<T>>, Option<T>);
impl<T> Drop for Reset<T> {
    fn drop(&mut self) {
        self.0.replace(self.1.take().unwrap());
    }
}
/// Inject a credential adapter for a synchronous host, including isolated tests.
pub fn with_store<T>(store: Rc<dyn Vault>, run: impl FnOnce() -> T) -> T {
    let _guard = Reset(&STORE, Some(STORE.replace(store)));
    run()
}
pub(crate) fn credential(t: &Target) -> Result<Vec<u8>> {
    STORE.with_borrow(|store| store.read(t)?.ok_or(crate::credential::MISSING))
}
