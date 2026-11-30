//! FFI bindings for `controls`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAdapterBlocked@CDriverBlockList@@QEAA_NAEBUSAdapterDesc@@PEAPEAX@Z
pub unsafe fn CDriverBlockList_IsAdapterBlocked(this: *mut CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0xeb08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDriverBlockList@@QEAA@XZ
pub unsafe fn CDriverBlockList_CDriverBlockList() -> () {
    let address = crate::resolve(0x14810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAdapterDriverVersionBlocked@CDriverBlockList@@AEBA_NAEBUSAdapterDesc@@PEAX@Z
pub unsafe fn CDriverBlockList_IsAdapterDriverVersionBlocked(this: *const CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1d848);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryBlockListDatabase@CDriverBlockList@@AEBA_NPEBGQEAGPEAKPEAX@Z
pub unsafe fn CDriverBlockList_QueryBlockListDatabase(this: *const CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1d940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D11Texture2D@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11Texture2D_CComPtr_struct_ID3D11Texture2D(this: *mut ATL_CComPtr_struct_ID3D11Texture2D) -> () {
    let address = crate::resolve(0x43710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D11Texture2D) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandListPresent_RS5@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandListPresent_RS5_CComPtr_struct_ID3D12CommandListPresent_RS5(this: *mut ATL_CComPtr_struct_ID3D12CommandListPresent_RS5) -> () {
    let address = crate::resolve(0x43710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandListPresent_RS5) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetDisplayModeList@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplayModeList_CETWEvent_IDXGIOutput_GetDisplayModeList(this: *mut CETWEvent_IDXGIOutput_GetDisplayModeList) -> () {
    let address = crate::resolve(0x4c654);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetDisplayModeList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDriverBlockList@@QEAA@XZ
pub unsafe fn CDriverBlockList_CDriverBlockList_2(this: *mut CDriverBlockList) -> () {
    let address = crate::resolve(0x54eb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDriverBlockList) -> () = ::core::mem::transmute(address);
    f(this)
}

