//! Cryptographic hashing and operating-system random bytes.
use sha2::{Digest, Sha256, Sha512};
pub fn sha256(input: impl AsRef<[u8]>) -> String {
    let digest = Sha256::digest(input.as_ref());
    hex(&digest)
}
pub fn sha512(input: impl AsRef<[u8]>) -> String {
    let digest = Sha512::digest(input.as_ref());
    hex(&digest)
}
pub fn secure_random_bytes(length: usize) -> Result<Vec<u8>, String> {
    if length > 1_048_576 { return Err("secure random request exceeds 1 MiB".into()); }
    let mut bytes = vec![0u8; length];
    getrandom::getrandom(&mut bytes).map_err(|error| format!("OS random generator failed: {error}"))?;
    Ok(bytes)
}
fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len()*2);
    for byte in bytes { output.push(DIGITS[(byte >> 4) as usize] as char); output.push(DIGITS[(byte & 0x0f) as usize] as char); }
    output
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hashes_known_vectors() {
        assert_eq!(sha256("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha512("abc").len(), 128);
    }
    #[test] fn secure_random_has_requested_length() {
        let bytes = secure_random_bytes(32).unwrap();
        assert_eq!(bytes.len(), 32);
    }
}
