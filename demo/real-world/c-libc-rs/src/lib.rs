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
pub extern "C" fn parse_long(text: *const c_char, base: std::ffi::c_int) -> std::ffi::c_long {
    port::parse_long(c_str(text), base)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_parse_long(
    text: *const c_char,
    base: std::ffi::c_int,
) -> std::ffi::c_long {
    port::parse_long(c_str(text), base)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn parse_int(text: *const c_char) -> std::ffi::c_int {
    port::parse_int(c_str(text))
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_parse_int(text: *const c_char) -> std::ffi::c_int {
    port::parse_int(c_str(text))
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn parse_double(text: *const c_char) -> f64 {
    port::parse_double(c_str(text))
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_parse_double(text: *const c_char) -> f64 {
    port::parse_double(c_str(text))
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn span(text: *const c_char, accept: *const c_char) -> usize {
    port::span(c_str(text), c_str(accept))
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_span(text: *const c_char, accept: *const c_char) -> usize {
    port::span(c_str(text), c_str(accept))
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn compare(a: *const c_char, b: *const c_char) -> std::ffi::c_int {
    port::compare(c_str(a), c_str(b))
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_compare(a: *const c_char, b: *const c_char) -> std::ffi::c_int {
    port::compare(c_str(a), c_str(b))
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn is_alpha(c: std::ffi::c_int) -> std::ffi::c_int {
    port::is_alpha(c)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_is_alpha(c: std::ffi::c_int) -> std::ffi::c_int {
    port::is_alpha(c)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn is_space(c: std::ffi::c_int) -> std::ffi::c_int {
    port::is_space(c)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_is_space(c: std::ffi::c_int) -> std::ffi::c_int {
    port::is_space(c)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn is_punct(c: std::ffi::c_int) -> std::ffi::c_int {
    port::is_punct(c)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_is_punct(c: std::ffi::c_int) -> std::ffi::c_int {
    port::is_punct(c)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn to_upper(c: std::ffi::c_int) -> std::ffi::c_int {
    port::to_upper(c)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_to_upper(c: std::ffi::c_int) -> std::ffi::c_int {
    port::to_upper(c)
}
