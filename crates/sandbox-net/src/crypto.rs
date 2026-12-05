//! Blowfish/CFB64 compatibility implementation; independently checked with OpenSSL.
use crate::Result;
use sha2::{Digest, Sha256};

pub const CLIENT_SHA: &str = "97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89";
pub fn native_seed(bytes: &[u8]) -> Result<Blowfish> {
    if format!("{:x}", Sha256::digest(bytes)) != CLIENT_SHA {
        return Err("Original 5065 cipher reference fingerprint mismatch".into());
    }
    if bytes.get(0x135a34..0x135a44) != Some(PASSWORD_KEY.as_slice()) {
        return Err("Original password-key reference mismatch".into());
    }
    let table = bytes
        .get(0x136bc0..0x136bc0 + 1042 * 4)
        .ok_or("Missing initial Blowfish constants")?;
    let mut words = [0; 1042];
    for (word, chunk) in words.iter_mut().zip(table.chunks_exact(4)) {
        *word = u32::from_le_bytes(chunk.try_into()?);
    }
    let result = Blowfish { words };
    if result.clone().keyed(&[0; 8])?.block([0; 8])
        != [0x4e, 0xf9, 0x97, 0x45, 0x61, 0x98, 0xdd, 0x78]
    {
        return Err("Original Blowfish reference check failed".into());
    }
    Ok(result)
}

pub fn bootstrap(seed: &Blowfish) -> Result<Cfb> {
    Ok(Cfb {
        cipher: seed.clone().keyed(b"DR654dt34trg4UI6")?,
        iv: [0; 8],
        index: 0,
    })
}
#[derive(Clone)]
pub struct Blowfish {
    pub words: [u32; 1042],
}
impl Blowfish {
    fn f(&self, x: u32) -> u32 {
        let b = x.to_be_bytes();
        (self.words[18 + b[0] as usize].wrapping_add(self.words[274 + b[1] as usize])
            ^ self.words[530 + b[2] as usize])
            .wrapping_add(self.words[786 + b[3] as usize])
    }
    pub fn block(&self, block: [u8; 8]) -> [u8; 8] {
        let mut left = u32::from_be_bytes(block[..4].try_into().unwrap());
        let mut right = u32::from_be_bytes(block[4..].try_into().unwrap());
        for i in 0..16 {
            left ^= self.words[i];
            right ^= self.f(left);
            std::mem::swap(&mut left, &mut right);
        }
        std::mem::swap(&mut left, &mut right);
        right ^= self.words[16];
        left ^= self.words[17];
        let mut result = [0; 8];
        result[..4].copy_from_slice(&left.to_be_bytes());
        result[4..].copy_from_slice(&right.to_be_bytes());
        result
    }
    pub fn keyed(mut self, key: &[u8]) -> Result<Self> {
        // Native BF_set_key caps at 0x48, including the 64-byte DH path.
        if key.is_empty() || key.len() > 72 {
            return Err("Invalid Blowfish key length".into());
        }
        for i in 0..18 {
            let mut word = 0;
            for j in 0..4 {
                word = (word << 8) | u32::from(key[(i * 4 + j) % key.len()]);
            }
            self.words[i] ^= word;
        }
        let mut block = [0; 8];
        for i in (0..1042).step_by(2) {
            block = self.block(block);
            self.words[i] = u32::from_be_bytes(block[..4].try_into()?);
            self.words[i + 1] = u32::from_be_bytes(block[4..].try_into()?);
        }
        Ok(self)
    }
}
pub struct Cfb {
    pub cipher: Blowfish,
    pub iv: [u8; 8],
    pub index: usize,
}
impl Cfb {
    pub fn encrypt(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            if self.index == 0 {
                self.iv = self.cipher.block(self.iv);
            }
            *byte ^= self.iv[self.index];
            self.iv[self.index] = *byte;
            self.index = (self.index + 1) & 7;
        }
    }
}

impl Cfb {
    pub fn decrypt(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            if self.index == 0 {
                self.iv = self.cipher.block(self.iv);
            }
            let encrypted = *byte;
            *byte ^= self.iv[self.index];
            self.iv[self.index] = encrypted;
            self.index = (self.index + 1) & 7;
        }
    }
}

