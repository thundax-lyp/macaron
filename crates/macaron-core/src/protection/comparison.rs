use sha2::{Digest, Sha256};
// HMAC-SHA256 with a fixed 32-byte key. A public hash (even salted) would
// let a reader test guesses for a short masked value offline.
pub(crate) fn tag(key: &[u8; 32], data: &[u8]) -> [u8; 32] {
    let pad = |byte| {
        let mut block = [byte; 64];
        for (slot, k) in block.iter_mut().zip(key) {
            *slot ^= k;
        }
        Sha256::new().chain_update(block)
    };
    pad(0x5c)
        .chain_update(pad(0x36).chain_update(data).finalize())
        .finalize()
        .into()
}
#[test]
fn comparison_tag_matches_rfc4231_case_one() {
    // Zero padding a short HMAC key to 32 bytes preserves its block.
    let mut key = [0; 32];
    key[..20].fill(0x0b);
    assert_eq!(
        tag(&key, b"Hi There"),
        [
            0xb0, 0x34, 0x4c, 0x61, 0xd8, 0xdb, 0x38, 0x53, 0x5c, 0xa8, 0xaf, 0xce, 0xaf, 0x0b,
            0xf1, 0x2b, 0x88, 0x1d, 0xc2, 0x00, 0xc9, 0x83, 0x3d, 0xa7, 0x26, 0xe9, 0x37, 0x6c,
            0x2e, 0x32, 0xcf, 0xf7
        ]
    );
}
