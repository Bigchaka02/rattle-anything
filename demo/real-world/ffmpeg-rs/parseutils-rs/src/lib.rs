pub mod port;

use std::ffi::c_char;

mod __rattle_anything_c_abi {
    use std::ffi::{CStr, c_char};

    pub(super) fn c_str<'a>(ptr: *const c_char) -> Option<&'a [u8]> {
        if ptr.is_null() {
            return None;
        }

        // SAFETY: the C API takes NUL-terminated strings that stay valid for the call;
        // NULL is handled above.
        Some(unsafe { CStr::from_ptr(ptr) }.to_bytes())
    }

    pub(super) fn bytes_mut<'a>(ptr: *mut u8, len: usize) -> &'a mut [u8] {
        if ptr.is_null() || len == 0 {
            return &mut [];
        }

        // SAFETY: the C API passes `len` writable bytes at `ptr`, used by nothing else during the
        // call; NULL is handled above.
        unsafe { std::slice::from_raw_parts_mut(ptr, len) }
    }

    pub(super) fn out<'a, T>(ptr: *mut T) -> Option<&'a mut T> {
        // SAFETY: the C API passes NULL or a valid, aligned pointer used by nothing else
        // during the call.
        unsafe { ptr.as_mut() }
    }

    pub(super) fn len<T: TryInto<usize>>(n: T) -> usize {
        n.try_into().unwrap_or(0)
    }
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_parse_video_size(
    width_ptr: *mut std::ffi::c_int,
    height_ptr: *mut std::ffi::c_int,
    str: *const c_char,
) -> std::ffi::c_int {
    port::av_parse_video_size(
        crate::__rattle_anything_c_abi::out(width_ptr),
        crate::__rattle_anything_c_abi::out(height_ptr),
        crate::__rattle_anything_c_abi::c_str(str),
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_parse_video_size(
    width_ptr: *mut std::ffi::c_int,
    height_ptr: *mut std::ffi::c_int,
    str: *const c_char,
) -> std::ffi::c_int {
    port::av_parse_video_size(
        crate::__rattle_anything_c_abi::out(width_ptr),
        crate::__rattle_anything_c_abi::out(height_ptr),
        crate::__rattle_anything_c_abi::c_str(str),
    )
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_find_info_tag(
    arg: *mut std::ffi::c_char,
    arg_size: std::ffi::c_int,
    tag1: *const c_char,
    info: *const c_char,
) -> std::ffi::c_int {
    port::av_find_info_tag(
        crate::__rattle_anything_c_abi::bytes_mut(
            arg.cast::<u8>(),
            crate::__rattle_anything_c_abi::len(arg_size),
        ),
        crate::__rattle_anything_c_abi::c_str(tag1),
        crate::__rattle_anything_c_abi::c_str(info),
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_find_info_tag(
    arg: *mut std::ffi::c_char,
    arg_size: std::ffi::c_int,
    tag1: *const c_char,
    info: *const c_char,
) -> std::ffi::c_int {
    port::av_find_info_tag(
        crate::__rattle_anything_c_abi::bytes_mut(
            arg.cast::<u8>(),
            crate::__rattle_anything_c_abi::len(arg_size),
        ),
        crate::__rattle_anything_c_abi::c_str(tag1),
        crate::__rattle_anything_c_abi::c_str(info),
    )
}
