//! SHA-256 and the key's signature, both by Windows' own (CNG): nothing of ours to be wrong in what everything rests on.
#![allow(unsafe_code)] // (Windows' own sums, had by their calls alone.)
use std::io::{self, Write};
use std::path::Path;

use windows::Win32::Security::Cryptography::{
    BCRYPT_ALG_HANDLE, BCRYPT_ECCPUBLIC_BLOB, BCRYPT_ECDSA_P256_ALG_HANDLE, BCRYPT_ECDSA_PUBLIC_P256_MAGIC, BCRYPT_FLAGS, BCRYPT_HASH_HANDLE, BCRYPT_KEY_HANDLE, BCRYPT_SHA256_ALG_HANDLE,
    BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptCreateHash, BCryptDestroyHash, BCryptDestroyKey, BCryptFinishHash, BCryptGenRandom, BCryptHashData, BCryptImportKeyPair, BCryptVerifySignature,
};

const SHA256: BCRYPT_ALG_HANDLE = BCRYPT_SHA256_ALG_HANDLE;

/// A sum as what it is of is written to it.
pub struct Sum(BCRYPT_HASH_HANDLE);
impl Default for Sum {
    fn default() -> Sum {
        Sum::new()
    }
}
impl Sum {
    pub fn new() -> Sum {
        let mut h = BCRYPT_HASH_HANDLE::default();
        // SAFETY: `h` outlives the call, which writes it; Windows keeps the sum's own memory.
        let _ = unsafe { BCryptCreateHash(SHA256, &mut h, None, None, 0) };
        Sum(h)
    }
    fn bytes(&mut self) -> [u8; 32] {
        let mut out = [0; 32];
        // SAFETY: the sum is this one's own, not yet ended. (One never begun gives an error, and zeros: no file's sum.)
        let _ = unsafe { BCryptFinishHash(self.0, &mut out, 0) };
        out
    }
    /// As the lists write it.
    pub fn done(mut self) -> String {
        written(&self.bytes())
    }
}
impl Write for Sum {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        // SAFETY: the sum is this one's own; the bytes are only read.
        unsafe { BCryptHashData(self.0, bytes, 0) }.ok().map_err(io::Error::other)?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl Drop for Sum {
    fn drop(&mut self) {
        // SAFETY: made by `new`, let go of once.
        let _ = unsafe { BCryptDestroyHash(self.0) };
    }
}

fn written(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
/// 256 bits by chance, Windows' own, written as a sum is.
pub fn chance() -> Option<String> {
    let mut all = [0; 32];
    // SAFETY: `all` outlives the call, which writes it.
    unsafe { BCryptGenRandom(None, &mut all, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.is_ok().then(|| written(&all))
}
pub fn of(bytes: &[u8]) -> String {
    let mut s = Sum::new();
    s.write_all(bytes).ok();
    s.done()
}
pub fn of_file(path: &Path) -> io::Result<String> {
    let mut s = Sum::new();
    io::copy(&mut std::fs::File::open(path)?, &mut s)?;
    Ok(s.done())
}

/// Whether the key whose public half this is (`releases.pub`: a P-256 key, DER, in base 64) signed this very text.
pub fn signed(text: &str, signature: &str, key: &str) -> bool {
    let (Some(signature), Some(key)) = (base64(signature), base64(key.trim())) else { return false };
    // (Such a file is 26 bytes that say what it is, then 4 and the point's two halves.)
    let Some(point) = key.len().checked_sub(65).map(|k| &key[k..]).filter(|p| p[0] == 4 && key.len() == 91) else { return false };
    if signature.len() != 64 {
        return false;
    }
    let mut blob = Vec::with_capacity(72);
    blob.extend(BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes());
    blob.extend(32u32.to_le_bytes());
    blob.extend(&point[1..]);
    let mut sum = Sum::new();
    if sum.write_all(text.as_bytes()).is_err() {
        return false;
    }
    let sum = sum.bytes();
    let mut k = BCRYPT_KEY_HANDLE::default();
    // SAFETY: `k` outlives the call, which writes it only where it says it did; the bytes are only read.
    if unsafe { BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, None, BCRYPT_ECCPUBLIC_BLOB, &mut k, &blob, 0) }.is_err() {
        return false;
    }
    // SAFETY: the key was just made, and is let go of once, after its only use.
    unsafe {
        let good = BCryptVerifySignature(k, None, &sum, &signature, BCRYPT_FLAGS(0)).is_ok();
        let _ = BCryptDestroyKey(k);
        good
    }
}

/// None, if it is no such text.
fn base64(text: &str) -> Option<Vec<u8>> {
    let digits = text.trim_end_matches('=');
    if !text.len().is_multiple_of(4) || text.len() - digits.len() > 2 {
        return None;
    }
    let mut out = Vec::with_capacity(digits.len() * 3 / 4);
    let (mut held, mut bits) = (0u32, 0);
    for b in digits.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        held = held << 6 | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits) as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sum_is_the_one_everybody_has() {
        assert_eq!(of(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(of(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }
    #[test]
    fn letters_are_bytes_again() {
        assert_eq!((base64("aGVsbG8="), base64("aGVsbG8h"), base64("")), (Some(b"hello".to_vec()), Some(b"hello!".to_vec()), Some(vec![])));
        assert_eq!((base64("aGVsbG8"), base64("a*VsbG8="), base64("a===")), (None, None, None));
    }
    #[test]
    fn what_is_no_key_signs_nothing() {
        for key in ["", "AAAA", "not a key at all"] {
            assert!(!signed("x", &"A".repeat(88), key));
        }
    }
}