pub struct AccountCipher {
    keys: [u8; 512],
    counter: u16,
}
impl AccountCipher {
    pub fn inverse(&mut self, bytes: &mut [u8]) {
        for b in bytes {
            *b = (*b
                ^ self.keys[(self.counter & 255) as usize]
                ^ self.keys[256 + (self.counter >> 8) as usize])
                .rotate_right(4)
                ^ 0xab;
            self.counter = self.counter.wrapping_add(1);
        }
    }
    pub fn new(ipc: bool) -> Self {
        let mut k = [0u8; 512];
        let mut x = if ipc { 126u8 } else { 157 };
        let mut y = if ipc { 211u8 } else { 98 };
        for i in 0..256 {
            k[i] = x;
            k[i + 256] = y;
            x = if ipc {
                (151u8.wrapping_add(x.wrapping_mul(18)))
                    .wrapping_mul(x)
                    .wrapping_add(25)
            } else {
                (15u8.wrapping_add(x.wrapping_mul(250)))
                    .wrapping_mul(x)
                    .wrapping_add(19)
            };
            y = if ipc {
                (81u8.wrapping_add(y.wrapping_mul(72)))
                    .wrapping_mul(y)
                    .wrapping_add(27)
            } else {
                (121u8.wrapping_sub(y.wrapping_mul(92)))
                    .wrapping_mul(y)
                    .wrapping_add(109)
            };
        }
        Self {
            keys: k,
            counter: 0,
        }
    }
    pub fn apply(&mut self, bytes: &mut [u8]) {
        for b in bytes {
            *b = (*b ^ 0xab).rotate_left(4)
                ^ self.keys[(self.counter & 255) as usize]
                ^ self.keys[256 + (self.counter >> 8) as usize];
            self.counter = self.counter.wrapping_add(1);
        }
    }
}
pub const PASSWORD_KEY: [u8; 16] = [
    0x3c, 0xdc, 0xfe, 0xe8, 0xc4, 0x54, 0xd6, 0x7e, 0x16, 0xa6, 0xf8, 0x1a, 0xe8, 0xd0, 0x38, 0xbe,
];
pub fn rc5_encrypt(key: [u8; 16], mut bytes: [u8; 16]) -> [u8; 16] {
    let mut l = [0u32; 4];
    for (i, b) in key.chunks_exact(4).enumerate() {
        l[i] = u32::from_le_bytes(b.try_into().unwrap());
    }
    let mut s = [0u32; 26];
    s[0] = 0xb7e15163;
    for i in 1..26 {
        s[i] = s[i - 1].wrapping_add(0x9e3779b9);
    }
    let (mut a, mut b, mut i, mut j) = (0u32, 0u32, 0usize, 0usize);
    for _ in 0..78 {
        a = s[i].wrapping_add(a).wrapping_add(b).rotate_left(3);
        s[i] = a;
        b = l[j]
            .wrapping_add(a)
            .wrapping_add(b)
            .rotate_left(a.wrapping_add(b));
        l[j] = b;
        i = (i + 1) % 26;
        j = (j + 1) % 4;
    }
    for block in bytes.chunks_exact_mut(8) {
        a = u32::from_le_bytes(block[..4].try_into().unwrap()).wrapping_add(s[0]);
        b = u32::from_le_bytes(block[4..].try_into().unwrap()).wrapping_add(s[1]);
        for r in 1..=12 {
            a = (a ^ b).rotate_left(b).wrapping_add(s[2 * r]);
            b = (b ^ a).rotate_left(a).wrapping_add(s[2 * r + 1]);
        }
        block[..4].copy_from_slice(&a.to_le_bytes());
        block[4..].copy_from_slice(&b.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rc5_known_answer_and_account_counter_wrap() {
        assert_eq!(
            &rc5_encrypt([0; 16], [0; 16])[..8],
            &[0x21, 0xa5, 0xdb, 0xee, 0x15, 0x4b, 0x8f, 0x6d]
        );
        let plain: Vec<u8> = (0..70000).map(|i| i as u8).collect();
        for ipc in [false, true] {
            let mut cipher = AccountCipher::new(ipc);
            let mut wire = plain.clone();
            for part in wire.chunks_mut(7) {
                cipher.inverse(part);
            }
            AccountCipher::new(ipc).apply(&mut wire);
            assert_eq!(wire, plain);
        }
        let mut known = [0; 3];
        AccountCipher::new(false).apply(&mut known);
        assert_eq!(known, [0x45, 0x48, 0x5b]);
    }
    #[test]
    fn native_key_bound_does_not_truncate_to_56_bytes() {
        let initial = Blowfish { words: [0; 1042] };
        let key: [u8; 64] = std::array::from_fn(|i| i as u8 + 1);
        assert!(initial.clone().keyed(&key).is_ok());
        assert!(initial.clone().keyed(&[1; 73]).is_err());
        assert_ne!(
            initial.clone().keyed(&key).unwrap().block([0; 8]),
            initial.keyed(&key[..56]).unwrap().block([0; 8])
        );
    }
}
