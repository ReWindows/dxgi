//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
    /// CFunc | PE Export | ABI __cdecl | ?ApplyCompatResolutionQuirking@@YAXPEAI0@Z
    #[link_name = "?ApplyCompatResolutionQuirking@@YAXPEAI0@Z"]
    pub fn ApplyCompatResolutionQuirking(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ();

    /// CFunc | PE Export | ABI __cdecl | ?CompatValue@@YAHPEBDPEA_K@Z
    #[link_name = "?CompatValue@@YAHPEBDPEA_K@Z"]
    pub fn CompatValue(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?CompatString@@YAHPEBDPEA_KPEAD_N@Z
    #[link_name = "?CompatString@@YAHPEBDPEA_KPEAD_N@Z"]
    pub fn CompatString(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool) -> i32;

    /// Dtor | PE Export | ABI __cdecl | ??1?$CUseCountedObjectRootEx@UILockOwner@@@@QEAA@XZ
    #[link_name = "??1?$CUseCountedObjectRootEx@UILockOwner@@@@QEAA@XZ"]
    pub fn CUseCountedObjectRootEx_struct_ILockOwner_CUseCountedObjectRootEx_struct_ILockOwner(this: *mut CUseCountedObjectRootEx_struct_ILockOwner) -> ();

    /// Dtor | PE Export | ABI __cdecl | ??1CDXGIEnumeratedMode@@QEAA@XZ
    #[link_name = "??1CDXGIEnumeratedMode@@QEAA@XZ"]
    pub fn CDXGIEnumeratedMode_CDXGIEnumeratedMode(this: *mut CDXGIEnumeratedMode) -> ();

    /// Dtor | PE Export | ABI __cdecl | ??1CDXGIModeDesc@@QEAA@XZ
    #[link_name = "??1CDXGIModeDesc@@QEAA@XZ"]
    pub fn CDXGIModeDesc_CDXGIModeDesc(this: *mut CDXGIModeDesc) -> ();

    /// Dtor | PE Export | ABI __cdecl | ??1SGuid@@QEAA@XZ
    #[link_name = "??1SGuid@@QEAA@XZ"]
    pub fn SGuid_SGuid(this: *mut SGuid) -> ();

    /// Operator | PE Export | ABI __cdecl | ??3@YAXPEAX0@Z
    #[link_name = "??3@YAXPEAX0@Z"]
    pub fn operator_delete_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ();

    /// Method | PE Export | ABI __cdecl | ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ
    #[link_name = "?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"]
    pub fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_LUCBeginLayerDestruction(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> ();

    /// Method | PE Export | ABI __cdecl | ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ
    #[link_name = "?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ"]
    pub fn CMTUseCountedObject_class_CDXGISwapChain_LUCBeginLayerDestruction(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> ();

    /// Method | PE Export | ABI __cdecl | ?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ
    #[link_name = "?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ"]
    pub fn CPublicUseCountWatcher_UCDestroy(this: *mut CPublicUseCountWatcher) -> ();

    /// Method | PE Export | ABI __cdecl | ?Unmap@CSourceBitsDIBSection@@UEAAXXZ
    #[link_name = "?Unmap@CSourceBitsDIBSection@@UEAAXXZ"]
    pub fn CSourceBitsDIBSection_Unmap(this: *mut CSourceBitsDIBSection) -> ();

    /// Accessor | PE Export | ABI __cdecl | ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEA_K@Z
    #[link_name = "?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetDDIHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJPEA_K@Z
    #[link_name = "?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_GetDDIHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEA_K@Z
    #[link_name = "?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetSharedHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJPEA_K@Z
    #[link_name = "?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_GetSharedHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEAI@Z
    #[link_name = "?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEAI@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetUsage(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJPEAI@Z
    #[link_name = "?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJPEAI@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_GetUsage(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ
    #[link_name = "?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ"]
    pub fn CDXGIAdapter_GetRdpAdapter(this: *mut CDXGIAdapter) -> *mut ::core::ffi::c_void;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ"]
    pub fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_LUCCompleteLayerConstruction(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJXZ"]
    pub fn CMTUseCountedObject_class_CDXGISwapChain_LUCCompleteLayerConstruction(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?PIXBeginCapture@@YAJIPEAX@Z
    #[link_name = "?PIXBeginCapture@@YAJIPEAX@Z"]
    pub fn PIXBeginCapture(p0: u32, p1: *mut ::core::ffi::c_void) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?PIXEndCapture@@YAJH@Z
    #[link_name = "?PIXEndCapture@@YAJH@Z"]
    pub fn PIXEndCapture(p0: i32) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?PIXGetCaptureState@@YAIXZ
    #[link_name = "?PIXGetCaptureState@@YAIXZ"]
    pub fn PIXGetCaptureState() -> u32;

    /// CFunc | PE Export | ABI __cdecl | ?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z
    #[link_name = "?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z"]
    pub fn DXGIDumpJournal(p0: *mut ::core::ffi::c_void) -> ();

    /// CFunc | PE Export | ABI __cdecl | ?DXGIRevertToSxS@@YAHXZ
    #[link_name = "?DXGIRevertToSxS@@YAHXZ"]
    pub fn DXGIRevertToSxS() -> i32;

}

/// CFunc | PDB Internal | ABI __cdecl | ?CompositionEnabled@@YA_NXZ
pub unsafe fn CompositionEnabled() -> bool {
    let address = crate::resolve(0x11c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreatePresentLimitSemaphore@@YAJPEAPEAX@Z
pub unsafe fn CreatePresentLimitSemaphore(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoSecurityDescriptor@@QEAA@XZ
pub unsafe fn AutoSecurityDescriptor_AutoSecurityDescriptor(this: *mut AutoSecurityDescriptor) -> () {
    let address = crate::resolve(0x17a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoSecurityDescriptor) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DuplicateHandleSameAccess@@YAJPEAXPEAPEAX@Z
pub unsafe fn DuplicateHandleSameAccess(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoUnbindFromDWM@@QEAA@XZ
pub unsafe fn AutoUnbindFromDWM_AutoUnbindFromDWM(this: *mut AutoUnbindFromDWM) -> () {
    let address = crate::resolve(0x187c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoUnbindFromDWM) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsProcessDWM@@YAHXZ
pub unsafe fn IsProcessDWM() -> i32 {
    let address = crate::resolve(0x1dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ
pub unsafe fn CDXGIBaseAdapter_GetPrimaryVidPnSourceId(this: *mut CDXGIBaseAdapter) -> u32 {
    let address = crate::resolve(0x1ed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CWriterLock@CSRWLock@@QEAA@XZ
pub unsafe fn CSRWLock_CWriterLock_CWriterLock(this: *mut CSRWLock_CWriterLock) -> () {
    let address = crate::resolve(0x1f64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSRWLock_CWriterLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SupportsOverlays@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_SupportsOverlays(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x2070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktopWithKernel@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktopWithKernel(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x210c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsYUVSwapChain@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsYUVSwapChain(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x2420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsHwndBinding@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsHwndBinding(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x2754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustColorSpaceForXBOX@CDXGISwapChain@@QEAAXPEAW4DXGI_COLOR_SPACE_TYPE@@@Z
pub unsafe fn CDXGISwapChain_AdjustColorSpaceForXBOX(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x281c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDirectFlipAddRefedOutput@CDXGISwapChain@@IEAAPEAVCDXGIOutput@@H@Z
pub unsafe fn CDXGISwapChain_GetDirectFlipAddRefedOutput(this: *mut CDXGISwapChain, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x28ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipPresentToDWM@CDXGISwapChain@@IEAAJPEBUSPresentArgs@@IIAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@@Z
pub unsafe fn CDXGISwapChain_FlipPresentToDWM(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?AutomaticUnsychronizedFlips@CDXGISwapChain@@IEBA_NXZ
pub unsafe fn CDXGISwapChain_AutomaticUnsychronizedFlips(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x318c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentImpl@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_PresentImpl(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x31ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Present@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_Present(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x3440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z
pub unsafe fn CDXGISwapChain_GetDesc1(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z
pub unsafe fn CDXGISwapChain__IDXGISwapChain4_Present1(this: *mut CDXGISwapChain__IDXGISwapChain4, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain__IDXGISwapChain4, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetRestrictToOutput(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetMaximumFrameLatency(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x3990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ
pub unsafe fn CDXGISwapChain_GetFrameLatencyWaitableObject(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn CDXGISwapChain_SetMatrixTransform(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z
pub unsafe fn CDXGISwapChain_GetLogicalSurfaceHandle(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z
pub unsafe fn CDXGISwapChain_CheckPresentDurationSupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsMedia(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChain_AcquireBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x3df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipPresentCore@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAJXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_FlipPresentCore(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> i32 {
    let address = crate::resolve(0x3ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?HRESULTFromNTSTATUS@@YAJJ@Z
pub unsafe fn HRESULTFromNTSTATUS(p0: i32) -> i32 {
    let address = crate::resolve(0x416c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x41c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DXGILogMarkerHelper@@QEAA@XZ
pub unsafe fn DXGILogMarkerHelper_DXGILogMarkerHelper(this: *mut DXGILogMarkerHelper) -> () {
    let address = crate::resolve(0x41e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGILogMarkerHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?isfinitematrix@@YA_NAEBUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn isfinitematrix(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__CheckPresentDurationSupport_unsigned_int__unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__CheckPresentDurationSupport_unsigned_int__unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__CheckPresentDurationSupport_unsigned_int__unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x42f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ValidateSwapChainSource@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUSWAP_CHAIN_CREATION_SOURCE@@@Z
pub unsafe fn CDXGIFactory_ValidateSwapChainSource(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsWindowedStereoEnabled(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x43d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusEvent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForComposition@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForComposition(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForCompositionSurfaceHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCompositionSurfaceHandleEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCompositionSurfaceHandleEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x4728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCompositionEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCompositionEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x4804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterHardwareContentProtectionTeardownStatusEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIAdapter_RegisterHardwareContentProtectionTeardownStatusEvent(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x4a0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@HardwareContentProtectionTeardownModuleData@@QEAAJXZ
pub unsafe fn HardwareContentProtectionTeardownModuleData_Init(this: *mut HardwareContentProtectionTeardownModuleData) -> i32 {
    let address = crate::resolve(0x4a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HardwareContentProtectionTeardownModuleData) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveAll@?$CSimpleArray@GV?$CSimpleArrayEqualHelper@G@ATL@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short_RemoveAll(this: *mut ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short) -> () {
    let address = crate::resolve(0x4ac8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_CLazyModule() -> () {
    let address = crate::resolve(0x4b54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?InsertSwapChain@CLazyModule@@QEAAJPEAVCDXGISwapChain@@@Z
pub unsafe fn CLazyModule_InsertSwapChain(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_CLazyModule_2(this: *mut CLazyModule) -> () {
    let address = crate::resolve(0x4d48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CMTUseCountedObject@VCDXGISwapChain@@@@SAXPEAV1@@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x53e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapChainDeath@CDXGIFactory@@SAXPEAV1@PEAVCDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_SwapChainDeath(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?New@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@SAPEAV1@PEAVCDXGISwapChain@@PEAVCDXGIFactory@@P6AX10@Z@Z
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_New(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x556c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_Release(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x5600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CMTUseCountedObject@VCDXGISwapChain@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5674);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x5778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CMTUseCountedObject@VCDXGISwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CMTUseCountedObject_class_CDXGISwapChain__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x5778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CMTUseCountedObject@VCDXGISwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CMTUseCountedObject_class_CDXGISwapChain__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x57cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlWinModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlWinModule_CAtlWinModule() -> () {
    let address = crate::resolve(0x5874);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlWinModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlWinModule_CAtlWinModule_2(this: *mut ATL_CAtlWinModule) -> () {
    let address = crate::resolve(0x58d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlWinModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ExecuteObjectMain@CAtlComModule@ATL@@QEAAX_N@Z
pub unsafe fn ATL_CAtlComModule_ExecuteObjectMain(this: *mut ATL_CAtlComModule, p0: bool) -> () {
    let address = crate::resolve(0x594c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlComModule, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlComModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlComModule_CAtlComModule() -> () {
    let address = crate::resolve(0x5984);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlComModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlComModule_CAtlComModule_2(this: *mut ATL_CAtlComModule) -> () {
    let address = crate::resolve(0x5a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlComModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlBaseModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlBaseModule_CAtlBaseModule() -> () {
    let address = crate::resolve(0x5a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlBaseModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlBaseModule_CAtlBaseModule_2(this: *mut ATL_CAtlBaseModule) -> () {
    let address = crate::resolve(0x5af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlBaseModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl@@YAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl2@@YAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl2(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsEqualObject@?$CComPtrBase@UIUnknown@@@ATL@@QEAA_NPEAUIUnknown@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IUnknown_IsEqualObject(this: *mut ATL_CComPtrBase_struct_IUnknown, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x5eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IUnknown, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlComQIPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@AEBU_GUID@@@Z
pub unsafe fn ATL_AtlComQIPtrAssign(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4_SetPrivateDataHelper(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x64a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_UCReleaseUse(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x6660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_UCAddUse(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x66a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_Release(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x66d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_AddRef(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x6730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl1@@YAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_QueryInterface(this: *mut CMTUseCountedObject_class_CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CMTUseCountedObject@VCDXGISwapChain@@@@QEAA@PEAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_CMTUseCountedObject_class_CDXGISwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6868);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_vector_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_scalar_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_UCReleaseUse(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x6a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_Release(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x6a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_AddRef(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x6b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_CMTUseCountedObject_class_CDXGISwapChain_2(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> () {
    let address = crate::resolve(0x6b68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPrivateData@@QEAA@XZ
pub unsafe fn CPrivateData_CPrivateData(this: *mut CPrivateData) -> () {
    let address = crate::resolve(0x6c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPrivateData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Set@CPrivateData@@IEAAXPEBXII@Z
pub unsafe fn CPrivateData_Set(this: *mut CPrivateData, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0x6c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPrivateData, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CPrivateData@@QEAA@AEBV0@@Z
pub unsafe fn CPrivateData_CPrivateData_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6d14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@UIDXGIResource@@@ATL@@IEAA@PEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_CComPtrBase_struct_IDXGIResource(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6d5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@VCDXGIAdapter@@@ATL@@IEAA@PEAVCDXGIAdapter@@@Z
pub unsafe fn ATL_CComPtrBase_class_CDXGIAdapter_CComPtrBase_class_CDXGIAdapter(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6d5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@VCDXGIOutput@@@ATL@@IEAA@PEAVCDXGIOutput@@@Z
pub unsafe fn ATL_CComPtrBase_class_CDXGIOutput_CComPtrBase_class_CDXGIOutput(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6d5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsModernApp@@YAHXZ
pub unsafe fn IsModernApp() -> i32 {
    let address = crate::resolve(0x6e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryImpl@@YAJIPEAPEAUIDXGIFactory1@@@Z
pub unsafe fn CreateDXGIFactoryImpl(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Cached_WinSqmIsOptedIn@@YAHXZ
pub unsafe fn Cached_WinSqmIsOptedIn() -> i32 {
    let address = crate::resolve(0x6f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIFactory@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_Release(this: *mut ATL_CComObject_class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x7000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIFactory@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CComObject_class_CDXGIFactory(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x70ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIFactory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIFactory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x71b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIFactory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIFactory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x71b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIFactory@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CComObject_class_CDXGIFactory_2(this: *mut ATL_CComObject_class_CDXGIFactory) -> () {
    let address = crate::resolve(0x71e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_QueryInterface(this: *mut ATL_CComObject_class_CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CComCriticalSection@ATL@@QEAAJXZ
pub unsafe fn ATL_CComCriticalSection_Init(this: *mut ATL_CComCriticalSection) -> i32 {
    let address = crate::resolve(0x7308);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComCriticalSection) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5) -> () {
    let address = crate::resolve(0x7330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDescImpl@CDXGIOutputBase@@KAJAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC@@@Z
pub unsafe fn CDXGIOutputBase_GetDescImpl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlInternalQueryInterface@ATL@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@1@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_AtlInternalQueryInterface(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x77f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z
pub unsafe fn InlineIsEqualGUID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIOutput@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7944);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_Release(this: *mut ATL_CComObject_class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x79c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIOutput@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CComObject_class_CDXGIOutput(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7a6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIOutput@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CComObject_class_CDXGIOutput_2(this: *mut ATL_CComObject_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x7ba8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_QueryInterface(this: *mut ATL_CComObject_class_CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z
pub unsafe fn CDXGIOutput_GetMultiplaneOverlayCaps(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRemoteOutput@CDXGIOutput@@QEAA_NXZ
pub unsafe fn CDXGIOutput_IsRemoteOutput(this: *mut CDXGIOutput) -> bool {
    let address = crate::resolve(0x7e1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMPOAllowed@CDXGIOutput@@QEAA_NXZ
pub unsafe fn CDXGIOutput_IsMPOAllowed(this: *mut CDXGIOutput) -> bool {
    let address = crate::resolve(0x7e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDisplaySurfaceInternal@CDXGIOutput@@QEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutput_SetDisplaySurfaceInternal(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeRef@CDXGIOutput@@QEAAXAEBUSOutputDesc@@PEAVCDXGIAdapter@@@Z
pub unsafe fn CDXGIOutput_TakeRef(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x85d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIOutput_GetParent(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z
pub unsafe fn CDXGIOutput_GetDesc(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WaitForVBlank@CDXGIOutput@@UEAAJXZ
pub unsafe fn CDXGIOutput_WaitForVBlank(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x8850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?HasDDAClient@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_HasDDAClient(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x8900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z
pub unsafe fn CDXGIOutput_GetDesc_2(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x89a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSyncRefreshCountWaitTarget@CDXGIOutput@@UEAAJI@Z
pub unsafe fn CDXGIOutput_SetSyncRefreshCountWaitTarget(this: *mut CDXGIOutput, p0: u32) -> i32 {
    let address = crate::resolve(0x8c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_IsIndependentFlipSupported(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x8d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterHandle@CDXGIOutput@@QEAAIXZ
pub unsafe fn CDXGIOutput_GetAdapterHandle(this: *mut CDXGIOutput) -> u32 {
    let address = crate::resolve(0x8dd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIAdapter@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_Release(this: *mut ATL_CComObject_class_CDXGIAdapter) -> u32 {
    let address = crate::resolve(0x8eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIAdapter@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_CComObject_class_CDXGIAdapter(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x8f5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIAdapter@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x9030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIAdapter@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x9030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIAdapter@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_CComObject_class_CDXGIAdapter_2(this: *mut ATL_CComObject_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x9068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_QueryInterface(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Lock@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_Lock(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x9170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unlock@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_Unlock(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x9190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_SetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x937c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Destroy@CDestructionNotifier@@QEAAXXZ
pub unsafe fn CDestructionNotifier_Destroy(this: *mut CDestructionNotifier) -> () {
    let address = crate::resolve(0x952c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDestructionNotifier@@QEAA@XZ
pub unsafe fn CDestructionNotifier_CDestructionNotifier() -> () {
    let address = crate::resolve(0x959c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDestructionNotifier@@QEAA@XZ
pub unsafe fn CDestructionNotifier_CDestructionNotifier_2(this: *mut CDestructionNotifier) -> () {
    let address = crate::resolve(0x95d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?AdapterSupportsMaximizedWindowedModeForGameDVR@@YA_NIP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z@Z
pub unsafe fn AdapterSupportsMaximizedWindowedModeForGameDVR(p0: u32, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1UniqueHMODULE@@QEAA@XZ
pub unsafe fn UniqueHMODULE_UniqueHMODULE(this: *mut UniqueHMODULE) -> () {
    let address = crate::resolve(0x96e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut UniqueHMODULE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?attach@UniqueHMODULE@@QEAAXPEAUHINSTANCE__@@@Z
pub unsafe fn UniqueHMODULE_attach(this: *mut UniqueHMODULE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9704);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut UniqueHMODULE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?NumOutputs@CDXGIAdapter@@QEAAII@Z
pub unsafe fn CDXGIAdapter_NumOutputs(this: *mut CDXGIAdapter, p0: u32) -> u32 {
    let address = crate::resolve(0x9738);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z
pub unsafe fn CDXGIAdapter_CloseKernelHandle(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x97e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenKernelHandle@CDXGIAdapter@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGIAdapter_OpenKernelHandle(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDesktopAccessible@CDXGIAdapter@@QEBAHI@Z
pub unsafe fn CDXGIAdapter_IsDesktopAccessible(this: *const CDXGIAdapter, p0: u32) -> i32 {
    let address = crate::resolve(0x98d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIAdapter, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckInterfaceSupport@CDXGIAdapter@@UEAAJAEBU_GUID@@PEAT_LARGE_INTEGER@@@Z
pub unsafe fn CDXGIAdapter_CheckInterfaceSupport(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetOrdinalAndTakeRef@CDXGIAdapter@@QEAAXIPEAVCDXGIFactory@@PEAUHINSTANCE__@@@Z
pub unsafe fn CDXGIAdapter_SetOrdinalAndTakeRef(this: *mut CDXGIAdapter, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9c18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenAdapter@CDXGIAdapter@@IEAAXXZ
pub unsafe fn CDXGIAdapter_OpenAdapter(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0x9e44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z
pub unsafe fn CDXGIAdapter_GetDesc2(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC1@@@Z
pub unsafe fn CDXGIAdapter_GetDesc1(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveOutput@CDXGIAdapter@@QEAAXPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_RemoveOutput(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xa198);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputsImpl@CDXGIAdapter@@IEAAJIIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputsImpl(this: *mut CDXGIAdapter, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa2c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputs2(this: *mut CDXGIAdapter, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputs@CDXGIAdapter@@UEAAJIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputs(this: *mut CDXGIAdapter, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa5b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIAdapter@@QEAA@XZ
pub unsafe fn CDXGIAdapter_CDXGIAdapter(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0xa63c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z
pub unsafe fn CDXGIBaseAdapter_GetAdapterCapabilities(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xa6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z
pub unsafe fn CDXGIBaseAdapter_SetAdapterCapabilities(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xa710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LoadThunks@CDXGIBaseAdapter@@IEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_LoadThunks(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0xba70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalGetAdapterDesc@CDXGIBaseAdapter@@QEAAAEBUSAdapterDesc@@XZ
pub unsafe fn CDXGIBaseAdapter_InternalGetAdapterDesc(this: *mut CDXGIBaseAdapter) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xbeb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_IsWARP(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0xbef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIBaseAdapter_GetParent(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xbf20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIBaseAdapter@@QEAAXXZ
pub unsafe fn CDXGIBaseAdapter_FinalRelease(this: *mut CDXGIBaseAdapter) -> () {
    let address = crate::resolve(0xc030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIBaseAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC@@@Z
pub unsafe fn CDXGIBaseAdapter_GetDesc(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xc0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIBaseAdapter@@QEAA@XZ
pub unsafe fn CDXGIBaseAdapter_CDXGIBaseAdapter(this: *mut CDXGIBaseAdapter) -> () {
    let address = crate::resolve(0xc218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIBaseAdapter@@QEAA@XZ
pub unsafe fn CDXGIBaseAdapter_CDXGIBaseAdapter_2() -> () {
    let address = crate::resolve(0xc2c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMultiSession0@@YAHXZ
pub unsafe fn IsMultiSession0() -> i32 {
    let address = crate::resolve(0xc3fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?FillInDesc@SAdapterDesc@@QEAAXAEBU_DISPLAYCONFIG_GET_DISPLAY_INFO@@AEBU_D3DKMT_ADAPTERINFO@@P6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z@Z
pub unsafe fn SAdapterDesc_FillInDesc(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xc9b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SAdapterDesc@@QEAA@XZ
pub unsafe fn SAdapterDesc_SAdapterDesc(this: *mut SAdapterDesc) -> () {
    let address = crate::resolve(0xcd20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@PEAU_D3DKMT_ADAPTERINFO@@_NP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z@Z
pub unsafe fn SAdapterDesc_SAdapterDesc_2(p0: *mut ::core::ffi::c_void, p1: bool, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xcd58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSoftware@SAdapterDesc@@QEBA_NXZ
pub unsafe fn SAdapterDesc_IsSoftware(this: *const SAdapterDesc) -> bool {
    let address = crate::resolve(0xd030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SAdapterDesc) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4SAdapterDesc@@QEAAAEAU0@$$QEAU0@@Z
pub unsafe fn SAdapterDesc_operator(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xd058);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@$$QEAU0@@Z
pub unsafe fn SAdapterDesc_SAdapterDesc_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xd2c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@AEBU0@@Z
pub unsafe fn SAdapterDesc_SAdapterDesc_4(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xd5e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIThrowFailure@@YAXJ@Z
pub unsafe fn DXGIThrowFailure(p0: i32) -> () {
    let address = crate::resolve(0xd85c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?NTStatusToHResult@@YAJJ@Z
pub unsafe fn NTStatusToHResult(p0: i32) -> i32 {
    let address = crate::resolve(0xd874);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterAndSourceInfo@@YAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z
pub unsafe fn GetAdapterAndSourceInfo(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xde88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@EEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z
pub unsafe fn CDXGKernelEnumeration_DisplayConfigGetDeviceInfo(this: *mut CDXGKernelEnumeration, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xdf30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGKernelEnumeration, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?D3DKMTEscape@CDXGKernelEnumeration@@EEAAJPEBU_D3DKMT_ESCAPE@@@Z
pub unsafe fn CDXGKernelEnumeration_D3DKMTEscape(this: *mut CDXGKernelEnumeration, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xdf40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGKernelEnumeration, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CModule@@QEAA@XZ
pub unsafe fn CModule_CModule() -> () {
    let address = crate::resolve(0xdf50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CModule@@UEAA@XZ
pub unsafe fn CModule_CModule_2(this: *mut CModule) -> () {
    let address = crate::resolve(0xe150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertFactory@CModule@@QEAAXPEAVCDXGIFactory@@@Z
pub unsafe fn CModule_InsertFactory(this: *mut CModule, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe1d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ
pub unsafe fn CModule_QueryMaximizedWindowedFullscreen(this: *mut CModule) -> () {
    let address = crate::resolve(0xe290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DllMainInt@CModule@@QEAAHPEAUHINSTANCE__@@KPEAX@Z
pub unsafe fn CModule_DllMainInt(this: *mut CModule, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xe38c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z
pub unsafe fn CModule_RecordJournalImpl(this: *mut CModule, p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0xe730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@CLockedFactoryChild@@UEAAXXZ
pub unsafe fn CLockedFactoryChild_TakeLock(this: *mut CLockedFactoryChild) -> () {
    let address = crate::resolve(0xeb60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedFactoryChild) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@CLockedFactoryChild@@UEAAXXZ
pub unsafe fn CLockedFactoryChild_ReleaseLock(this: *mut CLockedFactoryChild) -> () {
    let address = crate::resolve(0xeb80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedFactoryChild) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DeInit@StereoModuleData@@QEAAXXZ
pub unsafe fn StereoModuleData_DeInit(this: *mut StereoModuleData) -> () {
    let address = crate::resolve(0xebb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EvalAvailability@StereoModuleData@@QEAAXXZ
pub unsafe fn StereoModuleData_EvalAvailability(this: *mut StereoModuleData) -> () {
    let address = crate::resolve(0xec10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@StereoModuleData@@QEAAXPEA_N0@Z
pub unsafe fn StereoModuleData_Init(this: *mut StereoModuleData, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xee00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_TakeLock(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xefa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustEnumForHybrid@CDXGIFactory@@AEAAXXZ
pub unsafe fn CDXGIFactory_AdjustEnumForHybrid(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xefb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SampleAdapters@CDXGIFactory@@QEAAJXZ
pub unsafe fn CDXGIFactory_SampleAdapters(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0xf0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SampleAdaptersWorker@CDXGIFactory@@AEAAJP6AJPEBU_D3DKMT_CLOSEADAPTER@@@ZP6AJPEBU_D3DKMT_ENUMADAPTERS2@@@ZP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZPEAPEAX@Z
pub unsafe fn CDXGIFactory_SampleAdaptersWorker(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xf244);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?FindBasicRender@CDXGIFactory@@AEAAXAEAI@Z
pub unsafe fn CDXGIFactory_FindBasicRender(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xf50c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ClearAdapters@CDXGIFactory@@AEAAXP6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z
pub unsafe fn CDXGIFactory_ClearAdapters(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xf570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Initialize@CDXGIFactory@@QEAAJI@Z
pub unsafe fn CDXGIFactory_Initialize(this: *mut CDXGIFactory, p0: u32) -> i32 {
    let address = crate::resolve(0xf5fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapters@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_EnumAdapters(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xf6c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCurrent@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsCurrent(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0xf760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSoftwareAdapter@CDXGIFactory@@UEAAJPEAUHINSTANCE__@@PEAPEAUIDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_CreateSoftwareAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xf7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_FinalRelease(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xf8cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGIFactory@@QEAAJXZ
pub unsafe fn CDXGIFactory_FinalConstruct(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0xfacc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveAdapter@CDXGIFactory@@QEAAXPEAVCDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_RemoveAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xfb88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z
pub unsafe fn CDXGIFactory_EnumAdapters1(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xfc70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertSwapChain@CDXGIFactory@@QEAAXPEAVCDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_InsertSwapChain(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xfe98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIFactory@@QEAA@XZ
pub unsafe fn CDXGIFactory_CDXGIFactory() -> () {
    let address = crate::resolve(0xff14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsStereoEnabled@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsStereoEnabled(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x100b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_ReleaseLock(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x10100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIFactory@@QEAA@XZ
pub unsafe fn CDXGIFactory_CDXGIFactory_2(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x10114);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWindowAssociation@CDXGIFactory@@UEAAJPEAUHWND__@@I@Z
pub unsafe fn CDXGIFactory_MakeWindowAssociation(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x102c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_CreateSwapChainImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x104b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainValidate@CDXGIFactory@@IEAAXPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@_NPEAPEAX@Z
pub unsafe fn CDXGIFactory_CreateSwapChainValidate(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsFullscreenDDAAllowed@CDXGISwapChain@@IEAA_NXZ
pub unsafe fn CDXGISwapChain_IsFullscreenDDAAllowed(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x10cd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowedInternal@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsWindowedInternal(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x10d3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UseProxyFlip@CDXGISwapChain@@AEAA_NXZ
pub unsafe fn CDXGISwapChain_UseProxyFlip(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x10d6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ChildDeviceInternal@CDXGISwapChain@@QEAAPEAUIUnknown@@PEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_ChildDeviceInternal(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x10ddc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSurfaceInternalExtended@CDXGISwapChain@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@_N@Z
pub unsafe fn CDXGISwapChain_CreateSurfaceInternalExtended(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: *mut ::core::ffi::c_void, p11: bool) -> i32 {
    let address = crate::resolve(0x10e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateAdditionalBackBuffer@CDXGISwapChain@@IEAAXPEBI@Z
pub unsafe fn CDXGISwapChain_CreateAdditionalBackBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10f0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetBlitParameters@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_ResetBlitParameters(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x11058);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioResizeBuffers@CDXGISwapChain@@IEAAJIPEBIPEBQEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_ScenarioResizeBuffers(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x110d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?TransformDirtyRegions@CDXGISwapChain@@QEAAXAEAU_D3DKMT_DIRTYREGIONS@@PEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_TransformDirtyRegions(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1147c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ComposePartialPresentation@CDXGISwapChain@@QEAAJAEAU_D3DKMT_DIRTYREGIONS@@KAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@@Z
pub unsafe fn CDXGISwapChain_ComposePartialPresentation(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x116a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsBltRedirected@CDXGISwapChain@@IEBA_NXZ
pub unsafe fn CDXGISwapChain_IsBltRedirected(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x118e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RotateBackBufferIdentities@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@_N@Z
pub unsafe fn CDXGISwapChain_RotateBackBufferIdentities(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x11904);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentImplCore@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@AEA_N44@Z
pub unsafe fn CDXGISwapChain_PresentImplCore(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Method | PDB Internal | ABI __cdecl | ?ValidatePresent@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@PEAUIDXGIResource@@AEA_N@Z
pub unsafe fn CDXGISwapChain_ValidatePresent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x146d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWindowAssociation@CDXGISwapChain@@QEAAXI@Z
pub unsafe fn CDXGISwapChain_MakeWindowAssociation(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x14a2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMaximizedWindowedFullscreenEnabled@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsMaximizedWindowedFullscreenEnabled(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x14a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CDXGISwapChain(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x14a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_UCBreakCyclicReferences(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x14c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ
pub unsafe fn CDXGISwapChain_UCBreakCyclicReferences(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x14c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGISwapChain@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CDXGISwapChain_CDXGISwapChain_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x14c18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z
pub unsafe fn CDXGISwapChain_FinalConstruct(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x151e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCompositionBinding@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsCompositionBinding(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x15764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BindToDwm@CDXGISwapChain@@IEAAJXZ
pub unsafe fn CDXGISwapChain_BindToDwm(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x15798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxiesAndActivateFlip@CDXGISwapChain@@IEAAXPEBI_N1@Z
pub unsafe fn CDXGISwapChain_CreateProxiesAndActivateFlip(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool, p2: bool) -> () {
    let address = crate::resolve(0x15c9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateBuffers@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBIPEBQEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_CreateBuffers(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x15e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InitDirectFlip@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_InitDirectFlip(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x16640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_FinalRelease(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x16804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyPrimarySurface@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyPrimarySurface(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x16a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyFocusProxyWindow@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyFocusProxyWindow(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x16abc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyBackBuffers@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyBackBuffers(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x16b04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnbindFromDwm@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_UnbindFromDwm(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x16c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetBuffer(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z
pub unsafe fn CDXGISwapChain_GetDesc(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z
pub unsafe fn CDXGISwapChain_GetLastPresentCount(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChain_PresentDWM(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: u32) -> i32 {
    let address = crate::resolve(0x17180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsDWM(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z
pub unsafe fn CDXGISwapChain_GetMultiplaneOverlayCaps(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z
pub unsafe fn CDXGISwapChain_GetHardwareProtection(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetResourceParent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_TakeLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x17830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_ReleaseLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x17880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueue_CComPtr_struct_ID3D12CommandQueue(this: *mut ATL_CComPtr_struct_ID3D12CommandQueue) -> () {
    let address = crate::resolve(0x178a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandQueue) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResource@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResource_CComPtr_struct_IDXGIResource(this: *mut ATL_CComPtr_struct_IDXGIResource) -> () {
    let address = crate::resolve(0x178a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UID3D12CommandAllocator@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandAllocator_CComPtr_struct_ID3D12CommandAllocator() -> () {
    let address = crate::resolve(0x178c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueue_CComPtr_struct_ID3D12CommandQueue_2() -> () {
    let address = crate::resolve(0x178c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIDXGIKeyedMutex@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIKeyedMutex_CComPtr_struct_IDXGIKeyedMutex() -> () {
    let address = crate::resolve(0x178c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIDXGIResource@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResource_CComPtr_struct_IDXGIResource_2() -> () {
    let address = crate::resolve(0x178c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIUseCounted@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted_CComPtr_struct_IUseCounted() -> () {
    let address = crate::resolve(0x178c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$unique_usecntptr@UIDXGIResource@@@@QEAA@XZ
pub unsafe fn unique_usecntptr_struct_IDXGIResource_unique_usecntptr_struct_IDXGIResource() -> () {
    let address = crate::resolve(0x178c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyOwnedBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_DestroyOwnedBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x178d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?close@SafeHANDLE@@QEAAXXZ
pub unsafe fn SafeHANDLE_close(this: *mut SafeHANDLE) -> () {
    let address = crate::resolve(0x1792c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeHANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SafeHANDLE@@QEAA@XZ
pub unsafe fn SafeHANDLE_SafeHANDLE(this: *mut SafeHANDLE) -> () {
    let address = crate::resolve(0x17958);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeHANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x17970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IHKAAAE@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid_142213124___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x17994);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAAEAAC@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x179b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetBuffer@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetBuffer_CETWEvent_IDXGISwapChain_GetBuffer(this: *mut CETWEvent_IDXGISwapChain_GetBuffer) -> () {
    let address = crate::resolve(0x179d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unlock@ObjectLock@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_ObjectLock_Unlock(this: *mut CDXGISwapChain_ObjectLock) -> () {
    let address = crate::resolve(0x17a0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ObjectLock@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_ObjectLock_ObjectLock(this: *mut CDXGISwapChain_ObjectLock) -> () {
    let address = crate::resolve(0x17a4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0ObjectLock@CDXGISwapChain@@QEAA@PEAV1@@Z
pub unsafe fn CDXGISwapChain_ObjectLock_ObjectLock_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x17a88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1HybridInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_HybridInfo_HybridInfo(this: *mut CDXGISwapChain_HybridInfo) -> () {
    let address = crate::resolve(0x17b08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_HybridInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0HybridInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_HybridInfo_HybridInfo_2() -> () {
    let address = crate::resolve(0x17c48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?CopyTo@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAJPEAPEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_CopyTo(this: *mut ATL_CComPtrBase_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17d74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIResource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_ResizeBuffers@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeBuffers_CETWEvent_IDXGISwapChain_ResizeBuffers(this: *mut CETWEvent_IDXGISwapChain_ResizeBuffers) -> () {
    let address = crate::resolve(0x17e08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_ResizeBuffers) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGITelemetryHelper@@QEAA@XZ
pub unsafe fn CDXGITelemetryHelper_CDXGITelemetryHelper() -> () {
    let address = crate::resolve(0x17e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?LogResizeBuffersFullscreenProxyModeEvent@CDXGITelemetryHelper@@QEAAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIResource@@@Z
pub unsafe fn CDXGITelemetryHelper_LogResizeBuffersFullscreenProxyModeEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1801c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IIHKAACC@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@USAPIETWHelper@?1??EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18078);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18078);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IIHKAACC@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@USAPIETWHelper@?1??EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x180c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LogDllAttachEvent@CTelemetryHelper@@QEAAXXZ
pub unsafe fn CTelemetryHelper_LogDllAttachEvent(this: *mut CTelemetryHelper) -> () {
    let address = crate::resolve(0x1810c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTelemetryHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?NotifyAll@NotificationRegistry@@QEBAXXZ
pub unsafe fn NotificationRegistry_NotifyAll(this: *const NotificationRegistry) -> () {
    let address = crate::resolve(0x181e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertNotificationRecord@NotificationRegistry@@AEAAJPEAUNotificationRecord@1@_N@Z
pub unsafe fn NotificationRegistry_InsertNotificationRecord(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x1821c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterEvent@NotificationRegistry@@QEAAJPEAX_NPEAK@Z
pub unsafe fn NotificationRegistry_RegisterEvent(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: bool, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x182c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Notify@NotificationRecord@NotificationRegistry@@QEBA_NXZ
pub unsafe fn NotificationRegistry_NotificationRecord_Notify(this: *const NotificationRegistry_NotificationRecord) -> bool {
    let address = crate::resolve(0x18308);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry_NotificationRecord) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unlock@?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComCritSecLock_class_ATL__CComCriticalSection_Unlock(this: *mut ATL_CComCritSecLock_class_ATL__CComCriticalSection) -> () {
    let address = crate::resolve(0x1833c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComCritSecLock_class_ATL__CComCriticalSection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAA@AEAVCComCriticalSection@1@_N@Z
pub unsafe fn ATL_CComCritSecLock_class_ATL__CComCriticalSection_CComCritSecLock_class_ATL__CComCriticalSection(p0: *mut ::core::ffi::c_void, p1: bool) -> () {
    let address = crate::resolve(0x18360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CLockedDLLGlobals@@QEAA@XZ
pub unsafe fn CLockedDLLGlobals_CLockedDLLGlobals() -> () {
    let address = crate::resolve(0x1838c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CLockedDLLWatchdogThread@@QEAA@XZ
pub unsafe fn CLockedDLLWatchdogThread_CLockedDLLWatchdogThread() -> () {
    let address = crate::resolve(0x184a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADEC@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741790___class_Valid__1071774972___class_Valid__1071774910___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x184c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAppCompatString@@YAHPEA_KPEAD_N@Z
pub unsafe fn GetAppCompatString(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> i32 {
    let address = crate::resolve(0x18650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenAppRegKey@@YAPEAUHKEY__@@PEBD@Z
pub unsafe fn OpenAppRegKey(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindAppRegKey@@YA_NPEBDPEADPEA_KPEA_N0I@Z
pub unsafe fn FindAppRegKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32) -> bool {
    let address = crate::resolve(0x18834);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetModuleInfo@@YA_NPEADPEA_K1@Z
pub unsafe fn GetModuleInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x18948);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$unique_usecntptr@UIDXGIResource@@@@QEAA@XZ
pub unsafe fn unique_usecntptr_struct_IDXGIResource_unique_usecntptr_struct_IDXGIResource_2(this: *mut unique_usecntptr_struct_IDXGIResource) -> () {
    let address = crate::resolve(0x18e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_usecntptr_struct_IDXGIResource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RetrieveKMTHandle@@YAIPEAUIUnknown@@@Z
pub unsafe fn RetrieveKMTHandle(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x18fc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MaximizedWindowedFullscreenGame@@YA_NXZ
pub unsafe fn MaximizedWindowedFullscreenGame() -> bool {
    let address = crate::resolve(0x19068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GameConfigStore@@QEAA@XZ
pub unsafe fn GameConfigStore_GameConfigStore(this: *mut GameConfigStore) -> () {
    let address = crate::resolve(0x190d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GameConfigStore) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GameConfigStore@@QEAA@XZ
pub unsafe fn GameConfigStore_GameConfigStore_2() -> () {
    let address = crate::resolve(0x19118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryMaximizedWindowedModeFromGameConfigStore@@YA_NPEAUIGameConfigStore@ExecutionModel@@@Z
pub unsafe fn QueryMaximizedWindowedModeFromGameConfigStore(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x191ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyMutex@CDXGIMutexInSeparateThread@@QEAAXXZ
pub unsafe fn CDXGIMutexInSeparateThread_DestroyMutex(this: *mut CDXGIMutexInSeparateThread) -> () {
    let address = crate::resolve(0x19270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIMutexInSeparateThread@@QEAA@XZ
pub unsafe fn CDXGIMutexInSeparateThread_CDXGIMutexInSeparateThread(this: *mut CDXGIMutexInSeparateThread) -> () {
    let address = crate::resolve(0x1929c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAXXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_CleanupThread(this: *mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> () {
    let address = crate::resolve(0x192d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Set@AutoHRGN@@QEAAAEAV1@PEBUtagRECT@@@Z
pub unsafe fn AutoHRGN_Set(this: *mut AutoHRGN, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Combine@AutoHRGN@@QEAAHPEAUHRGN__@@H@Z
pub unsafe fn AutoHRGN_Combine(this: *mut AutoHRGN, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x194bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoHRGN@@QEAA@XZ
pub unsafe fn AutoHRGN_AutoHRGN(this: *mut AutoHRGN) -> () {
    let address = crate::resolve(0x19500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_EnumAdapters@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_EnumAdapters_CETWEvent_IDXGIFactory_EnumAdapters(this: *mut CETWEvent_IDXGIFactory_EnumAdapters) -> () {
    let address = crate::resolve(0x195e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_EnumAdapters) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIAdapter_CheckInterfaceSupport@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIAdapter_CheckInterfaceSupport_CETWEvent_IDXGIAdapter_CheckInterfaceSupport(this: *mut CETWEvent_IDXGIAdapter_CheckInterfaceSupport) -> () {
    let address = crate::resolve(0x19720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIAdapter_CheckInterfaceSupport) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_MakeWindowAssociation@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_MakeWindowAssociation_CETWEvent_IDXGIFactory_MakeWindowAssociation(this: *mut CETWEvent_IDXGIFactory_MakeWindowAssociation) -> () {
    let address = crate::resolve(0x197e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_MakeWindowAssociation) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?New@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@SAPEAV1@PEAXPEAVCDXGIOutput@@P6AX10@Z@Z
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_New(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19814);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_Release(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x198a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ForgetThisPrimary@CDXGIOutput@@SAXPEAV1@PEAX@Z
pub unsafe fn CDXGIOutput_ForgetThisPrimary(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x198f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRemoteDevice@@YAHXZ
pub unsafe fn IsRemoteDevice() -> i32 {
    let address = crate::resolve(0x199fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWARP@@YA_NPEAUHINSTANCE__@@@Z
pub unsafe fn IsWARP(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x19b18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoesProcessHaveAnyAdapterBlockList@@YAHXZ
pub unsafe fn DoesProcessHaveAnyAdapterBlockList() -> i32 {
    let address = crate::resolve(0x19b9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_CreateSoftwareAdapter@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_CreateSoftwareAdapter_CETWEvent_IDXGIFactory_CreateSoftwareAdapter(this: *mut CETWEvent_IDXGIFactory_CreateSoftwareAdapter) -> () {
    let address = crate::resolve(0x19be4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_CreateSoftwareAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConfigValueFromBuffer@@YAIPEBXK@Z
pub unsafe fn GetConfigValueFromBuffer(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x19ce8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertToKMT@CDXGISwapChain@@SAXPEBUDXGI_MULTIPLANE_OVERLAY_ATTRIBUTES@@PEAU_D3DKMT_MULTIPLANE_OVERLAY_ATTRIBUTES3@@@Z
pub unsafe fn CDXGISwapChain_ConvertToKMT(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x19d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?FlushDevice@CDXGIIndirectSwapChain@@AEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_FlushDevice(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x19de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?HResultFromNT@CDXGIIndirectSwapChain@@CAJJ@Z
pub unsafe fn CDXGIIndirectSwapChain_HResultFromNT(p0: i32) -> i32 {
    let address = crate::resolve(0x19e5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseOwnershipImpl@CDXGIOutput@@QEAAX_N@Z
pub unsafe fn CDXGIOutput_ReleaseOwnershipImpl(this: *mut CDXGIOutput, p0: bool) -> () {
    let address = crate::resolve(0x19e7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_ReleaseOwnership@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_ReleaseOwnership_CETWEvent_IDXGIOutput_ReleaseOwnership(this: *mut CETWEvent_IDXGIOutput_ReleaseOwnership) -> () {
    let address = crate::resolve(0x1a084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_ReleaseOwnership) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterOcclusionStatus@CDXGIFactory@@UEAAXK@Z
pub unsafe fn CDXGIFactory_UnregisterOcclusionStatus(this: *mut CDXGIFactory, p0: u32) -> () {
    let address = crate::resolve(0x1a0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Unregister@NotificationRegistry@@QEAAJK@Z
pub unsafe fn NotificationRegistry_Unregister(this: *mut NotificationRegistry, p0: u32) -> i32 {
    let address = crate::resolve(0x1a104);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterOcclusionStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIFactory_RegisterOcclusionStatusEvent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChain(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDWM(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a2b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainDWMEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChainDWM@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainDWMEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x1a47c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChainDWM@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x1a550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DescToDesc1@CDXGISwapChain@@SAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z
pub unsafe fn CDXGISwapChain_DescToDesc1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1a64c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1a6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@OcclusionModuleData@@QEAAXXZ
pub unsafe fn OcclusionModuleData_Init(this: *mut OcclusionModuleData) -> () {
    let address = crate::resolve(0x1a6d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OcclusionModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepUser@CPrepWin32Sentinel@CDXGISwapChain@@AEAAJAEBUDXGI_OUTPUT_DESC@@PEBVCDXGIModeDesc@@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_PrepUser(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepWin32AndReturnAddRefedOutput@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_NPEAPEAV3@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_PrepWin32AndReturnAddRefedOutput(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: bool, p6: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1a7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPrepWin32Sentinel@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_CPrepWin32Sentinel(this: *mut CDXGISwapChain_CPrepWin32Sentinel) -> () {
    let address = crate::resolve(0x1a9d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CPrepWin32Sentinel@CDXGISwapChain@@QEAA@PEAV1@PEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_N@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_CPrepWin32Sentinel_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: bool) -> () {
    let address = crate::resolve(0x1aa20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHMonitor@CDXGIOutput@@QEAAPEAUHMONITOR__@@XZ
pub unsafe fn CDXGIOutput_GetHMonitor(this: *mut CDXGIOutput) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1aab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeDwm@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeDwm(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ab10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGIOutput_GetVBlankEvent(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ab70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIModeDesc@@QEAA@AEBUDXGI_MODE_DESC1@@@Z
pub unsafe fn CDXGIModeDesc_CDXGIModeDesc_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1abf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ApplyHighDPIAwareShim@@YAXPEAUHMONITOR__@@@Z
pub unsafe fn ApplyHighDPIAwareShim(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ac4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseHybridFSSurfaces@CDXGISwapChain@@AEAAXXZ
pub unsafe fn CDXGISwapChain_ReleaseHybridFSSurfaces(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x1acb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateFullscreenObjects@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIPEBI@Z
pub unsafe fn CDXGISwapChain_CreateFullscreenObjects(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ad80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDriverCompatiblePrimary@CDXGISwapChain@@IEAAPEAUIDXGIResource@@PEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@PEBI@Z
pub unsafe fn CDXGISwapChain_CreateDriverCompatiblePrimary(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1b080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeWindow@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@J@Z
pub unsafe fn CDXGISwapChain_ResizeWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x1b36c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioEnterOrLeaveFullscreen@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@_N@Z
pub unsafe fn CDXGISwapChain_ScenarioEnterOrLeaveFullscreen(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x1b3d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingOutputImpl@CDXGISwapChain@@QEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetContainingOutputImpl(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_SetFullscreenState(this: *mut CDXGISwapChain, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetFullscreenState(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1bac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenStateNonInvasive@CDXGISwapChain@@QEAAXPEAH@Z
pub unsafe fn CDXGISwapChain_GetFullscreenStateNonInvasive(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1bb78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetContainingOutput(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1bba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1bc4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetContainingOutput@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetContainingOutput_CETWEvent_IDXGISwapChain_GetContainingOutput(this: *mut CETWEvent_IDXGISwapChain_GetContainingOutput) -> () {
    let address = crate::resolve(0x1bc70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetContainingOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrimarySurfacePrivateData@@YAXPEAUIDXGIResource@@IAEBVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn SetPrimarySurfacePrivateData(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1bca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildBackBufferPrimaryDescs@CDXGISwapChain@@KAXPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBUDXGI_MODE_DESC1@@IAEAVCDDI_PRIMARY_DESC@@3@Z
pub unsafe fn CDXGISwapChain_BuildBackBufferPrimaryDescs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1bd10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?flip_compatible@CDDI_PRIMARY_DESC@@QEBA_NAEBV1@@Z
pub unsafe fn CDDI_PRIMARY_DESC_flip_compatible(this: *const CDDI_PRIMARY_DESC, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1be48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDDI_PRIMARY_DESC, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??8@YA_NAEBUDXGI_DDI_MODE_DESC@@0@Z
pub unsafe fn operator(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1bf4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCreateFullscreenSentinel@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CCreateFullscreenSentinel_CCreateFullscreenSentinel(this: *mut CDXGISwapChain_CCreateFullscreenSentinel) -> () {
    let address = crate::resolve(0x1bfb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CCreateFullscreenSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x1bfe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMaximumFrameLatency_unsigned_int_____2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMaximumFrameLatency_unsigned_int_____2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x1bfe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMaximumFrameLatency_unsigned_int_____2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1bfe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_SetFullscreenState@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_SetFullscreenState_CETWEvent_IDXGISwapChain_SetFullscreenState(this: *mut CETWEvent_IDXGISwapChain_SetFullscreenState) -> () {
    let address = crate::resolve(0x1c004);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_SetFullscreenState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1c038);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BlitOcclusionWarn@CLazyModule@@QEAAXPEAVCDXGIFactory@@@Z
pub unsafe fn CLazyModule_BlitOcclusionWarn(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1c05c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckOcclusion@CDXGIFactory@@SAJPEAUHWND__@@0PEA_N@Z
pub unsafe fn CDXGIFactory_CheckOcclusion(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1c9d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_ReleaseBuffer(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ce30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_AcquireBuffer(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1cec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1dd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1dd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?what@exception@@UEBAPEBDXZ
pub unsafe fn exception_what(this: *const exception) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1dde0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const exception) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1exception@@UEAA@XZ
pub unsafe fn exception_exception(this: *mut exception) -> () {
    let address = crate::resolve(0x1ddec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut exception) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0exception@@QEAA@AEBV0@@Z
pub unsafe fn exception_exception_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ddf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0exception@@QEAA@AEBQEBD@Z
pub unsafe fn exception_exception_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1dec2);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z
pub unsafe fn CDXGIOutputDuplication_GetDesc(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1fec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_AddRef(this: *mut ATL_CComObject_class_CDXGIAdapter) -> u32 {
    let address = crate::resolve(0x1fee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_AddRef(this: *mut ATL_CComObject_class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x1fee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_AddRef(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 {
    let address = crate::resolve(0x1fee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_AddRef(this: *mut ATL_CComObject_class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x1fee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_AddRef(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 {
    let address = crate::resolve(0x1fee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z
pub unsafe fn CDXGIBaseAdapter_RetireUsage(this: *mut CDXGIBaseAdapter, p0: u32) -> () {
    let address = crate::resolve(0x1ff80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1ff90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1ff90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1ff90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1ff90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1ff90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CSourceBits@@UEAA@XZ
pub unsafe fn CSourceBits_CSourceBits(this: *mut CSourceBits) -> () {
    let address = crate::resolve(0x1ff98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_AddRef(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x1ffb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_AddRef(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x1ffb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@InterfaceAndModuleRef@@UEAAKXZ
pub unsafe fn InterfaceAndModuleRef_AddRef(this: *mut InterfaceAndModuleRef) -> u32 {
    let address = crate::resolve(0x1ffb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CSourceBitsDIBSection_GetDesc(this: *mut CSourceBitsDIBSection, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ffc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CSourceBitsDIBSection_Map(this: *mut CSourceBitsDIBSection, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ffd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLockCount@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_GetLockCount(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x20030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_ShouldExitThread(this: *mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> bool {
    let address = crate::resolve(0x20040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ScopeExit@V<lambda_078b72dd94abf7d63532289aa0d2321f>@@@@QEAA@XZ
pub unsafe fn ScopeExit_class__lambda_078b72dd94abf7d63532289aa0d2321f_ScopeExit_class__lambda_078b72dd94abf7d63532289aa0d2321f(this: *mut ScopeExit_class__lambda_078b72dd94abf7d63532289aa0d2321f) -> () {
    let address = crate::resolve(0x20054);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ScopeExit_class__lambda_078b72dd94abf7d63532289aa0d2321f) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_POOL_DESC@@PEAPEAUIDXGISwapPool@@@Z
pub unsafe fn CDXGIFactory_CreateSwapPoolInternal(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCreationFlags@CDXGIFactory@@UEAAIXZ
pub unsafe fn CDXGIFactory_GetCreationFlags(this: *mut CDXGIFactory) -> u32 {
    let address = crate::resolve(0x202c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetDevice(this: *mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x202f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_GetDevice(this: *mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x202f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetParent(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_GetParent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIFactory_GetVidPnSourceId(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x20400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCAddUse(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x20850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_UCAddUse(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x20850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ??_FAutoHRGN@@QEAAXXZ
pub unsafe fn AutoHRGN_default_constructor_closure(this: *mut AutoHRGN) -> () {
    let address = crate::resolve(0x20890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetPrivateFrameDuration(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x208b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ
pub unsafe fn CDXGILightweightDevice_GetKernelContextHandle(this: *mut CDXGILightweightDevice) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x208c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Display_AddRef(this: *mut ATL_CComObject_class_CDXGI2Display) -> u32 {
    let address = crate::resolve(0x208f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_AddRef(this: *mut ATL_CComObject_class_CDXGI2Enumeration) -> u32 {
    let address = crate::resolve(0x208f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_AddRef(this: *mut ATL_CComObject_class_CDXGI2Factory) -> u32 {
    let address = crate::resolve(0x208f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGI2Display@@UEAAJPEAUDXGI2_PREVIEW_DISPLAY_DESC@@@Z
pub unsafe fn CDXGI2Display_GetDesc(this: *mut CDXGI2Display, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLockedDLLGlobals@@QEAA@XZ
pub unsafe fn CLockedDLLGlobals_CLockedDLLGlobals_2(this: *mut CLockedDLLGlobals) -> () {
    let address = crate::resolve(0x317e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedDLLGlobals) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LogMultiSwapChainPresentEvent@CDXGITelemetryHelper@@QEAAXXZ
pub unsafe fn CDXGITelemetryHelper_LogMultiSwapChainPresentEvent(this: *mut CDXGITelemetryHelper) -> () {
    let address = crate::resolve(0x31800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPreviousBackBufferInitialized@CDXGISwapChain@@IEAAXI@Z
pub unsafe fn CDXGISwapChain_SetPreviousBackBufferInitialized(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x318a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TransitionBackBuffer0ForProtection@CDXGISwapChain@@QEAAJXZ
pub unsafe fn CDXGISwapChain_TransitionBackBuffer0ForProtection(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x318d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertInvalidPresentCountToZero@CDXGISwapChain@@IEBAII@Z
pub unsafe fn CDXGISwapChain_ConvertInvalidPresentCountToZero(this: *const CDXGISwapChain, p0: u32) -> u32 {
    let address = crate::resolve(0x31a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFlipRedirected@CDXGISwapChain@@QEAAX_N@Z
pub unsafe fn CDXGISwapChain_SetFlipRedirected(this: *mut CDXGISwapChain, p0: bool) -> () {
    let address = crate::resolve(0x31a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDWMPlane@CDXGISwapChain@@AEBA_NI@Z
pub unsafe fn CDXGISwapChain_IsDWMPlane(this: *const CDXGISwapChain, p0: u32) -> bool {
    let address = crate::resolve(0x31c1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, u32) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_SetPrivateDataInterface(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x31d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_UCEstablishCyclicReferences(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x31d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ
pub unsafe fn CDXGISwapChain_UCEstablishCyclicReferences(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x31d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain_CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x31d58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain4@@@@QEAA@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4_CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4) -> () {
    let address = crate::resolve(0x31d58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckExclusiveOwnership@CDXGIOutput@@QEAAJXZ
pub unsafe fn CDXGIOutput_CheckExclusiveOwnership(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x31d84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPowerState@CDXGIOutput@@QEAAJXZ
pub unsafe fn CDXGIOutput_CheckPowerState(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x31e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWMImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsDWMImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x31ee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsDWM(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x31fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@QEAA@XZ
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3) -> () {
    let address = crate::resolve(0x32138);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIOutput@@QEAA@XZ
pub unsafe fn CDXGIOutput_CDXGIOutput(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x32138);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCriticalSection@@QEAA@XZ
pub unsafe fn CCriticalSection_CCriticalSection(this: *mut CCriticalSection) -> () {
    let address = crate::resolve(0x32164);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CCriticalSection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIFactory1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIFactory1_CComPtr_struct_IDXGIFactory1(this: *mut ATL_CComPtr_struct_IDXGIFactory1) -> () {
    let address = crate::resolve(0x32174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIFactory1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUnknown@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUnknown_CComPtr_struct_IUnknown(this: *mut ATL_CComPtr_struct_IUnknown) -> () {
    let address = crate::resolve(0x32174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUnknown) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObjectRootExDxgi@VCComMultiThreadModelDxgi@@@@QEAA@XZ
pub unsafe fn CComObjectRootExDxgi_class_CComMultiThreadModelDxgi_CComObjectRootExDxgi_class_CComMultiThreadModelDxgi(this: *mut CComObjectRootExDxgi_class_CComMultiThreadModelDxgi) -> () {
    let address = crate::resolve(0x321b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComObjectRootExDxgi_class_CComMultiThreadModelDxgi) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLock@CCriticalSection@@QEAA@XZ
pub unsafe fn CCriticalSection_CLock_CLock(this: *mut CCriticalSection_CLock) -> () {
    let address = crate::resolve(0x323d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CCriticalSection_CLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1COptLock@CCriticalSection@@QEAA@XZ
pub unsafe fn CCriticalSection_COptLock_COptLock(this: *mut CCriticalSection_COptLock) -> () {
    let address = crate::resolve(0x323e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CCriticalSection_COptLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1NotificationRegistry@@QEAA@XZ
pub unsafe fn NotificationRegistry_NotificationRegistry(this: *mut NotificationRegistry) -> () {
    let address = crate::resolve(0x32418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1StereoFactoryData@@QEAA@XZ
pub unsafe fn StereoFactoryData_StereoFactoryData(this: *mut StereoFactoryData) -> () {
    let address = crate::resolve(0x32418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoFactoryData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSwapChain@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAUHWND__@@@Z
pub unsafe fn CLazyModule_GetSwapChain(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x32450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1LockOwnerLock@@QEAA@XZ
pub unsafe fn LockOwnerLock_LockOwnerLock(this: *mut LockOwnerLock) -> () {
    let address = crate::resolve(0x3249c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LockOwnerLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UICompositionTargetHostPartner@Composition@UI@Windows@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner(this: *mut ATL_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D11Device@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11Device_CComPtr_struct_ID3D11Device(this: *mut ATL_CComPtr_struct_ID3D11Device) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D11Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandAllocator@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandAllocator_CComPtr_struct_ID3D12CommandAllocator_2(this: *mut ATL_CComPtr_struct_ID3D12CommandAllocator) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandAllocator) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandQueueInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueueInternal_CComPtr_struct_ID3D12CommandQueueInternal(this: *mut ATL_CComPtr_struct_ID3D12CommandQueueInternal) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandQueueInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Device@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Device_CComPtr_struct_ID3D12Device(this: *mut ATL_CComPtr_struct_ID3D12Device) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12DeviceTest@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12DeviceTest_CComPtr_struct_ID3D12DeviceTest(this: *mut ATL_CComPtr_struct_ID3D12DeviceTest) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12DeviceTest) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Object@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Object_CComPtr_struct_ID3D12Object(this: *mut ATL_CComPtr_struct_ID3D12Object) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Object) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionDevice_CComPtr_struct_IDCompositionDevice(this: *mut ATL_CComPtr_struct_IDCompositionDevice) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionTarget@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionTarget_CComPtr_struct_IDCompositionTarget(this: *mut ATL_CComPtr_struct_IDCompositionTarget) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionTarget) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionVisual@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionVisual_CComPtr_struct_IDCompositionVisual(this: *mut ATL_CComPtr_struct_IDCompositionVisual) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionVisual) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionVisualPartner@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionVisualPartner_CComPtr_struct_IDCompositionVisualPartner(this: *mut ATL_CComPtr_struct_IDCompositionVisualPartner) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionVisualPartner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGI2PreviewFactory@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGI2PreviewFactory_CComPtr_struct_IDXGI2PreviewFactory(this: *mut ATL_CComPtr_struct_IDXGI2PreviewFactory) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGI2PreviewFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapter1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapter1_CComPtr_struct_IDXGIAdapter1(this: *mut ATL_CComPtr_struct_IDXGIAdapter1) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapter1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapterInternal2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapterInternal2_CComPtr_struct_IDXGIAdapterInternal2(this: *mut ATL_CComPtr_struct_IDXGIAdapterInternal2) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapterInternal2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDevice1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDevice1_CComPtr_struct_IDXGIDevice1(this: *mut ATL_CComPtr_struct_IDXGIDevice1) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDevice1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDevice2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDevice2_CComPtr_struct_IDXGIDevice2(this: *mut ATL_CComPtr_struct_IDXGIDevice2) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDevice2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDevice_CComPtr_struct_IDXGIDevice(this: *mut ATL_CComPtr_struct_IDXGIDevice) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDeviceDWM@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDeviceDWM_CComPtr_struct_IDXGIDeviceDWM(this: *mut ATL_CComPtr_struct_IDXGIDeviceDWM) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDeviceDWM) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDeviceInternal3@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDeviceInternal3_CComPtr_struct_IDXGIDeviceInternal3(this: *mut ATL_CComPtr_struct_IDXGIDeviceInternal3) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDeviceInternal3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIFactory@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIFactory_CComPtr_struct_IDXGIFactory(this: *mut ATL_CComPtr_struct_IDXGIFactory) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIIndirectSwapChain@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIIndirectSwapChain_CComPtr_struct_IDXGIIndirectSwapChain(this: *mut ATL_CComPtr_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIKeyedMutex@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIKeyedMutex_CComPtr_struct_IDXGIKeyedMutex_2(this: *mut ATL_CComPtr_struct_IDXGIKeyedMutex) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIKeyedMutex) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGILightweightDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGILightweightDevice_CComPtr_struct_IDXGILightweightDevice(this: *mut ATL_CComPtr_struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIObject@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIObject_CComPtr_struct_IDXGIObject(this: *mut ATL_CComPtr_struct_IDXGIObject) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIObject) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIOutputDuplication@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIOutputDuplication_CComPtr_struct_IDXGIOutputDuplication(this: *mut ATL_CComPtr_struct_IDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResourceInternal2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResourceInternal2_CComPtr_struct_IDXGIResourceInternal2(this: *mut ATL_CComPtr_struct_IDXGIResourceInternal2) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResourceInternal2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResourceInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResourceInternal_CComPtr_struct_IDXGIResourceInternal(this: *mut ATL_CComPtr_struct_IDXGIResourceInternal) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResourceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISurface1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISurface1_CComPtr_struct_IDXGISurface1(this: *mut ATL_CComPtr_struct_IDXGISurface1) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISurface1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISurface@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISurface_CComPtr_struct_IDXGISurface(this: *mut ATL_CComPtr_struct_IDXGISurface) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UILockOwner@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ILockOwner_CComPtr_struct_ILockOwner(this: *mut ATL_CComPtr_struct_ILockOwner) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ILockOwner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUseCounted2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted2_CComPtr_struct_IUseCounted2(this: *mut ATL_CComPtr_struct_IUseCounted2) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUseCounted2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUseCounted@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted_CComPtr_struct_IUseCounted_2(this: *mut ATL_CComPtr_struct_IUseCounted) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUseCounted) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCDXGIOutput@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CDXGIOutput_CComPtr_class_CDXGIOutput(this: *mut ATL_CComPtr_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VIWarpPrivateAPI@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_IWarpPrivateAPI_CComPtr_class_IWarpPrivateAPI(this: *mut ATL_CComPtr_class_IWarpPrivateAPI) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_IWarpPrivateAPI) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VInterfaceAndModuleRef@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_InterfaceAndModuleRef_CComPtr_class_InterfaceAndModuleRef(this: *mut ATL_CComPtr_class_InterfaceAndModuleRef) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_InterfaceAndModuleRef) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrEx@VCDXGIOutput@@@@QEAA@XZ
pub unsafe fn CComPtrEx_class_CDXGIOutput_CComPtrEx_class_CDXGIOutput(this: *mut CComPtrEx_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComPtrEx_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CThreadLock@@QEAA@XZ
pub unsafe fn CThreadLock_CThreadLock(this: *mut CThreadLock) -> () {
    let address = crate::resolve(0x324e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CThreadLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x32568);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x325a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x325f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x325f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x325f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x325f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x325f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x325f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetDestSize@CDXGISwapChain@@UEAAJII@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetDestSize_unsigned_int__unsigned_int_____2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetDestSize_unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x325f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetDestSize_unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x325f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetSourceSize@CDXGISwapChain@@UEAAJII@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceSize_unsigned_int__unsigned_int_____2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceSize_unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x325f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceSize_unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x325f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapChainIndexToPresent@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_SwapChainIndexToPresent(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 {
    let address = crate::resolve(0x32624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Retrieve@CPrivateData@@QEBAXPEAX@Z
pub unsafe fn CPrivateData_Retrieve(this: *const CPrivateData, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x32658);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CPrivateData, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapter@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapter_CComPtr_struct_IDXGIAdapter(this: *mut ATL_CComPtr_struct_IDXGIAdapter) -> () {
    let address = crate::resolve(0x326b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCDXGIAdapter@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CDXGIAdapter_CComPtr_class_CDXGIAdapter(this: *mut ATL_CComPtr_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x326b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetFrameStatistics@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetFrameStatistics_CETWEvent_IDXGISwapChain_GetFrameStatistics(this: *mut CETWEvent_IDXGISwapChain_GetFrameStatistics) -> () {
    let address = crate::resolve(0x326f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetFrameStatistics) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIOutput@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIOutput_CComPtr_struct_IDXGIOutput(this: *mut ATL_CComPtr_struct_IDXGIOutput) -> () {
    let address = crate::resolve(0x327ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoHSDB@@QEAA@XZ
pub unsafe fn AutoHSDB_AutoHSDB(this: *mut AutoHSDB) -> () {
    let address = crate::resolve(0x327e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHSDB) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISwapChain@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISwapChain_CComPtr_struct_IDXGISwapChain(this: *mut ATL_CComPtr_struct_IDXGISwapChain) -> () {
    let address = crate::resolve(0x32820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RotateBackBufferIdentities@?$CRotateBackBufferIdentities@UCDXGISwapChainWrapper@@@@QEAAJ_N@Z
pub unsafe fn CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper_RotateBackBufferIdentities(this: *mut CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper, p0: bool) -> i32 {
    let address = crate::resolve(0x3285c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ObjectLock@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock_ObjectLock(this: *mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () {
    let address = crate::resolve(0x32a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741653___class_Valid__1073741790___class_Valid__1073741637___class_Valid__2147483611___class_Valid__1073740008___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x32a9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741275___class_Valid__1073741823___class_Valid__1073741789___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x32b04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741275___class_Valid__1073741789___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x32b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741275___class_Valid__1073741823___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x32bb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741275___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x32c08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIOutputDuplication@@QEAA@XZ
pub unsafe fn CDXGIOutputDuplication_CDXGIOutputDuplication() -> () {
    let address = crate::resolve(0x32c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x32da8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAD@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x32df4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAACH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x32e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x32e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutputDuplication_AcquireNextFrame(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x32ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertNTStatusToHResult@CDXGIOutputDuplication@@AEAAJJ@Z
pub unsafe fn CDXGIOutputDuplication_ConvertNTStatusToHResult(this: *mut CDXGIOutputDuplication, p0: i32) -> i32 {
    let address = crate::resolve(0x33858);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIOutputDuplication@@QEAAXXZ
pub unsafe fn CDXGIOutputDuplication_FinalRelease(this: *mut CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x338d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z
pub unsafe fn CDXGIOutputDuplication_GetFrameDirtyRects(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z
pub unsafe fn CDXGIOutputDuplication_GetFrameMoveRects(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z
pub unsafe fn CDXGIOutputDuplication_GetFramePointerShape(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIOutputDuplication_GetParent(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Initialize@CDXGIOutputDuplication@@QEAAJPEAUIUnknown@@PEAVCDXGIBaseAdapter@@PEAVCDXGIOutput@@AEBUDXGI_OUTDUPL_DESC@@IPEBW4DXGI_FORMAT@@I@Z
pub unsafe fn CDXGIOutputDuplication_Initialize(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: u32) -> i32 {
    let address = crate::resolve(0x33eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsEqualObject@?$CComPtrBase@UIDXGISurface@@@ATL@@QEAA_NPEAUIUnknown@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGISurface_IsEqualObject(this: *mut ATL_CComPtrBase_struct_IDXGISurface, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x34684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGISurface, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CDXGIOutputDuplication_MapDesktopSurface(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ
pub unsafe fn CDXGIOutputDuplication_ReleaseFrame(this: *mut CDXGIOutputDuplication) -> i32 {
    let address = crate::resolve(0x34940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIOutput_ReleaseLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x34c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIOutput_TakeLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x34c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ
pub unsafe fn CDXGIOutputDuplication_UnMapDesktopSurface(this: *mut CDXGIOutputDuplication) -> i32 {
    let address = crate::resolve(0x34c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WarpBeginSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@@Z
pub unsafe fn CDXGIOutputDuplication_WarpBeginSystemMemoryCreation(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x34d78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WarpEndSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@J@Z
pub unsafe fn CDXGIOutputDuplication_WarpEndSystemMemoryCreation(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x34db4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateMandatoryAcl@@YAJPEAXPEAPEAU_ACL@@@Z
pub unsafe fn CreateMandatoryAcl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x350a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DxSecurityAttributesCreate@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z
pub unsafe fn DxSecurityAttributesCreate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x351b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitMutex@CDXGIMutexInSeparateThread@@QEAAJPEBG@Z
pub unsafe fn CDXGIMutexInSeparateThread_InitMutex(this: *mut CDXGIMutexInSeparateThread, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAJXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_InitThread(this: *mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> i32 {
    let address = crate::resolve(0x3546c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHandleIntegrityLevel@@YAJPEAX0@Z
pub unsafe fn SetHandleIntegrityLevel(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x355ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1_com_error@@UEAA@XZ
pub unsafe fn com_error_com_error(this: *mut com_error) -> () {
    let address = crate::resolve(0x356f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E_com_error@@UEAAPEAXI@Z
pub unsafe fn com_error_vector_deleting_destructor(this: *mut com_error, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x35740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G_com_error@@UEAAPEAXI@Z
pub unsafe fn com_error_scalar_deleting_destructor(this: *mut com_error, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x35740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlComPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@@Z
pub unsafe fn ATL_AtlComPtrAssign(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x35778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGIAdapter@@QEAAXXZ
pub unsafe fn CDXGIAdapter_ETWWrite(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0x357d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_GetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InlineIsEqualUnknown@ATL@@YAHAEBU_GUID@@@Z
pub unsafe fn ATL_InlineIsEqualUnknown(this: *mut ATL, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLda@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_IsLda(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0x35a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_MismatchedVendorLda(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0x35a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z
pub unsafe fn CDestructionNotifier_RegisterDestructionCallback(this: *mut CDestructionNotifier, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_SetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x35c2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z
pub unsafe fn CDestructionNotifier_UnregisterDestructionCallback(this: *mut CDestructionNotifier, p0: u32) -> i32 {
    let address = crate::resolve(0x35fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?next@OutputEnumerator@@QEAAPEBGXZ
pub unsafe fn OutputEnumerator_next(this: *mut OutputEnumerator) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x36330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OutputEnumerator) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$00@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$01@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$02@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$03@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$0A@@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$00@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x36780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$01@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x36790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$02@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x367a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$03@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x367c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x367e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$09@@YAXPEAEPEAM@Z
pub unsafe fn Sample_10(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BI@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_24(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36ed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BM@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_28(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BN@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_29(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FH@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_87(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FL@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_91(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FI@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_88(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FJ@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_89(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x37030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x370b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3714c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x371e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x371e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37284);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x373bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x373bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x373bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37458);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x374f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37588);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x376e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37848);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x378f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x378f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x378f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x379a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x379a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37a58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37a58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37a58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37a58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37b08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37b08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37bb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37bb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37d18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37d18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37dac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37dac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37e5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37e5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38368);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3846c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3846c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38674);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3887c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38a14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38be8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38c84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38dbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38dbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38dbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38dbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38ecc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38ecc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38fdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38fdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$00@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_1(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x390f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$01@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_2(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x39100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$02@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_3(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x39110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$03@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_4(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x39120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_0(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x39130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$09@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_10(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BI@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_24(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x391f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BM@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_28(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x392e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BN@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_29(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x392e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FF@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_85(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x393a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FG@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_86(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FH@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_87(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x394f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FI@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_88(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x394f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FL@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_91(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x394f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FJ@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_89(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x395b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3a844);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADDF@@@V?$Valid@$0MABOADFM@@@V?$Valid@$0EABOADEM@@@V?$Valid@$0MABOADDJ@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741823___class_Valid__1071775742___class_Valid__1071774923___class_Valid__1071774884___class_Valid_1075708748___class_Valid__1071774919___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3a874);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0MABOAAAM@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1071775738___class_Valid__1071775739___class_Valid__1071775732___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3a8e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3a930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADDD@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADEB@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1071774972___class_Valid__1071774925___class_Valid__1073741130___class_Valid__1071775742___class_Valid__1071774911___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3a968);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIOutputDuplication@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CComObject_class_CDXGIOutputDuplication(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ac38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CClosestMMHelper@@QEAA@AEBUDXGI_MODE_DESC1@@AEBVCDXGIModeDesc@@@Z
pub unsafe fn CClosestMMHelper_CClosestMMHelper(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3aca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIModeDesc@@QEAA@AEBU_devicemodeW@@@Z
pub unsafe fn CDXGIModeDesc_CDXGIModeDesc_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ada0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_FindClosestMatchingMode@@QEAA@PEAXPEBUDXGI_MODE_DESC@@1PEBUIUnknown@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_FindClosestMatchingMode_CETWEvent_IDXGIOutput_FindClosestMatchingMode(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ae68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetDisplaySurfaceData@@QEAA@PEAXPEAUIDXGISurface@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplaySurfaceData_CETWEvent_IDXGIOutput_GetDisplaySurfaceData(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b078);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetFrameStatistics@@QEAA@PEAXPEBUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetFrameStatistics_CETWEvent_IDXGIOutput_GetFrameStatistics(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b128);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetGammaControl@@QEAA@PEAXPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControl_CETWEvent_IDXGIOutput_GetGammaControl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b1ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetGammaControlCapabilities@@QEAA@PEAXPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControlCapabilities_CETWEvent_IDXGIOutput_GetGammaControlCapabilities(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b2d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_SetDisplaySurface@@QEAA@PEAXPEAUIDXGISurface@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_SetDisplaySurface_CETWEvent_IDXGIOutput_SetDisplaySurface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_SetGammaControl@@QEAA@PEAXPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_SetGammaControl_CETWEvent_IDXGIOutput_SetGammaControl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b434);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_TakeOwnership@@QEAA@PEAXPEBUIUnknown@@H@Z
pub unsafe fn CETWEvent_IDXGIOutput_TakeOwnership_CETWEvent_IDXGIOutput_TakeOwnership(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x3b51c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CSourceBitsDIBSection@@QEAA@AEBUDXGI_SURFACE_DESC@@PEAPEAUHDC__@@@Z
pub unsafe fn CSourceBitsDIBSection_CSourceBitsDIBSection(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b5e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CComObject_class_CDXGIOutputDuplication_2(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x3b7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIOutputDuplication@@QEAA@XZ
pub unsafe fn CDXGIOutputDuplication_CDXGIOutputDuplication_2(this: *mut CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x3b86c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_FindClosestMatchingMode@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_FindClosestMatchingMode_CETWEvent_IDXGIOutput_FindClosestMatchingMode_2(this: *mut CETWEvent_IDXGIOutput_FindClosestMatchingMode) -> () {
    let address = crate::resolve(0x3b9bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_FindClosestMatchingMode) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetDisplaySurfaceData@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplaySurfaceData_CETWEvent_IDXGIOutput_GetDisplaySurfaceData_2(this: *mut CETWEvent_IDXGIOutput_GetDisplaySurfaceData) -> () {
    let address = crate::resolve(0x3ba8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetDisplaySurfaceData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetFrameStatistics@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetFrameStatistics_CETWEvent_IDXGIOutput_GetFrameStatistics_2(this: *mut CETWEvent_IDXGIOutput_GetFrameStatistics) -> () {
    let address = crate::resolve(0x3baf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetFrameStatistics) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetGammaControl@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControl_CETWEvent_IDXGIOutput_GetGammaControl_2(this: *mut CETWEvent_IDXGIOutput_GetGammaControl) -> () {
    let address = crate::resolve(0x3bb5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetGammaControl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetGammaControlCapabilities@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControlCapabilities_CETWEvent_IDXGIOutput_GetGammaControlCapabilities_2(this: *mut CETWEvent_IDXGIOutput_GetGammaControlCapabilities) -> () {
    let address = crate::resolve(0x3bbc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetGammaControlCapabilities) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_SetDisplaySurface@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_SetDisplaySurface_CETWEvent_IDXGIOutput_SetDisplaySurface_2(this: *mut CETWEvent_IDXGIOutput_SetDisplaySurface) -> () {
    let address = crate::resolve(0x3bc2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_SetDisplaySurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_SetGammaControl@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_SetGammaControl_CETWEvent_IDXGIOutput_SetGammaControl_2(this: *mut CETWEvent_IDXGIOutput_SetGammaControl) -> () {
    let address = crate::resolve(0x3bc94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_SetGammaControl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_TakeOwnership@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_TakeOwnership_CETWEvent_IDXGIOutput_TakeOwnership_2(this: *mut CETWEvent_IDXGIOutput_TakeOwnership) -> () {
    let address = crate::resolve(0x3bcfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_TakeOwnership) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??8CDXGIModeDesc@@QEBA_NAEBV0@@Z
pub unsafe fn CDXGIModeDesc_operator(this: *const CDXGIModeDesc, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3bd64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIModeDesc, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAACI@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x3bdc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3be80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3be80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBits@@UEAAPEAXI@Z
pub unsafe fn CSourceBits_vector_deleting_destructor(this: *mut CSourceBits, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3bec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBits@@UEAAPEAXI@Z
pub unsafe fn CSourceBits_scalar_deleting_destructor(this: *mut CSourceBits, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3bec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBitsDIBSection@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsDIBSection_vector_deleting_destructor(this: *mut CSourceBitsDIBSection, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3bef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBitsDIBSection@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsDIBSection_scalar_deleting_destructor(this: *mut CSourceBitsDIBSection, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3bef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBitsExistingDXGISurface@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsExistingDXGISurface_vector_deleting_destructor(this: *mut CSourceBitsExistingDXGISurface, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3bf60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBitsExistingDXGISurface@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsExistingDXGISurface_scalar_deleting_destructor(this: *mut CSourceBitsExistingDXGISurface, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3bf60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_1_CloserDMF(this: *const CCloserDMF_1, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3c390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_1, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_2_CloserDMF(this: *const CCloserDMF_2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3c3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_3_CloserDMF(this: *const CCloserDMF_3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3c440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_4_CloserDMF(this: *const CCloserDMF_4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3c4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_0_CloserDMF(this: *const CCloserDMF_0, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3c550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_0, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertingRotatingStretchBlt@@YAXPEAVCSourceBits@@PEAUIDXGIResource@@PEBUSUBRESOURCE_BLT_MAP@@PEAUIDXGIFactory@@@Z
pub unsafe fn ConvertingRotatingStretchBlt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3c598);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIOutputDuplication@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e148);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyAllDuplicateOutputKernelContexts@CDXGIOutput@@QEAAXXZ
pub unsafe fn CDXGIOutput_DestroyAllDuplicateOutputKernelContexts(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x3e23c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z
pub unsafe fn CDXGIOutput_DuplicateOutput1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e2a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z
pub unsafe fn CDXGIOutput_DuplicateOutput(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktop@CDXGIOutput@@QEAAXAEAVCDXGIModeDesc@@K@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x3e5b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktopWithQDC@CDXGIOutput@@QEAAXAEAUDXGI_MODE_DESC1@@I@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktopWithQDC(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x3e6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromRemoteDesktop@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGIOutput_FillModeDescFromRemoteDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e95c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingMode1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ea20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingMode(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ead0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeFromDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ec90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeImpl@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@K@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x3ed44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeValidate@CDXGIOutput@@QEAAXPEBXPEAX@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeValidate(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3f56c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CSourceBitsExistingDXGISurface_GetDesc(this: *mut CSourceBitsExistingDXGISurface, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3f640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceData1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceData(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceDataForDIB@CDXGIOutput@@QEAAJPEAVCDXGISurfaceDIBSection@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceDataForDIB(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x402f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatistics(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x406d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4084c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CDXGIOutput_GetGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CDXGIOutput_GetGammaControlCapabilities(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40b10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMonitorRect@CDXGIOutput@@QEAAXPEAUtagRECT@@@Z
pub unsafe fn CDXGIOutput_GetMonitorRect(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x41260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOwnerDevice@CDXGIOutput@@AEAAJPEAPEAUIDXGIDeviceInternal3@@PEAPEAUILockOwner@@@Z
pub unsafe fn CDXGIOutput_GetOwnerDevice(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCompatibleWithDevice@@YA_NPEAUIUnknown@@PEAUIDXGIDeviceSubObject@@@Z
pub unsafe fn IsCompatibleWithDevice(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4147c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CSourceBitsExistingDXGISurface_Map(this: *mut CSourceBitsExistingDXGISurface, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x41570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z
pub unsafe fn CDXGIOutput_ModifyGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x415c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Pack@R8G8B8A8_UINT@@QEAAXIIII@Z
pub unsafe fn R8G8B8A8_UINT_Pack(this: *mut R8G8B8A8_UINT, p0: u32, p1: u32, p2: u32, p3: u32) -> () {
    let address = crate::resolve(0x4172c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut R8G8B8A8_UINT, u32, u32, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_QueryInterface(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x417b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_QueryInterface(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x417d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_QueryInterface(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x417d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_Release(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 {
    let address = crate::resolve(0x417f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseOwnership@CDXGIOutput@@UEAAXXZ
pub unsafe fn CDXGIOutput_ReleaseOwnership(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x41860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResolvingNonConvertingCopy@@YAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1PEBUSUBRESOURCE_BLT_MAP@@@Z
pub unsafe fn ResolvingNonConvertingCopy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x41870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z
pub unsafe fn CDXGIOutput_SetDisplaySurface(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGamma@CDXGIOutput@@IEAAJI@Z
pub unsafe fn CDXGIOutput_SetGamma(this: *mut CDXGIOutput, p0: u32) -> i32 {
    let address = crate::resolve(0x41b64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CDXGIOutput_SetGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHudSupported@CDXGIOutput@@QEBAX_N@Z
pub unsafe fn CDXGIOutput_SetHudSupported(this: *const CDXGIOutput, p0: bool) -> () {
    let address = crate::resolve(0x41dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIOutput, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z
pub unsafe fn CDXGIOutput_TakeOwnership(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x41e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ
pub unsafe fn CSourceBitsExistingDXGISurface_Unmap(this: *mut CSourceBitsExistingDXGISurface) -> () {
    let address = crate::resolve(0x41fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ValidModeDesc@@YA_NPEAUDXGI_MODE_DESC1@@PEAUIDXGIDeviceInternal3@@PEBDPEAUIDXGIFactory@@@Z
pub unsafe fn ValidModeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x42008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z
pub unsafe fn CDXGIOutput_WaitForVBlankOrObjects(this: *mut CDXGIOutput, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x420e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?gammaToLinear@@YAMM@Z
pub unsafe fn gammaToLinear(p0: f32) -> f32 {
    let address = crate::resolve(0x427a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?linearToGamma@@YAMM@Z
pub unsafe fn linearToGamma(p0: f32) -> f32 {
    let address = crate::resolve(0x427dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?toFloat32_AsUINT32Bits@float16@@QEBAIXZ
pub unsafe fn float16_toFloat32_AsUINT32Bits(this: *const float16) -> u32 {
    let address = crate::resolve(0x42b58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const float16) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SQMProfileEvent@@YAXKK@Z
pub unsafe fn SQMProfileEvent(p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x430b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECModule@@UEAAPEAXI@Z
pub unsafe fn CModule_vector_deleting_destructor(this: *mut CModule, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x437d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCModule@@UEAAPEAXI@Z
pub unsafe fn CModule_scalar_deleting_destructor(this: *mut CModule, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x437d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??_V@YAXPEAX@Z
pub unsafe fn operator_delete_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x438d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireExclusiveModeMutex@CModule@@QEAAJXZ
pub unsafe fn CModule_AcquireExclusiveModeMutex(this: *mut CModule) -> i32 {
    let address = crate::resolve(0x438dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z
pub unsafe fn ATL_CAtlModuleT_class_CModule_AddCommonRGSReplacements(this: *mut ATL_CAtlModuleT_class_CModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModuleT_class_CModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlCallTermFunc@ATL@@YAXPEAU_ATL_MODULE70@1@@Z
pub unsafe fn ATL_AtlCallTermFunc(this: *mut ATL, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x439b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CheckDxgiDebugDll@@YAXXZ
pub unsafe fn CheckDxgiDebugDll() -> () {
    let address = crate::resolve(0x43a2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIGetDebugInterface1Impl@@YAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn DXGIGetDebugInterface1Impl(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIOutputMessage@@YAXP6AXPEBD@ZIKKPEAX0@Z
pub unsafe fn DXGIOutputMessage(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x43c7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWRundown@CLazyModule@@QEAAXXZ
pub unsafe fn CLazyModule_ETWRundown(this: *mut CLazyModule) -> () {
    let address = crate::resolve(0x43e1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_ETWWrite(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x44168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z
pub unsafe fn ATL_CAtlModule_GetGITPtr(this: *mut ATL_CAtlModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveGlobalDCompositionInfo@CLazyModule@@QEAAXPEAUHWND__@@PEAUIUnknown@@_N@Z
pub unsafe fn CLazyModule_RemoveGlobalDCompositionInfo(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x4455c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z
pub unsafe fn CModule_SDKLoadLibraryW(this: *mut CModule, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SafeAddUse@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAHXZ
pub unsafe fn CMTUseCountedObjectRootEx_struct_ILockOwner_SafeAddUse(this: *mut CMTUseCountedObjectRootEx_struct_ILockOwner) -> i32 {
    let address = crate::resolve(0x44904);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObjectRootEx_struct_ILockOwner) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateGlobalDCompositionInfo@CLazyModule@@QEAAXPEAUHWND__@@PEAUIUnknown@@_N1@Z
pub unsafe fn CLazyModule_UpdateGlobalDCompositionInfo(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x44980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$NodeIndexFromQueue@UID3D12Device@@@@YAIPEAUID3D12CommandQueue@@@Z
pub unsafe fn NodeIndexFromQueue_struct_ID3D12Device(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x45f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@PEAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CMTUseCountedObject_class_CDXGIIndirectSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x46dec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CD3DX11ON12_RESOURCE_DESC_FROM11@@QEAA@AEBUD3D11_TEXTURE2D_DESC@@@Z
pub unsafe fn CD3DX11ON12_RESOURCE_DESC_FROM11_CD3DX11ON12_RESOURCE_DESC_FROM11(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIFactory_CreateSwapChain@@QEAA@PEAXPEBUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEBQEAUIDXGISwapChain@@@Z
pub unsafe fn CETWEvent_IDXGIFactory_CreateSwapChain_CETWEvent_IDXGIFactory_CreateSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIFactory_GetWindowAssociation@@QEAA@PEAXPEBQEAUHWND__@@@Z
pub unsafe fn CETWEvent_IDXGIFactory_GetWindowAssociation_CETWEvent_IDXGIFactory_GetWindowAssociation(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47264);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0InterfaceAndModuleRef@@QEAA@PEAUIUnknown@@PEAUHINSTANCE__@@@Z
pub unsafe fn InterfaceAndModuleRef_InterfaceAndModuleRef(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SPerNodeData@SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerNodeData_SPerNodeData() -> () {
    let address = crate::resolve(0x473a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerQueueTypeData() -> () {
    let address = crate::resolve(0x473b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_com_error@@QEAA@AEBV0@@Z
pub unsafe fn com_error_com_error_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4743c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CMTUseCountedObject_class_CDXGIIndirectSwapChain_2(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x475fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGISurfaceDIBSection@@QEAA@XZ
pub unsafe fn CDXGISurfaceDIBSection_CDXGISurfaceDIBSection(this: *mut CDXGISurfaceDIBSection) -> () {
    let address = crate::resolve(0x476bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISurfaceDIBSection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_CreateSwapChain@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_CreateSwapChain_CETWEvent_IDXGIFactory_CreateSwapChain_2(this: *mut CETWEvent_IDXGIFactory_CreateSwapChain) -> () {
    let address = crate::resolve(0x476fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_CreateSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_GetWindowAssociation@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_GetWindowAssociation_CETWEvent_IDXGIFactory_GetWindowAssociation_2(this: *mut CETWEvent_IDXGIFactory_GetWindowAssociation) -> () {
    let address = crate::resolve(0x47764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_GetWindowAssociation) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x477cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@QEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x477f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@QEAA@XZ
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x47814);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@QEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x4782c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1InterfaceAndModuleRef@@UEAA@XZ
pub unsafe fn InterfaceAndModuleRef_InterfaceAndModuleRef_2(this: *mut InterfaceAndModuleRef) -> () {
    let address = crate::resolve(0x47864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ObjectLock@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__ObjectLock_ObjectLock(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__ObjectLock) -> () {
    let address = crate::resolve(0x478bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SPerNodeData@SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerNodeData_SPerNodeData_2(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerNodeData) -> () {
    let address = crate::resolve(0x478f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerNodeData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerQueueTypeData_2(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData) -> () {
    let address = crate::resolve(0x47948);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4SAdapterDesc@@QEAAAEAU0@AEBU0@@Z
pub unsafe fn SAdapterDesc_operator_2(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47bc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??R?$unique_usecntptr_deleter@UIDXGIResource@@@@QEBAXPEAUIDXGIResource@@@Z
pub unsafe fn unique_usecntptr_deleter_struct_IDXGIResource_operator(this: *const unique_usecntptr_deleter_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const unique_usecntptr_deleter_struct_IDXGIResource, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_vector_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_scalar_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EInterfaceAndModuleRef@@UEAAPEAXI@Z
pub unsafe fn InterfaceAndModuleRef_vector_deleting_destructor(this: *mut InterfaceAndModuleRef, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GInterfaceAndModuleRef@@UEAAPEAXI@Z
pub unsafe fn InterfaceAndModuleRef_scalar_deleting_destructor(this: *mut InterfaceAndModuleRef, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_AddRef(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x48030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_ApplicationPresentationMode(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CloseAdapters@CDXGIFactory@@AEAAXAEAU_D3DKMT_ENUMADAPTERS2@@P6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z
pub unsafe fn CDXGIFactory_CloseAdapters(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x486c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CommandListSubmitted@SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAAXXZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_CommandListSubmitted(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData) -> () {
    let address = crate::resolve(0x488fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z
pub unsafe fn CDXGIFactory_CreateDecodeSwapChainForCompositionSurfaceHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDisplaySwapChainInternal@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_CreateDisplaySwapChainInternal(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48be8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateIndirectSwapChainImpl@CDXGIFactory@@AEAAJPEAUIDXGIDevice@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z
pub unsafe fn CDXGIFactory_CreateIndirectSwapChainImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48dc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48fcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChain_2(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDDA(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForCoreWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForHwnd(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForHwndImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForHwndImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXPEAV1@@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a9a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CDXGIFactory_DumpObject(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4aa40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DumpProducer@CDXGIFactory@@UEAAJXZ
pub unsafe fn CDXGIFactory_DumpProducer(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x4adc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_ETWWrite(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x4afc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapterFromHandle@CDXGIFactory@@QEAAJIPEAPEAUIDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_EnumAdapterFromHandle(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b61c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_EnumWarpAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EscapeCB@@YAJPEAXPEBU_D3DDDICB_ESCAPE@@@Z
pub unsafe fn EscapeCB(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain_GetDevice(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetDevice(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@?QIDXGIIndirectSwapChain@@CDXGIIndirectSwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain__IDXGIIndirectSwapChain_GetParent(this: *mut CDXGIIndirectSwapChain__IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain__IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_GetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ca20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4_GetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ca20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIFactory_GetPrivateData(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4cb20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGISwapChain_GetPrivateData(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4cb30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z
pub unsafe fn CDXGIFactory_GetSharedResourceAdapterLuid(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4cb40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z
pub unsafe fn CDXGIFactory_GetSummaryInfoQueueMessageID(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4cbe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z
pub unsafe fn CDXGIFactory_GetWindowAssociation(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4cbf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CDXGISurfaceDIBSection@@QEAAJII@Z
pub unsafe fn CDXGISurfaceDIBSection_Init(this: *mut CDXGISurfaceDIBSection, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4cd38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISurfaceDIBSection, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowCloaked@@YAHPEAUHWND__@@@Z
pub unsafe fn IsWindowCloaked(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowTransparent@@YAHPEAUHWND__@@PEAUtagWINDOWINFO@@@Z
pub unsafe fn IsWindowTransparent(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LOEnter@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_LOEnter(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x4d410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOLeave@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_LOLeave(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x4d430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOTryEnter@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_LOTryEnter(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x4d450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?OnAltEnter@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_OnAltEnter(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x4d48c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryHybridDiscreteList@@YAHPEAGI@Z
pub unsafe fn QueryHybridDiscreteList(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4e65c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryHybridVetoList@@YAHXZ
pub unsafe fn QueryHybridVetoList() -> i32 {
    let address = crate::resolve(0x4e6f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_QueryInterface(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@InterfaceAndModuleRef@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn InterfaceAndModuleRef_QueryInterface(this: *mut InterfaceAndModuleRef, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_Release(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x4e7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@InterfaceAndModuleRef@@UEAAKXZ
pub unsafe fn InterfaceAndModuleRef_Release(this: *mut InterfaceAndModuleRef) -> u32 {
    let address = crate::resolve(0x4ea00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReparentOutputs@@YAXPEAUSAdapterDesc@@0@Z
pub unsafe fn ReparentOutputs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4eb1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ee20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ee40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ee40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIFactory_SetPrivateData(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ee40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGISwapChain_SetPrivateData(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ee60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x4ee7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x4ee7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x4ee7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateDataHelper(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x4f170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateDataInterface(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIFactory_SetPrivateDataInterface(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TryCreateWatchdogThread@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_TryCreateWatchdogThread(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x4f4fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCDestroy(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x4f610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_UCDestroy(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> () {
    let address = crate::resolve(0x4f610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCReleaseUse(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x4f640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0CGDAAF@@@V?$Valid@$0CGDAAI@@@V?$Valid@$0IACGDAAB@@@V?$Valid@$0IACGDAAF@@@V?$Valid@$0IACGDAAH@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_2502661___class_Valid_2502664___class_Valid__2144980991___class_Valid__2144980987___class_Valid__2144980985___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x500e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147467263___class_Valid__2147024809___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x50134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IHKAAAG@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270523___class_Valid_142213126___class_Valid_142213127___class_Valid__2005270518___class_Valid_142213121___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x50174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_DXGIContract_class_Valid_0___class_Valid__2147467262___class_Valid__2147467261___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270523___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x501d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2005270523___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x50224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGISwapChain_ResizeTarget@@QEAA@PEAXPEBUDXGI_MODE_DESC@@@Z
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeTarget_CETWEvent_IDXGISwapChain_ResizeTarget(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x50254);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CMapHelper@@QEAA@PEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@II@Z
pub unsafe fn CMapHelper_CMapHelper(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> () {
    let address = crate::resolve(0x50318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$AutoHDC@V?$CComPtr@UIDXGISurface1@@@ATL@@@@QEAA@XZ
pub unsafe fn AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1_AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1(this: *mut AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1) -> () {
    let address = crate::resolve(0x5038c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_ResizeTarget@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeTarget_CETWEvent_IDXGISwapChain_ResizeTarget_2(this: *mut CETWEvent_IDXGISwapChain_ResizeTarget) -> () {
    let address = crate::resolve(0x50414);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_ResizeTarget) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CMapHelper@@QEAA@XZ
pub unsafe fn CMapHelper_CMapHelper_2(this: *mut CMapHelper) -> () {
    let address = crate::resolve(0x5047c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMapHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$CComPtrEx@VCDXGIOutput@@@@QEAAPEAVCDXGIOutput@@PEAV1@@Z
pub unsafe fn CComPtrEx_class_CDXGIOutput_operator(this: *mut CComPtrEx_class_CDXGIOutput, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x504a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComPtrEx_class_CDXGIOutput, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x504e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x504e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x504e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x504e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x504e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x504e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x504e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x504e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x504e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@USAPIETWHelper@?1??PresentBuffer@CDXGISwapChain@@UEAAJIII@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__PresentBuffer_unsigned_int__unsigned_int__unsigned_int_____2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__PresentBuffer_unsigned_int__unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x5052c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__PresentBuffer_unsigned_int__unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x505a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBufferDecode@CDXGISwapChain@@QEAAJPEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChain_AcquireBufferDecode(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x50610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireNextIndirectBuffer@CDXGISwapChain@@AEAAJXZ
pub unsafe fn CDXGISwapChain_AcquireNextIndirectBuffer(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x50688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?AddAppCompatHighDPIAwareRegKey@@YAXXZ
pub unsafe fn AddAppCompatHighDPIAwareRegKey() -> () {
    let address = crate::resolve(0x5076c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?AddUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_AddUseBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x50988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AppPreventedFlip@CDXGISwapChain@@QEBAXXZ
pub unsafe fn CDXGISwapChain_AppPreventedFlip(this: *const CDXGISwapChain) -> () {
    let address = crate::resolve(0x50a08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Attach@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAXPEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_Attach(this: *mut ATL_CComPtrBase_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x50af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIResource, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Blt@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1K@Z
pub unsafe fn CDXGISwapChainWrapper_Blt(this: *mut CDXGISwapChainWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> () {
    let address = crate::resolve(0x50b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?BltRegion@CDXGISwapChain@@QEAAXPEAUIDXGIResource@@0PEBUSUBRESOURCE_BLT_MAP@@PEAUHRGN__@@PEBUtagPOINT@@@Z
pub unsafe fn CDXGISwapChain_BltRegion(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x50bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z
pub unsafe fn CDXGISwapChain_CheckDirectFlipSupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z
pub unsafe fn CDXGISwapChain_CheckMultiplaneOverlaySupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@QEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH11@Z
pub unsafe fn CDXGISwapChain_CheckMultiplaneOverlaySupportInternal(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CopyFrontToBack@CDXGISwapChain@@QEAAJXZ
pub unsafe fn CDXGISwapChain_CopyFrontToBack(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x514f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateFocusProxyWindow@CDXGISwapChain@@QEAAXAEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_CreateFocusProxyWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x51584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateHybridFSSurfaces@CDXGISwapChain@@AEAAJIIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn CDXGISwapChain_CreateHybridFSSurfaces(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x515e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreatePresentViaGdiTempSurface@CDXGISwapChain@@AEAAXXZ
pub unsafe fn CDXGISwapChain_CreatePresentViaGdiTempSurface(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x51db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxyFlipHelper@CDXGISwapChain@@AEAAJPEBUDXGI_SURFACE_DESC@@IIIIIPEAXPEBIPEAPEAUIDXGIResource@@_N4@Z
pub unsafe fn CDXGISwapChain_CreateProxyFlipHelper(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: bool, p10: bool) -> i32 {
    let address = crate::resolve(0x51f08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// Method | PDB Internal | ABI __cdecl | ?DeviceInternalPresent@CDXGISwapChain@@IEAAJPEBUDXGI_PRESENTSURFACE@@PEBQEAUIDXGIResource@@IPEAU3@PEAXII@Z
pub unsafe fn CDXGISwapChain_DeviceInternalPresent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x52268);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?EmulateScalingNone@CDXGISwapChain@@QEAAXAEAU_D3DKMT_PRESENT@@AEAU_D3DKMT_DIRTYREGIONS@@AEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_EmulateScalingNone(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x52334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z
pub unsafe fn CDXGISwapChain_EmulateXBOXBehavior(this: *mut CDXGISwapChain, p0: i32) -> () {
    let address = crate::resolve(0x52640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ExplicitSynch@CDXGISwapChain@@IEAAXI@Z
pub unsafe fn CDXGISwapChain_ExplicitSynch(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x5270c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FLOAT_to_SRGB@@YAMM@Z
pub unsafe fn FLOAT_to_SRGB(p0: f32) -> f32 {
    let address = crate::resolve(0x52910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipHybridPrimary@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@IPEAU_D3DKMT_PRESENT@@@Z
pub unsafe fn CDXGISwapChain_FlipHybridPrimary(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52954);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z
pub unsafe fn CDXGISwapChain_GetBackgroundColor(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetChildDeviceRemovedReason@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetChildDeviceRemovedReason(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCompositionSurface(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainedOutputHwnd@@YAJPEAUHWND__@@PEAVCDXGIFactory@@AEBV?$CComPtr@VCDXGIAdapter@@@ATL@@PEAPEAUIDXGIOutput@@@Z
pub unsafe fn GetContainedOutputHwnd(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x531b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCoreWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x532a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ
pub unsafe fn CDXGISwapChain_GetCurrentBackBufferIndex(this: *mut CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x53300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCurrentCommandQueue(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentProxySurface@CDXGISwapChain@@IEAAPEAUIDXGIResource@@XZ
pub unsafe fn CDXGISwapChain_GetCurrentProxySurface(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x533c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z
pub unsafe fn CDXGISwapChain_GetDestSize(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x533f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatistics(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x534d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsPartner(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsTest(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z
pub unsafe fn CDXGISwapChain_GetFullscreenDesc(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z
pub unsafe fn CDXGISwapChain_GetHwnd(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn CDXGISwapChain_GetMatrixTransform(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x536a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z
pub unsafe fn CDXGISwapChain_GetMaximumFrameLatency(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x537b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMonitorRect@CDXGISwapChain@@IEBAHPEAUHWND__@@PEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetMonitorRect(this: *const CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53898);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayPriority@CDXGISwapChain@@IEAAXPEAH0@Z
pub unsafe fn CDXGISwapChain_GetMultiplaneOverlayPriority(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x539d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetParent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGISwapChain_GetRotation(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetSourceRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z
pub unsafe fn CDXGISwapChain_GetSourceSize(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetTargetRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ
pub unsafe fn CDXGISwapChain_HasProxyFrontBufferSurface(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x53f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IncreaseBufferCountForeFSE@CDXGISwapChain@@QEAAXAEAI@Z
pub unsafe fn CDXGISwapChain_IncreaseBufferCountForeFSE(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x53f14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InternalUCQueryInterface@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@ATL@@KAEBU_GUID@@PEAPEAX@Z
pub unsafe fn InternalUCQueryInterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIndirectUsingPrimaries@CDXGISwapChain@@AEAA_NPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_IsIndirectUsingPrimaries(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x54070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRectInSize@@YA_NPEBUtagRECT@@II@Z
pub unsafe fn IsRectInSize(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> bool {
    let address = crate::resolve(0x54164);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRedirected@CDXGISwapChain@@IEBA_NXZ
pub unsafe fn CDXGISwapChain_IsRedirected(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x541c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ
pub unsafe fn CDXGISwapChain_IsTemporaryMonoSupported(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x54200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTemporaryMonoSupportedImpl@CDXGISwapChain@@QEAAHXZ
pub unsafe fn CDXGISwapChain_IsTemporaryMonoSupportedImpl(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x54238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareIndirectPresent@CDXGISwapChain@@AEAAJI@Z
pub unsafe fn CDXGISwapChain_PrepareIndirectPresent(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x54260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z
pub unsafe fn CDXGISwapChain_PresentBuffer(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x54390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentViaGDI@CDXGISwapChain@@QEAAJPEBUtagRECT@@I0@Z
pub unsafe fn CDXGISwapChain_PresentViaGDI(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x545d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ProxyFlipBufferIndex@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_ProxyFlipBufferIndex(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 {
    let address = crate::resolve(0x547d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPublicUseCountWatcher_QueryInterface(this: *mut CPublicUseCountWatcher, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReCreateSwapchainBufferForProtection@CDXGISwapChain@@IEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_ReCreateSwapchainBufferForProtection(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5482c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecreateWindowedBuffers@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_RecreateWindowedBuffers(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x54a6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGIDeviceInternal3@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGIDeviceInternal3_Release(this: *mut ATL_CComPtrBase_struct_IDXGIDeviceInternal3) -> () {
    let address = crate::resolve(0x54e94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIDeviceInternal3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGIIndirectSwapChain@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGIIndirectSwapChain_Release(this: *mut ATL_CComPtrBase_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x54e94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGILightweightDevice@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGILightweightDevice_Release(this: *mut ATL_CComPtrBase_struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x54e94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLastIndirectBuffer@CDXGISwapChain@@AEAAJIPEAX@Z
pub unsafe fn CDXGISwapChain_ReleaseLastIndirectBuffer(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_ReleaseUseBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z
pub unsafe fn CDXGISwapChain_ResizeTarget(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RestoreDesktopMode@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_RestoreDesktopMode(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5545c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioResizeTarget@CDXGISwapChain@@IEAAJPEBUDXGI_MODE_DESC1@@@Z
pub unsafe fn CDXGISwapChain_ScenarioResizeTarget(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x554dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z
pub unsafe fn CDXGISwapChain_SetBackgroundColor(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBltRedirected@CDXGISwapChain@@IEAAX_N0@Z
pub unsafe fn CDXGISwapChain_SetBltRedirected(this: *mut CDXGISwapChain, p0: bool, p1: bool) -> () {
    let address = crate::resolve(0x55b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBltRedirected@CDXGISwapChain@@IEAAX_N@Z
pub unsafe fn CDXGISwapChain_SetBltRedirected_2(this: *mut CDXGISwapChain, p0: bool) -> () {
    let address = crate::resolve(0x55b6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDecodeBuffer@CDXGISwapChain@@IEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_SetDecodeBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x55d24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDestSize@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SetDestSize(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x55e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z
pub unsafe fn CDXGISwapChain_SetHardwareProtection(this: *mut CDXGISwapChain, p0: i32) -> i32 {
    let address = crate::resolve(0x55f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetPresentDuration(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x56060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_SetSourceRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x560c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSourceSize@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SetSourceSize(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x561c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_SetTargetRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SetupIndirectSwapChain@CDXGISwapChain@@AEAAJHPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_SetupIndirectSwapChain(this: *mut CDXGISwapChain, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56404);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldTerminateOnIndirectStall@CDXGISwapChain@@AEAA_NXZ
pub unsafe fn CDXGISwapChain_ShouldTerminateOnIndirectStall(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x566ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?StretchBlt@CDXGISwapChain@@AEAAJPEAUHDC__@@0PEBUtagRECT@@IAEBU3@@Z
pub unsafe fn CDXGISwapChain_StretchBlt(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5678c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapBuffers@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SwapBuffers(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x56b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SynchronizeCurrentDisplayProperties@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_SynchronizeCurrentDisplayProperties(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x56c78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ
pub unsafe fn CPublicUseCountWatcher_UCBreakCyclicReferences(this: *mut CPublicUseCountWatcher) -> () {
    let address = crate::resolve(0x56dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ
pub unsafe fn CPublicUseCountWatcher_UCEstablishCyclicReferences(this: *mut CPublicUseCountWatcher) -> () {
    let address = crate::resolve(0x56de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_UCQueryInterface(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPublicUseCountWatcher_UCQueryInterface(this: *mut CPublicUseCountWatcher, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateEmulatedFrameStatistics@CDXGISwapChain@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGISwapChain_UpdateEmulatedFrameStatistics(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdatePrintScreenHandling@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_UpdatePrintScreenHandling(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x56f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@VideoMemoryBudgetModuleData@@QEAAJXZ
pub unsafe fn VideoMemoryBudgetModuleData_Init(this: *mut VideoMemoryBudgetModuleData) -> i32 {
    let address = crate::resolve(0x58010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut VideoMemoryBudgetModuleData) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsStereoEnabledInternal@StereoModuleData@@SA_NXZ
pub unsafe fn StereoModuleData_IsStereoEnabledInternal() -> bool {
    let address = crate::resolve(0x580d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidWindowMessage@NotificationRecord@NotificationRegistry@@QEBA_NXZ
pub unsafe fn NotificationRegistry_NotificationRecord_IsValidWindowMessage(this: *const NotificationRegistry_NotificationRecord) -> bool {
    let address = crate::resolve(0x5812c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry_NotificationRecord) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn CDXGIFactory_RegisterOcclusionStatusWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusWinRTDisplayPropertiesCB(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x58240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x582b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIAdapter_RegisterVideoMemoryBudgetChangeNotificationEvent(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterWindowMessageA@NotificationRegistry@@QEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn NotificationRegistry_RegisterWindowMessageA(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x584f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z
pub unsafe fn CDXGIFactory_SetStereoEnabled(this: *mut CDXGIFactory, p0: i32) -> () {
    let address = crate::resolve(0x58540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z
pub unsafe fn CDXGIAdapter_UnregisterHardwareContentProtectionTeardownStatus(this: *mut CDXGIAdapter, p0: u32) -> () {
    let address = crate::resolve(0x58640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z
pub unsafe fn CDXGIFactory_UnregisterStereoStatus(this: *mut CDXGIFactory, p0: u32) -> () {
    let address = crate::resolve(0x586d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_UnregisterStereoStatusWinRTDisplayPropertiesCB(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x58730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z
pub unsafe fn CDXGIAdapter_UnregisterVideoMemoryBudgetChangeNotification(this: *mut CDXGIAdapter, p0: u32) -> () {
    let address = crate::resolve(0x58770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIIndirectSwapChain@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CDXGIIndirectSwapChain_CDXGIIndirectSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x58880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGILightweightDevice@@IEAA@XZ
pub unsafe fn CDXGILightweightDevice_CDXGILightweightDevice() -> () {
    let address = crate::resolve(0x589a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GDI_THUNKS@@QEAA@XZ
pub unsafe fn GDI_THUNKS_GDI_THUNKS() -> () {
    let address = crate::resolve(0x58a44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_CComObject_class_CDXGILightweightDevice(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> () {
    let address = crate::resolve(0x58bc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x58c2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x58c2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ADAPTER_HANDLE@@QEAA@XZ
pub unsafe fn ADAPTER_HANDLE_ADAPTER_HANDLE(this: *mut ADAPTER_HANDLE) -> () {
    let address = crate::resolve(0x58c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ADAPTER_HANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIIndirectSwapChain@@QEAA@XZ
pub unsafe fn CDXGIIndirectSwapChain_CDXGIIndirectSwapChain_2(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x58cc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGILightweightDevice@@IEAA@XZ
pub unsafe fn CDXGILightweightDevice_CDXGILightweightDevice_2(this: *mut CDXGILightweightDevice) -> () {
    let address = crate::resolve(0x58d84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DEVICE_HANDLE@@QEAA@XZ
pub unsafe fn DEVICE_HANDLE_DEVICE_HANDLE(this: *mut DEVICE_HANDLE) -> () {
    let address = crate::resolve(0x58eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEVICE_HANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDXGIIndirectSwapChain@@AEAAXPEBU_SECURITY_ATTRIBUTES@@KPEBGKPEAPEAUIDXGIResource@@PEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_Create(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x58f28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateForAdapter@CDXGILightweightDevice@@SAXPEAUIDXGIAdapter@@PEAPEAUIDXGILightweightDevice@@@Z
pub unsafe fn CDXGILightweightDevice_CreateForAdapter(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x591ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGILightweightDevice@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGICreateLightweightDeviceForAdapter@@YAJPEAUIDXGIAdapter@@PEAPEAUIDXGILightweightDevice@@@Z
pub unsafe fn DXGICreateLightweightDeviceForAdapter(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5953c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGIIndirectSwapChain@@QEAAXAEBUTConstructorArgs@1@@Z
pub unsafe fn CDXGIIndirectSwapChain_FinalConstruct(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIIndirectSwapChain@@QEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_FinalRelease(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x59688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ
pub unsafe fn CDXGILightweightDevice_GetDeviceRemovedReason(this: *mut CDXGILightweightDevice) -> i32 {
    let address = crate::resolve(0x59770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z
pub unsafe fn CDXGIIndirectSwapChain_GetGlobalMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z
pub unsafe fn CDXGIIndirectSwapChain_GetMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMetaDataInternal@CDXGIIndirectSwapChain@@AEAAJIPEAXPEAI_N@Z
pub unsafe fn CDXGIIndirectSwapChain_GetMetaDataInternal(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool) -> i32 {
    let address = crate::resolve(0x5985c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?InitThunks@CDXGIIndirectSwapChain@@AEAAJXZ
pub unsafe fn CDXGIIndirectSwapChain_InitThunks(this: *mut CDXGIIndirectSwapChain) -> i32 {
    let address = crate::resolve(0x59924);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Open@CDXGIIndirectSwapChain@@AEAAXPEAXKHPEBG0K@Z
pub unsafe fn CDXGIIndirectSwapChain_Open(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32) -> () {
    let address = crate::resolve(0x59a58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_QueryInterface(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_Release(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 {
    let address = crate::resolve(0x59d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetForOutput@CDXGIIndirectSwapChain@@QEAAJPEAUIDXGIOutput@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIIndirectSwapChain_SetForOutput(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59e74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_SetGlobalMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMetaData@CDXGIIndirectSwapChain@@QEAAJIPEAX_N@Z
pub unsafe fn CDXGIIndirectSwapChain_SetMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> i32 {
    let address = crate::resolve(0x59f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?StopIndirectDisplaySession@CDXGIIndirectSwapChain@@QEAAXPEAUIDXGIOutput@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIIndirectSwapChain_StopIndirectDisplaySession(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5a01c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_UCQueryInterface(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainDDAEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChainDWM1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainDDAEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x5a0ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCoreWindowEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCoreWindowEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x5a314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGI2Display@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Display_CComObject_class_CDXGI2Display(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5a5a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGI2Enumeration@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_CComObject_class_CDXGI2Enumeration(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5a620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGI2Factory@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_CComObject_class_CDXGI2Factory(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5a6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGI2Display@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGI2Display_CComObject_class_CDXGI2Display_2(this: *mut ATL_CComObject_class_CDXGI2Display) -> () {
    let address = crate::resolve(0x5a71c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_CComObject_class_CDXGI2Enumeration_2(this: *mut ATL_CComObject_class_CDXGI2Enumeration) -> () {
    let address = crate::resolve(0x5a798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGI2Factory@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_CComObject_class_CDXGI2Factory_2(this: *mut ATL_CComObject_class_CDXGI2Factory) -> () {
    let address = crate::resolve(0x5a834);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGI2Display@@QEAA@XZ
pub unsafe fn CDXGI2Display_CDXGI2Display(this: *mut CDXGI2Display) -> () {
    let address = crate::resolve(0x5a89c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGI2Factory@@QEAA@XZ
pub unsafe fn CDXGI2Factory_CDXGI2Factory(this: *mut CDXGI2Factory) -> () {
    let address = crate::resolve(0x5a89c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Factory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGI2Enumeration@@QEAA@XZ
pub unsafe fn CDXGI2Enumeration_CDXGI2Enumeration(this: *mut CDXGI2Enumeration) -> () {
    let address = crate::resolve(0x5a8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Enumeration) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGI2Display@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Display_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Display, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5a920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGI2Display@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Display_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Display, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5a920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Enumeration, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5a960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Enumeration, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5a960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGI2Factory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Factory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5a9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGI2Factory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Factory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5a9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGI2FactoryImpl@@YAJPEAPEAUIDXGI2PreviewFactory@@@Z
pub unsafe fn CreateDXGI2FactoryImpl(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a9d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDisplayEnumeration@CDXGI2Factory@@UEAAJIPEAPEAUIDXGI2PreviewDisplayEnumeration@@@Z
pub unsafe fn CDXGI2Factory_CreateDisplayEnumeration(this: *mut CDXGI2Factory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5aa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Factory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDisplaySwapChain@CDXGI2Factory@@UEAAJPEAUIUnknown@@PEAUIDXGI2PreviewDisplay@@PEBUDXGI2_PREVIEW_SWAPCHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z
pub unsafe fn CDXGI2Factory_CreateDisplaySwapChain(this: *mut CDXGI2Factory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5aa90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Factory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGI2Display@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Display_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ad8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGI2Enumeration@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ae7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGI2Factory@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5af78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Disable@CDXGI2Display@@QEAAXXZ
pub unsafe fn CDXGI2Display_Disable(this: *mut CDXGI2Display) -> () {
    let address = crate::resolve(0x5b068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Enable@CDXGI2Display@@QEAAXXZ
pub unsafe fn CDXGI2Display_Enable(this: *mut CDXGI2Display) -> () {
    let address = crate::resolve(0x5b0f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGI2Enumeration@@QEAAJXZ
pub unsafe fn CDXGI2Enumeration_FinalConstruct(this: *mut CDXGI2Enumeration) -> i32 {
    let address = crate::resolve(0x5b188);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Enumeration) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCount@CDXGI2Enumeration@@UEAAIXZ
pub unsafe fn CDXGI2Enumeration_GetCount(this: *mut CDXGI2Enumeration) -> u32 {
    let address = crate::resolve(0x5b2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Enumeration) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetItem@CDXGI2Enumeration@@UEAAJIPEAPEAUIDXGI2PreviewDisplay@@@Z
pub unsafe fn CDXGI2Enumeration_GetItem(this: *mut CDXGI2Enumeration, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Enumeration, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPowerState@CDXGI2Display@@UEAAHXZ
pub unsafe fn CDXGI2Display_GetPowerState(this: *mut CDXGI2Display) -> i32 {
    let address = crate::resolve(0x5b3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?HmdDisplayControl@@YAJPEAU_D3DKMT_HMD_DISPLAY_CONTROL@@@Z
pub unsafe fn HmdDisplayControl(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGI2Display@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Display_QueryInterface(this: *mut ATL_CComObject_class_CDXGI2Display, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_QueryInterface(this: *mut ATL_CComObject_class_CDXGI2Enumeration, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_QueryInterface(this: *mut ATL_CComObject_class_CDXGI2Factory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Display_Release(this: *mut ATL_CComObject_class_CDXGI2Display) -> u32 {
    let address = crate::resolve(0x5b6f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_Release(this: *mut ATL_CComObject_class_CDXGI2Enumeration) -> u32 {
    let address = crate::resolve(0x5b760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_Release(this: *mut ATL_CComObject_class_CDXGI2Factory) -> u32 {
    let address = crate::resolve(0x5b760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateModeAndSource@CDXGI2Display@@QEAAXXZ
pub unsafe fn CDXGI2Display_UpdateModeAndSource(this: *mut CDXGI2Display) -> () {
    let address = crate::resolve(0x5b7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WaitForVBlank@CDXGI2Display@@UEAAJXZ
pub unsafe fn CDXGI2Display_WaitForVBlank(this: *mut CDXGI2Display) -> i32 {
    let address = crate::resolve(0x5b930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@KAKPEAX@Z
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_WorkerThread(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5bfe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnderlyingHwnd@@YAPEAUHWND__@@PEAUIUnknown@@@Z
pub unsafe fn GetUnderlyingHwnd(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5c0ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegDWORD@@YA_NPEAUHKEY__@@PEBDPEAK@Z
pub unsafe fn RegDWORD(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x5c234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

