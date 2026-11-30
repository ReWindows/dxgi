//! FFI bindings for `accessibility`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAXXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_CleanupThread(this: *mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> () {
    let address = crate::resolve(0x18710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0ProxyFlipInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_ProxyFlipInfo_ProxyFlipInfo() -> () {
    let address = crate::resolve(0x190d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@MEAA_NXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_ShouldExitThread(this: *mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> bool {
    let address = crate::resolve(0x197b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ProxyWindow@@QEAA@XZ
pub unsafe fn ProxyWindow_ProxyWindow(this: *mut ProxyWindow) -> () {
    let address = crate::resolve(0x35928);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ProxyFlipInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_ProxyFlipInfo_ProxyFlipInfo_2(this: *mut CDXGISwapChain_ProxyFlipInfo) -> () {
    let address = crate::resolve(0x35a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ProxyFlipInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxyWindow@ProxyWindow@@QEAAXAEBUtagRECT@@@Z
pub unsafe fn ProxyWindow_CreateProxyWindow(this: *mut ProxyWindow, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5f340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxyWindowImpl@ProxyWindow@@AEAAXAEBUtagRECT@@@Z
pub unsafe fn ProxyWindow_CreateProxyWindowImpl(this: *mut ProxyWindow, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5f3cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAJXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_InitThread(this: *mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> i32 {
    let address = crate::resolve(0x5f52c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldExitThread@ProxyWindow@@UEAA_NXZ
pub unsafe fn ProxyWindow_ShouldExitThread(this: *mut ProxyWindow) -> bool {
    let address = crate::resolve(0x5f630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@KAKPEAX@Z
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_WorkerThread(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5f640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

