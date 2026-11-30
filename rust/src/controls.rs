//! FFI bindings for `controls`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D11RenderTargetView@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D11RenderTargetView_CComPtrBase_struct_ID3D11RenderTargetView(this: *mut ATL_CComPtrBase_struct_ID3D11RenderTargetView) -> () {
    let address = crate::resolve(0x28f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D11RenderTargetView) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D11ShaderResourceView@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D11ShaderResourceView_CComPtrBase_struct_ID3D11ShaderResourceView(this: *mut ATL_CComPtrBase_struct_ID3D11ShaderResourceView) -> () {
    let address = crate::resolve(0x28f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D11ShaderResourceView) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D11Texture2D@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D11Texture2D_CComPtrBase_struct_ID3D11Texture2D(this: *mut ATL_CComPtrBase_struct_ID3D11Texture2D) -> () {
    let address = crate::resolve(0x28f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D11Texture2D) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D11Texture3D@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D11Texture3D_CComPtrBase_struct_ID3D11Texture3D(this: *mut ATL_CComPtrBase_struct_ID3D11Texture3D) -> () {
    let address = crate::resolve(0x28f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D11Texture3D) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D12CommandListPresent_RS5@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D12CommandListPresent_RS5_CComPtrBase_struct_ID3D12CommandListPresent_RS5(this: *mut ATL_CComPtrBase_struct_ID3D12CommandListPresent_RS5) -> () {
    let address = crate::resolve(0x28f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D12CommandListPresent_RS5) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UID3D12GraphicsCommandList@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_ID3D12GraphicsCommandList_CComPtrBase_struct_ID3D12GraphicsCommandList(this: *mut ATL_CComPtrBase_struct_ID3D12GraphicsCommandList) -> () {
    let address = crate::resolve(0x28f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_ID3D12GraphicsCommandList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CPaperWhiteBrightnessListener@@AEAA@XZ
pub unsafe fn CPaperWhiteBrightnessListener_CPaperWhiteBrightnessListener() -> () {
    let address = crate::resolve(0xa858);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAdapterBlocked@CDriverBlockList@@QEAA_NAEBUSAdapterDesc@@PEAPEAX@Z
pub unsafe fn CDriverBlockList_IsAdapterBlocked(this: *mut CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x126fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D11Texture2D@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11Texture2D_CComPtr_struct_ID3D11Texture2D(this: *mut ATL_CComPtr_struct_ID3D11Texture2D) -> () {
    let address = crate::resolve(0x16090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D11Texture2D) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandListPresent_RS5@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandListPresent_RS5_CComPtr_struct_ID3D12CommandListPresent_RS5(this: *mut ATL_CComPtr_struct_ID3D12CommandListPresent_RS5) -> () {
    let address = crate::resolve(0x16090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandListPresent_RS5) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPaperWhiteBrightnessListener@@AEAA@XZ
pub unsafe fn CPaperWhiteBrightnessListener_CPaperWhiteBrightnessListener_2(this: *mut CPaperWhiteBrightnessListener) -> () {
    let address = crate::resolve(0x1e604);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPaperWhiteBrightnessListener) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetDisplayModeList@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplayModeList_CETWEvent_IDXGIOutput_GetDisplayModeList(this: *mut CETWEvent_IDXGIOutput_GetDisplayModeList) -> () {
    let address = crate::resolve(0x575ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetDisplayModeList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDriverBlockList@@QEAA@XZ
pub unsafe fn CDriverBlockList_CDriverBlockList(this: *mut CDriverBlockList) -> () {
    let address = crate::resolve(0x5fedc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDriverBlockList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAdapterDriverVersionBlocked@CDriverBlockList@@AEBA_NAEBUSAdapterDesc@@PEAX@Z
pub unsafe fn CDriverBlockList_IsAdapterDriverVersionBlocked(this: *const CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x61e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryBlockListDatabase@CDriverBlockList@@AEBA_NPEBGQEAGPEAKPEAX@Z
pub unsafe fn CDriverBlockList_QueryBlockListDatabase(this: *const CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x621fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$unique_refcntptr@UID3D11Texture2D@@$0A@@@QEAA@XZ
pub unsafe fn unique_refcntptr_struct_ID3D11Texture2D__0_unique_refcntptr_struct_ID3D11Texture2D__0(this: *mut unique_refcntptr_struct_ID3D11Texture2D__0) -> () {
    let address = crate::resolve(0x8d788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_refcntptr_struct_ID3D11Texture2D__0) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$unique_refcntptr@UID3D11RenderTargetView@@$0A@@@QEAAPEAUID3D11RenderTargetView@@AEAV?$CComPtr@UID3D11RenderTargetView@@@ATL@@@Z
pub unsafe fn unique_refcntptr_struct_ID3D11RenderTargetView__0_operator(this: *mut unique_refcntptr_struct_ID3D11RenderTargetView__0, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x93c4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_refcntptr_struct_ID3D11RenderTargetView__0, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$unique_refcntptr@UID3D11ShaderResourceView@@$0A@@@QEAAPEAUID3D11ShaderResourceView@@AEAV?$CComPtr@UID3D11ShaderResourceView@@@ATL@@@Z
pub unsafe fn unique_refcntptr_struct_ID3D11ShaderResourceView__0_operator(this: *mut unique_refcntptr_struct_ID3D11ShaderResourceView__0, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x93d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_refcntptr_struct_ID3D11ShaderResourceView__0, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$unique_refcntptr@UID3D11Texture2D@@$0A@@@QEAAPEAUID3D11Texture2D@@PEAU1@@Z
pub unsafe fn unique_refcntptr_struct_ID3D11Texture2D__0_operator(this: *mut unique_refcntptr_struct_ID3D11Texture2D__0, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x93d44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_refcntptr_struct_ID3D11Texture2D__0, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$unique_refcntptr@UID3D11Texture3D@@$0A@@@QEAAPEAUID3D11Texture3D@@AEAV?$CComPtr@UID3D11Texture3D@@@ATL@@@Z
pub unsafe fn unique_refcntptr_struct_ID3D11Texture3D__0_operator(this: *mut unique_refcntptr_struct_ID3D11Texture3D__0, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x93d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_refcntptr_struct_ID3D11Texture3D__0, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterCallback@CPaperWhiteBrightnessListener@@AEAAXK@Z
pub unsafe fn CPaperWhiteBrightnessListener_UnregisterCallback(this: *mut CPaperWhiteBrightnessListener, p0: u32) -> () {
    let address = crate::resolve(0x9628c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPaperWhiteBrightnessListener, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

