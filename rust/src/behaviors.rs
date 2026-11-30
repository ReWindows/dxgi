//! FFI bindings for `behaviors`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ?ResolutionExceedsLimit@DetourBehaviors@@QEAA_NII@Z
pub unsafe fn DetourBehaviors_ResolutionExceedsLimit(this: *mut DetourBehaviors, p0: u32, p1: u32) -> bool {
    let address = crate::resolve(0x72468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DetourBehaviors, u32, u32) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

