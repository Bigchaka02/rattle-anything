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
pub extern "C" fn count_words(s: *const c_char) -> usize {
    port::count_words(c_str(s))
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_count_words(s: *const c_char) -> usize {
    port::count_words(c_str(s))
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn vowels(s: *const c_char) -> std::ffi::c_int {
    port::vowels(c_str(s))
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_vowels(s: *const c_char) -> std::ffi::c_int {
    port::vowels(c_str(s))
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn is_palindrome(s: *const c_char) -> bool {
    port::is_palindrome(c_str(s))
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_is_palindrome(s: *const c_char) -> bool {
    port::is_palindrome(c_str(s))
}
