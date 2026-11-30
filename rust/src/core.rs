//! FFI bindings for `core`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$AutoHDC@PEAUHWND__@@@@QEAA@XZ
pub unsafe fn AutoHDC_struct_HWND_AutoHDC_struct_HWND(this: *mut AutoHDC_struct_HWND) -> () {
    let address = crate::resolve(0x4a9ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHDC_struct_HWND) -> () = ::core::mem::transmute(address);
    f(this)
}

