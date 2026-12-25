#![forbid(unsafe_code)]

use std::ffi::{c_int, c_long};

const MOD_ADLER: u32 = 65521;

pub fn adler32(data: Option<&[u8]>) -> u32 {
    let Some(data) = data else { return 0 };
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

pub fn fnv1a(data: Option<&[u8]>) -> u32 {
    let mut hash: u32 = 2_166_136_261;
    for &byte in data.unwrap_or_default() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash
}

pub fn clamp(value: c_int, low: c_int, high: c_int) -> c_int {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

pub fn gcd(a: c_long, b: c_long) -> c_long {
    let (mut a, mut b) = (
        if a < 0 { a.wrapping_neg() } else { a },
        if b < 0 { b.wrapping_neg() } else { b },
    );
    while b != 0 {
        let t = a.wrapping_rem(b);
        a = b;
        b = t;
    }
    a
}

pub fn mean3(a: f64, b: f64, c: f64) -> f64 {
    (a + b + c) / 3.0
}
