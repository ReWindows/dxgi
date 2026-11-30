//! FFI bindings for `accessibility`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UIServiceProvider@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_IServiceProvider_CComPtrBase_struct_IServiceProvider(this: *mut ATL_CComPtrBase_struct_IServiceProvider) -> () {
    let address = crate::resolve(0x147c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IServiceProvider) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIServiceProvider@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IServiceProvider_CComPtr_struct_IServiceProvider(this: *mut ATL_CComPtr_struct_IServiceProvider) -> () {
    let address = crate::resolve(0x15c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IServiceProvider) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0ProxyFlipInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_ProxyFlipInfo_ProxyFlipInfo() -> () {
    let address = crate::resolve(0x18140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ProxyFlipInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_ProxyFlipInfo_ProxyFlipInfo_2(this: *mut CDXGISwapChain_ProxyFlipInfo) -> () {
    let address = crate::resolve(0x1a4dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ProxyFlipInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAXXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_CleanupThread(this: *mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> () {
    let address = crate::resolve(0x1d168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@MEAA_NXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_ShouldExitThread(this: *mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> bool {
    let address = crate::resolve(0x20550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBufferDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXAEBUBACK_BUFFER_DESC@@@Z
pub unsafe fn CDXGISwapChain_ProxyFlipInfo_SetBufferDesc(this: *mut CDXGISwapChain_ProxyFlipInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x75464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ProxyFlipInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrimaryDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXPEBVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn CDXGISwapChain_ProxyFlipInfo_SetPrimaryDesc(this: *mut CDXGISwapChain_ProxyFlipInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x75e08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ProxyFlipInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ProxyWindow@@QEAA@XZ
pub unsafe fn ProxyWindow_ProxyWindow(this: *mut ProxyWindow) -> () {
    let address = crate::resolve(0x854b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxyWindowImpl@ProxyWindow@@AEAAJAEBUCreationParams@1@@Z
pub unsafe fn ProxyWindow_CreateProxyWindowImpl(this: *mut ProxyWindow, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x855ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyProxyWindowImpl@ProxyWindow@@AEAAXXZ
pub unsafe fn ProxyWindow_DestroyProxyWindowImpl(this: *mut ProxyWindow) -> () {
    let address = crate::resolve(0x85864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAJXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_InitThread(this: *mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> i32 {
    let address = crate::resolve(0x8593c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PromoteWindowHelper@ProxyWindow@@AEAAJPEAUHWND__@@@Z
pub unsafe fn ProxyWindow_PromoteWindowHelper(this: *mut ProxyWindow, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x85a4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldExitThread@ProxyWindow@@UEAA_NXZ
pub unsafe fn ProxyWindow_ShouldExitThread(this: *mut ProxyWindow) -> bool {
    let address = crate::resolve(0x85cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@KAKPEAX@Z
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_WorkerThread(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x85d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

