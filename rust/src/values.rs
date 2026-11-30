//! FFI bindings for `values`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ?Clear@RtlNameValueArray@@QEAAXXZ
pub unsafe fn RtlNameValueArray_Clear(this: *mut RtlNameValueArray) -> () {
    let address = crate::resolve(0x78738);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RtlNameValueArray) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@RtlNameValueArray@@QEAAXXZ
pub unsafe fn RtlNameValueArray_Free(this: *mut RtlNameValueArray) -> () {
    let address = crate::resolve(0x787dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RtlNameValueArray) -> () = ::core::mem::transmute(address);
    f(this)
}

