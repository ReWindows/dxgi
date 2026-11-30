//! FFI bindings for `accessibility`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@UIServiceProvider@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_struct_IServiceProvider_CComPtrBase_struct_IServiceProvider(this: *mut ATL_CComPtrBase_struct_IServiceProvider) -> () {
    let address = crate::resolve(0x10234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IServiceProvider) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ProxyFlipInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_ProxyFlipInfo_ProxyFlipInfo(this: *mut CDXGISwapChain_ProxyFlipInfo) -> () {
    let address = crate::resolve(0x25600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ProxyFlipInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ProxyWindow@@QEAA@XZ
pub unsafe fn ProxyWindow_ProxyWindow(this: *mut ProxyWindow) -> () {
    let address = crate::resolve(0x25938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAXXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_CleanupThread(this: *mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> () {
    let address = crate::resolve(0x25950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBufferDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXAEBUBACK_BUFFER_DESC@@@Z
pub unsafe fn CDXGISwapChain_ProxyFlipInfo_SetBufferDesc(this: *mut CDXGISwapChain_ProxyFlipInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3763c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ProxyFlipInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrimaryDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXPEBVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn CDXGISwapChain_ProxyFlipInfo_SetPrimaryDesc(this: *mut CDXGISwapChain_ProxyFlipInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3768c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ProxyFlipInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIServiceProvider@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IServiceProvider_CComPtr_struct_IServiceProvider(this: *mut ATL_CComPtr_struct_IServiceProvider) -> () {
    let address = crate::resolve(0x4b0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IServiceProvider) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0ProxyFlipInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_ProxyFlipInfo_ProxyFlipInfo_2() -> () {
    let address = crate::resolve(0x515b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?InitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAJXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_InitThread(this: *mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> i32 {
    let address = crate::resolve(0x58214);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyProxyWindowImpl@ProxyWindow@@AEAAXXZ
pub unsafe fn ProxyWindow_DestroyProxyWindowImpl(this: *mut ProxyWindow) -> () {
    let address = crate::resolve(0x58d5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@KAKPEAX@Z
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_WorkerThread(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5a250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxyWindowImpl@ProxyWindow@@AEAAJAEBUCreationParams@1@@Z
pub unsafe fn ProxyWindow_CreateProxyWindowImpl(this: *mut ProxyWindow, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c4c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDSRProvider@SREffectRenderPassDx12@@QEAA@XZ
pub unsafe fn SREffectRenderPassDx12_CDSRProvider_CDSRProvider(this: *mut SREffectRenderPassDx12_CDSRProvider) -> () {
    let address = crate::resolve(0x68e58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SREffectRenderPassDx12_CDSRProvider) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDSRProvider@SREffectRenderPassDx12@@IEAA@XZ
pub unsafe fn SREffectRenderPassDx12_CDSRProvider_CDSRProvider_2() -> () {
    let address = crate::resolve(0x69d18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?CacheExtensionDllPath@CDSRProvider@SREffectRenderPassDx12@@IEAAXXZ
pub unsafe fn SREffectRenderPassDx12_CDSRProvider_CacheExtensionDllPath(this: *mut SREffectRenderPassDx12_CDSRProvider) -> () {
    let address = crate::resolve(0x6c620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SREffectRenderPassDx12_CDSRProvider) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@MEAA_NXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_ShouldExitThread(this: *mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> bool {
    let address = crate::resolve(0x8abf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PromoteWindowHelper@ProxyWindow@@AEAAJPEAUHWND__@@@Z
pub unsafe fn ProxyWindow_PromoteWindowHelper(this: *mut ProxyWindow, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa7530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldExitThread@ProxyWindow@@UEAA_NXZ
pub unsafe fn ProxyWindow_ShouldExitThread(this: *mut ProxyWindow) -> bool {
    let address = crate::resolve(0xa7670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ProxyWindow) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CacheVariantInfo@CDSRProvider@SREffectRenderPassDx12@@IEAAJPEAUIDSRDevice@@@Z
pub unsafe fn SREffectRenderPassDx12_CDSRProvider_CacheVariantInfo(this: *mut SREffectRenderPassDx12_CDSRProvider, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb6bd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SREffectRenderPassDx12_CDSRProvider, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDSRDevice@CDSRProvider@SREffectRenderPassDx12@@QEAAJAEBU_LUID@@PEAUID3D12Device@@PEAPEAUIDSRDevice@@@Z
pub unsafe fn SREffectRenderPassDx12_CDSRProvider_GetDSRDevice(this: *mut SREffectRenderPassDx12_CDSRProvider, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xba200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SREffectRenderPassDx12_CDSRProvider, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSRDesc@CDSRProvider@SREffectRenderPassDx12@@QEAAJPEAUIDSRDevice@@AEBUSRSwapChainInfo@2@PEAUDSR_SUPERRES_VARIANT_DESC_INTERNAL@@PEA_N@Z
pub unsafe fn SREffectRenderPassDx12_CDSRProvider_GetSRDesc(this: *mut SREffectRenderPassDx12_CDSRProvider, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xbb064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SREffectRenderPassDx12_CDSRProvider, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

