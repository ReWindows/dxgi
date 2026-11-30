//! FFI bindings for `layouts`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D11InputLayout@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D11InputLayout_CComPtrBase_struct_ID3D11InputLayout(this: *mut ATL_CComPtrBase_struct_ID3D11InputLayout) -> () {
    let address = crate::resolve(0x133fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D11InputLayout) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAA@XZ
pub unsafe fn unique_refcntptr_struct_ID3D11InputLayout__0_unique_refcntptr_struct_ID3D11InputLayout__0(this: *mut unique_refcntptr_struct_ID3D11InputLayout__0) -> () {
    let address = crate::resolve(0x6e2a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_refcntptr_struct_ID3D11InputLayout__0) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAAPEAUID3D11InputLayout@@PEAU1@@Z
pub unsafe fn unique_refcntptr_struct_ID3D11InputLayout__0_operator(this: *mut unique_refcntptr_struct_ID3D11InputLayout__0, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x71bb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_refcntptr_struct_ID3D11InputLayout__0, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAAPEAUID3D11InputLayout@@AEAV?$CComPtr@UID3D11InputLayout@@@ATL@@@Z
pub unsafe fn unique_refcntptr_struct_ID3D11InputLayout__0_operator_2(this: *mut unique_refcntptr_struct_ID3D11InputLayout__0, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xb10e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_refcntptr_struct_ID3D11InputLayout__0, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

