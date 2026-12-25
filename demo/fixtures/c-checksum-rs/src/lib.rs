use std::ffi::{CStr, c_char};

pub mod port;

fn c_str<'a>(ptr: *const c_char) -> Option<&'a [u8]> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: the C API takes NUL-terminated strings that stay valid for the call;
    // NULL is handled above.
    Some(unsafe { CStr::from_ptr(ptr) }.to_bytes())
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn adler32(data: *const c_char) -> u32 {
    port::adler32(c_str(data))
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_adler32(data: *const c_char) -> u32 {
    port::adler32(c_str(data))
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn fnv1a(data: *const c_char) -> u32 {
    port::fnv1a(c_str(data))
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_fnv1a(data: *const c_char) -> u32 {
    port::fnv1a(c_str(data))
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn clamp(
    value: std::ffi::c_int,
    low: std::ffi::c_int,
    high: std::ffi::c_int,
) -> std::ffi::c_int {
    port::clamp(value, low, high)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_clamp(
    value: std::ffi::c_int,
    low: std::ffi::c_int,
    high: std::ffi::c_int,
) -> std::ffi::c_int {
    port::clamp(value, low, high)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn gcd(a: std::ffi::c_long, b: std::ffi::c_long) -> std::ffi::c_long {
    port::gcd(a, b)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_gcd(a: std::ffi::c_long, b: std::ffi::c_long) -> std::ffi::c_long {
    port::gcd(a, b)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn mean3(a: f64, b: f64, c: f64) -> f64 {
    port::mean3(a, b, c)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_mean3(a: f64, b: f64, c: f64) -> f64 {
    port::mean3(a, b, c)
}
