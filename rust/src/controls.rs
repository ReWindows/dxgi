//! FFI bindings for `controls`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAdapterDriverVersionBlocked@CDriverBlockList@@AEBA_NAEBUSAdapterDesc@@PEAX@Z
pub unsafe fn CDriverBlockList_IsAdapterDriverVersionBlocked(this: *const CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryBlockListDatabase@CDriverBlockList@@AEBA_NPEBGQEAGPEAKPEAX@Z
pub unsafe fn CDriverBlockList_QueryBlockListDatabase(this: *const CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAdapterBlocked@CDriverBlockList@@QEAA_NAEBUSAdapterDesc@@PEAPEAX@Z
pub unsafe fn CDriverBlockList_IsAdapterBlocked(this: *mut CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x10408);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D11RenderTargetView@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D11RenderTargetView_CComPtrBase_struct_ID3D11RenderTargetView(this: *mut ATL_CComPtrBase_struct_ID3D11RenderTargetView) -> () {
    let address = crate::resolve(0x1794c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D11RenderTargetView) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D11ShaderResourceView@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D11ShaderResourceView_CComPtrBase_struct_ID3D11ShaderResourceView(this: *mut ATL_CComPtrBase_struct_ID3D11ShaderResourceView) -> () {
    let address = crate::resolve(0x1794c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D11ShaderResourceView) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D11Texture2D@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D11Texture2D_CComPtrBase_struct_ID3D11Texture2D(this: *mut ATL_CComPtrBase_struct_ID3D11Texture2D) -> () {
    let address = crate::resolve(0x1794c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D11Texture2D) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D11Texture3D@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D11Texture3D_CComPtrBase_struct_ID3D11Texture3D(this: *mut ATL_CComPtrBase_struct_ID3D11Texture3D) -> () {
    let address = crate::resolve(0x1794c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D11Texture3D) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D12CommandListPresent_RS5@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D12CommandListPresent_RS5_CComPtrBase_struct_ID3D12CommandListPresent_RS5(this: *mut ATL_CComPtrBase_struct_ID3D12CommandListPresent_RS5) -> () {
    let address = crate::resolve(0x1794c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D12CommandListPresent_RS5) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D12GraphicsCommandList@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D12GraphicsCommandList_CComPtrBase_struct_ID3D12GraphicsCommandList(this: *mut ATL_CComPtrBase_struct_ID3D12GraphicsCommandList) -> () {
    let address = crate::resolve(0x1794c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D12GraphicsCommandList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CPaperWhiteBrightnessListener@@AEAA@XZ
pub unsafe fn CPaperWhiteBrightnessListener_CPaperWhiteBrightnessListener() -> () {
    let address = crate::resolve(0x22a28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UID3D11Texture2D@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11Texture2D_CComPtr_struct_ID3D11Texture2D() -> () {
    let address = crate::resolve(0x233a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPaperWhiteBrightnessListener@@AEAA@XZ
pub unsafe fn CPaperWhiteBrightnessListener_CPaperWhiteBrightnessListener_2(this: *mut CPaperWhiteBrightnessListener) -> () {
    let address = crate::resolve(0x2362c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPaperWhiteBrightnessListener) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D11Texture2D@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11Texture2D_CComPtr_struct_ID3D11Texture2D_2(this: *mut ATL_CComPtr_struct_ID3D11Texture2D) -> () {
    let address = crate::resolve(0x522c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D11Texture2D) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandListPresent_RS5@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandListPresent_RS5_CComPtr_struct_ID3D12CommandListPresent_RS5(this: *mut ATL_CComPtr_struct_ID3D12CommandListPresent_RS5) -> () {
    let address = crate::resolve(0x522c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandListPresent_RS5) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetDisplayModeList@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplayModeList_CETWEvent_IDXGIOutput_GetDisplayModeList(this: *mut CETWEvent_IDXGIOutput_GetDisplayModeList) -> () {
    let address = crate::resolve(0x5b11c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetDisplayModeList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDriverBlockList@@QEAA@XZ
pub unsafe fn CDriverBlockList_CDriverBlockList(this: *mut CDriverBlockList) -> () {
    let address = crate::resolve(0x62eb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDriverBlockList) -> () = ::core::mem::transmute(address);
    f(this)
}

