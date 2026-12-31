use macaron_runtime::assets::{Position, ReadFailure, Uploads};
pub(super) struct Empty;
impl Uploads for Empty {
    fn authorized(&self, _: &Position, _: &str) -> bool {
        false
    }
    fn read(&mut self, _: &Position, _: &str, _: usize) -> Result<Vec<u8>, ReadFailure> {
        unreachable!()
    }
}
