//! FFI bindings for `layouts`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D11InputLayout@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D11InputLayout_CComPtrBase_struct_ID3D11InputLayout(this: *mut ATL_CComPtrBase_struct_ID3D11InputLayout) -> () {
    let address = crate::resolve(0x1794c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D11InputLayout) -> () = ::core::mem::transmute(address);
    f(this)
}

