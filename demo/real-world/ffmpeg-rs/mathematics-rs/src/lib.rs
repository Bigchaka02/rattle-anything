pub mod port;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AVRational {
    pub num: std::ffi::c_int,
    pub den: std::ffi::c_int,
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_gcd(a: i64, b: i64) -> i64 {
    port::av_gcd(a, b)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_gcd(a: i64, b: i64) -> i64 {
    port::av_gcd(a, b)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_rescale_rnd(a: i64, b: i64, c: i64, rnd: std::ffi::c_int) -> i64 {
    port::av_rescale_rnd(a, b, c, rnd)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_rescale_rnd(
    a: i64,
    b: i64,
    c: i64,
    rnd: std::ffi::c_int,
) -> i64 {
    port::av_rescale_rnd(a, b, c, rnd)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_rescale(a: i64, b: i64, c: i64) -> i64 {
    port::av_rescale(a, b, c)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_rescale(a: i64, b: i64, c: i64) -> i64 {
    port::av_rescale(a, b, c)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_rescale_q_rnd(
    a: i64,
    bq: AVRational,
    cq: AVRational,
    rnd: std::ffi::c_int,
) -> i64 {
    port::av_rescale_q_rnd(a, bq, cq, rnd)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_rescale_q_rnd(
    a: i64,
    bq: AVRational,
    cq: AVRational,
    rnd: std::ffi::c_int,
) -> i64 {
    port::av_rescale_q_rnd(a, bq, cq, rnd)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_rescale_q(a: i64, bq: AVRational, cq: AVRational) -> i64 {
    port::av_rescale_q(a, bq, cq)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_rescale_q(a: i64, bq: AVRational, cq: AVRational) -> i64 {
    port::av_rescale_q(a, bq, cq)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_compare_mod(a: u64, b: u64, r#mod: u64) -> i64 {
    port::av_compare_mod(a, b, r#mod)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_compare_mod(a: u64, b: u64, r#mod: u64) -> i64 {
    port::av_compare_mod(a, b, r#mod)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_bessel_i0(x: f64) -> f64 {
    port::av_bessel_i0(x)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_bessel_i0(x: f64) -> f64 {
    port::av_bessel_i0(x)
}
