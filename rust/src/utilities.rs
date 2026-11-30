//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
    /// CFunc | PE Export | ABI __cdecl | ?CompatValue@@YAHPEBDPEA_K@Z
    #[link_name = "?CompatValue@@YAHPEBDPEA_K@Z"]
    pub fn CompatValue(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?CompatString@@YAHPEBDPEA_KPEAD_N@Z
    #[link_name = "?CompatString@@YAHPEBDPEA_KPEAD_N@Z"]
    pub fn CompatString(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?ApplyCompatResolutionQuirking@@YAXPEAI0@Z
    #[link_name = "?ApplyCompatResolutionQuirking@@YAXPEAI0@Z"]
    pub fn ApplyCompatResolutionQuirking(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ();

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

    /// Method | PE Export | ABI __cdecl | ?SupportsOverlays@CDXGIHMDEmulatedOutput@@UEAAHXZ
    #[link_name = "?SupportsOverlays@CDXGIHMDEmulatedOutput@@UEAAHXZ"]
    pub fn CDXGIHMDEmulatedOutput_SupportsOverlays(this: *mut CDXGIHMDEmulatedOutput) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z
    #[link_name = "?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetDDIHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z
    #[link_name = "?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetDDIHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z
    #[link_name = "?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetSharedHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z
    #[link_name = "?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetSharedHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEAI@Z
    #[link_name = "?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEAI@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetUsage(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEAI@Z
    #[link_name = "?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEAI@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetUsage(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z
    #[link_name = "?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z"]
    pub fn DXGIDumpJournal(p0: *mut ::core::ffi::c_void) -> ();

    /// CFunc | PE Export | ABI __cdecl | ?DXGIRevertToSxS@@YAHXZ
    #[link_name = "?DXGIRevertToSxS@@YAHXZ"]
    pub fn DXGIRevertToSxS() -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?UpdateHMDEmulationStatus@@YAJ_N@Z
    #[link_name = "?UpdateHMDEmulationStatus@@YAJ_N@Z"]
    pub fn UpdateHMDEmulationStatus(p0: bool) -> i32;

}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x11e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DXGILogMarkerHelper@@QEAA@XZ
pub unsafe fn DXGILogMarkerHelper_DXGILogMarkerHelper(this: *mut DXGILogMarkerHelper) -> () {
    let address = crate::resolve(0x121c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGILogMarkerHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ValidateSwapChainSource@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUSWAP_CHAIN_CREATION_SOURCE@@@Z
pub unsafe fn CDXGIFactory_ValidateSwapChainSource(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusEvent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForComposition@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForComposition(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForCompositionSurfaceHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsWindowedStereoEnabled(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x16a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCompositionEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCompositionEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x16ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCompositionSurfaceHandleEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCompositionSurfaceHandleEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x17c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@StereoModuleData@@QEAAXPEA_N0@Z
pub unsafe fn StereoModuleData_Init(this: *mut StereoModuleData, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x189c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterHardwareContentProtectionTeardownStatusEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIAdapter_RegisterHardwareContentProtectionTeardownStatusEvent(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@HardwareContentProtectionTeardownModuleData@@QEAAJXZ
pub unsafe fn HardwareContentProtectionTeardownModuleData_Init(this: *mut HardwareContentProtectionTeardownModuleData) -> i32 {
    let address = crate::resolve(0x1bec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HardwareContentProtectionTeardownModuleData) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?isfinitematrix@@YA_NAEBUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn isfinitematrix(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1c88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CompositionEnabled@@YA_NXZ
pub unsafe fn CompositionEnabled() -> bool {
    let address = crate::resolve(0x1d14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreatePresentLimitSemaphore@@YAJPEAPEAX@Z
pub unsafe fn CreatePresentLimitSemaphore(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DuplicateHandleSameAccess@@YAJPEAXPEAPEAX@Z
pub unsafe fn DuplicateHandleSameAccess(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x2460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ
pub unsafe fn CDXGIBaseAdapter_GetPrimaryVidPnSourceId(this: *mut CDXGIBaseAdapter) -> u32 {
    let address = crate::resolve(0x2480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x2554);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?HRESULTFromNTSTATUS@@YAJJ@Z
pub unsafe fn HRESULTFromNTSTATUS(p0: i32) -> i32 {
    let address = crate::resolve(0x2570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsYUVSwapChain@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsYUVSwapChain(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x2938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsHwndBinding@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsHwndBinding(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x2958);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDeviceFlipExSemaphoreHandle@CDXGISwapChain@@QEAAPEAXXZ
pub unsafe fn CDXGISwapChain_GetDeviceFlipExSemaphoreHandle(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2978);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustColorSpaceForXBOX@CDXGISwapChain@@QEAAXPEAW4DXGI_COLOR_SPACE_TYPE@@@Z
pub unsafe fn CDXGISwapChain_AdjustColorSpaceForXBOX(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2a48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDirectFlipAddRefedOutput@CDXGISwapChain@@IEAAPEAVCDXGIOutput@@H@Z
pub unsafe fn CDXGISwapChain_GetDirectFlipAddRefedOutput(this: *mut CDXGISwapChain, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2acc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipPresentToDWM@CDXGISwapChain@@IEAAJPEBUSPresentArgs@@IIAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@@Z
pub unsafe fn CDXGISwapChain_FlipPresentToDWM(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?AutomaticUnsychronizedFlips@CDXGISwapChain@@IEBA_NXZ
pub unsafe fn CDXGISwapChain_AutomaticUnsychronizedFlips(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x338c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentImpl@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_PresentImpl(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Present@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_Present(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x3610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z
pub unsafe fn CDXGISwapChain_GetDesc1(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z
pub unsafe fn CDXGISwapChain__IDXGISwapChain4_Present1(this: *mut CDXGISwapChain__IDXGISwapChain4, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain__IDXGISwapChain4, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetRestrictToOutput(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSourceSize@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SetSourceSize(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x3b10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetMaximumFrameLatency(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x3bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ
pub unsafe fn CDXGISwapChain_GetFrameLatencyWaitableObject(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn CDXGISwapChain_SetMatrixTransform(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z
pub unsafe fn CDXGISwapChain_GetLogicalSurfaceHandle(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z
pub unsafe fn CDXGISwapChain_CheckPresentDurationSupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsMedia(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChain_AcquireBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x40a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipPresentCore@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAJXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_FlipPresentCore(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> i32 {
    let address = crate::resolve(0x4180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddUse@?$unique_usecntptr@UIDXGIFenceInternal@@@@AEAAXPEAUIDXGIFenceInternal@@@Z
pub unsafe fn unique_usecntptr_struct_IDXGIFenceInternal_AddUse(this: *mut unique_usecntptr_struct_IDXGIFenceInternal, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x43ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_usecntptr_struct_IDXGIFenceInternal, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?reset@?$unique_usecntptr@UIDXGIFenceInternal@@@@QEAAXPEAUIDXGIFenceInternal@@@Z
pub unsafe fn unique_usecntptr_struct_IDXGIFenceInternal_reset(this: *mut unique_usecntptr_struct_IDXGIFenceInternal, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_usecntptr_struct_IDXGIFenceInternal, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SupportsOverlays@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_SupportsOverlays(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x4490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktopWithKernel@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktopWithKernel(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckHardwareCompositionSupport@CDXGIOutput@@UEAAJPEAI@Z
pub unsafe fn CDXGIOutput_CheckHardwareCompositionSupport(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??R?$unique_usecntptr_deleter@UIDXGIFenceInternal@@@@QEBAXPEAUIDXGIFenceInternal@@@Z
pub unsafe fn unique_usecntptr_deleter_struct_IDXGIFenceInternal_operator(this: *const unique_usecntptr_deleter_struct_IDXGIFenceInternal, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const unique_usecntptr_deleter_struct_IDXGIFenceInternal, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MaximizedWindowedFullscreenGame@@YA_NXZ
pub unsafe fn MaximizedWindowedFullscreenGame() -> bool {
    let address = crate::resolve(0x4a84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GameConfigStore@@QEAA@XZ
pub unsafe fn GameConfigStore_GameConfigStore(this: *mut GameConfigStore) -> () {
    let address = crate::resolve(0x4b2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GameConfigStore) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GameConfigStore@@QEAA@XZ
pub unsafe fn GameConfigStore_GameConfigStore_2() -> () {
    let address = crate::resolve(0x4b74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?attach@UniqueHMODULE@@QEAAXPEAUHINSTANCE__@@@Z
pub unsafe fn UniqueHMODULE_attach(this: *mut UniqueHMODULE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4c04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut UniqueHMODULE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsProcessDWM@@YAHXZ
pub unsafe fn IsProcessDWM() -> i32 {
    let address = crate::resolve(0x4c64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?LogDllAttachEvent@CTelemetryHelper@@QEAAXXZ
pub unsafe fn CTelemetryHelper_LogDllAttachEvent(this: *mut CTelemetryHelper) -> () {
    let address = crate::resolve(0x4d08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTelemetryHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?NotifyAll@NotificationRegistry@@QEBAXXZ
pub unsafe fn NotificationRegistry_NotifyAll(this: *const NotificationRegistry) -> () {
    let address = crate::resolve(0x5078);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertNotificationRecord@NotificationRegistry@@AEAAJPEAUNotificationRecord@1@_N@Z
pub unsafe fn NotificationRegistry_InsertNotificationRecord(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x50a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterEvent@NotificationRegistry@@QEAAJPEAX_NPEAK@Z
pub unsafe fn NotificationRegistry_RegisterEvent(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: bool, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Unregister@NotificationRegistry@@QEAAJK@Z
pub unsafe fn NotificationRegistry_Unregister(this: *mut NotificationRegistry, p0: u32) -> i32 {
    let address = crate::resolve(0x51b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAA@AEAVCComCriticalSection@1@_N@Z
pub unsafe fn ATL_CComCritSecLock_class_ATL__CComCriticalSection_CComCritSecLock_class_ATL__CComCriticalSection(p0: *mut ::core::ffi::c_void, p1: bool) -> () {
    let address = crate::resolve(0x5208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Notify@NotificationRecord@NotificationRegistry@@QEBA_NXZ
pub unsafe fn NotificationRegistry_NotificationRecord_Notify(this: *const NotificationRegistry_NotificationRecord) -> bool {
    let address = crate::resolve(0x5230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry_NotificationRecord) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DeInit@StereoModuleData@@QEAAXXZ
pub unsafe fn StereoModuleData_DeInit(this: *mut StereoModuleData) -> () {
    let address = crate::resolve(0x5260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EvalAvailability@StereoModuleData@@QEAAXXZ
pub unsafe fn StereoModuleData_EvalAvailability(this: *mut StereoModuleData) -> () {
    let address = crate::resolve(0x52b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapChainDeath@CDXGIFactory@@SAXPEAV1@PEAVCDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_SwapChainDeath(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?New@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@SAPEAV1@PEAVCDXGISwapChain@@PEAVCDXGIFactory@@P6AX10@Z@Z
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_New(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x55d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_Release(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x5660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LogSwapChainStatus@CDXGITelemetryHelper@@QEAAXAEBUSwapChainStatus@1@@Z
pub unsafe fn CDXGITelemetryHelper_LogSwapChainStatus(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x56d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LogResizeBuffersFullscreenProxyModeEvent@CDXGITelemetryHelper@@QEAAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIResource@@@Z
pub unsafe fn CDXGITelemetryHelper_LogResizeBuffersFullscreenProxyModeEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5c74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGITelemetryHelper@@QEAA@XZ
pub unsafe fn CDXGITelemetryHelper_CDXGITelemetryHelper() -> () {
    let address = crate::resolve(0x5ccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl2@@YAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl2(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlComQIPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@AEBU_GUID@@@Z
pub unsafe fn ATL_AtlComQIPtrAssign(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5f24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsEqualObject@?$CComPtrBase@UIUnknown@@@ATL@@QEAA_NPEAUIUnknown@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IUnknown_IsEqualObject(this: *mut ATL_CComPtrBase_struct_IUnknown, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x5f8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IUnknown, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveSwapChain@CLazyModule@@QEAAXPEAVCDXGISwapChain@@@Z
pub unsafe fn CLazyModule_RemoveSwapChain(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_CLazyModule() -> () {
    let address = crate::resolve(0x6114);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?BlitOcclusionWarn@CLazyModule@@QEAAXPEAVCDXGIFactory@@@Z
pub unsafe fn CLazyModule_BlitOcclusionWarn(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertSwapChain@CLazyModule@@QEAAJPEAVCDXGISwapChain@@@Z
pub unsafe fn CLazyModule_InsertSwapChain(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x627c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_CLazyModule_2(this: *mut CLazyModule) -> () {
    let address = crate::resolve(0x6348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAppCompatString@@YAHPEA_KPEAD_N@Z
pub unsafe fn GetAppCompatString(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> i32 {
    let address = crate::resolve(0x6c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoesProcessHaveAnyAdapterBlockList@@YAHXZ
pub unsafe fn DoesProcessHaveAnyAdapterBlockList() -> i32 {
    let address = crate::resolve(0x6db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenAppRegKey@@YAPEAUHKEY__@@PEBD@Z
pub unsafe fn OpenAppRegKey(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6dd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindAppRegKey@@YA_NPEBDPEADPEA_KPEA_N0I@Z
pub unsafe fn FindAppRegKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32) -> bool {
    let address = crate::resolve(0x6e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetModuleInfo@@YA_NPEADPEA_K1@Z
pub unsafe fn GetModuleInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x6fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveAll@?$CSimpleArray@GV?$CSimpleArrayEqualHelper@G@ATL@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short_RemoveAll(this: *mut ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short) -> () {
    let address = crate::resolve(0x71d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl@@YAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4_SetPrivateDataHelper(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x76d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlWinModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlWinModule_CAtlWinModule() -> () {
    let address = crate::resolve(0x7880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlWinModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlWinModule_CAtlWinModule_2(this: *mut ATL_CAtlWinModule) -> () {
    let address = crate::resolve(0x78e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlWinModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ExecuteObjectMain@CAtlComModule@ATL@@QEAAX_N@Z
pub unsafe fn ATL_CAtlComModule_ExecuteObjectMain(this: *mut ATL_CAtlComModule, p0: bool) -> () {
    let address = crate::resolve(0x7950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlComModule, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlComModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlComModule_CAtlComModule() -> () {
    let address = crate::resolve(0x7980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlComModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlComModule_CAtlComModule_2(this: *mut ATL_CAtlComModule) -> () {
    let address = crate::resolve(0x79f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlComModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlBaseModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlBaseModule_CAtlBaseModule() -> () {
    let address = crate::resolve(0x7a44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlBaseModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlBaseModule_CAtlBaseModule_2(this: *mut ATL_CAtlBaseModule) -> () {
    let address = crate::resolve(0x7ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlBaseModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPrivateData@@QEAA@XZ
pub unsafe fn CPrivateData_CPrivateData(this: *mut CPrivateData) -> () {
    let address = crate::resolve(0x7b14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPrivateData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Set@CPrivateData@@IEAAXPEBXII@Z
pub unsafe fn CPrivateData_Set(this: *mut CPrivateData, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0x7b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPrivateData, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CPrivateData@@QEAA@AEBV0@@Z
pub unsafe fn CPrivateData_CPrivateData_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7bc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl1@@YAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5) -> () {
    let address = crate::resolve(0x7d60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_SetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x7eb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x8060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsModernApp@@YAHXZ
pub unsafe fn IsModernApp() -> i32 {
    let address = crate::resolve(0x8088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryImpl@@YAJIPEAPEAUIDXGIFactory1@@@Z
pub unsafe fn CreateDXGIFactoryImpl(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIFactory@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CComCriticalSection@ATL@@QEAAJXZ
pub unsafe fn ATL_CComCriticalSection_Init(this: *mut ATL_CComCriticalSection) -> i32 {
    let address = crate::resolve(0x8210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComCriticalSection) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_Release(this: *mut ATL_CComObject_class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x8230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIFactory@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CComObject_class_CDXGIFactory(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x82d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIFactory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIFactory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x83d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIFactory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIFactory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x83d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIFactory@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CComObject_class_CDXGIFactory_2(this: *mut ATL_CComObject_class_CDXGIFactory) -> () {
    let address = crate::resolve(0x8400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_QueryInterface(this: *mut ATL_CComObject_class_CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlInternalQueryInterface@ATL@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@1@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_AtlInternalQueryInterface(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z
pub unsafe fn InlineIsEqualGUID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIOutput@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_Release(this: *mut ATL_CComObject_class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x8960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIOutput@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CComObject_class_CDXGIOutput(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x8a08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x8aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x8aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIOutput@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CComObject_class_CDXGIOutput_2(this: *mut ATL_CComObject_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x8ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_QueryInterface(this: *mut ATL_CComObject_class_CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIAdapter@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8c08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Lock@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_Lock(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x8c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unlock@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_Unlock(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x8c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_Release(this: *mut ATL_CComObject_class_CDXGIAdapter) -> u32 {
    let address = crate::resolve(0x8ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIAdapter@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_CComObject_class_CDXGIAdapter(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x8d44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIAdapter@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x8e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIAdapter@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x8e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIAdapter@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_CComObject_class_CDXGIAdapter_2(this: *mut ATL_CComObject_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x8e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_QueryInterface(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Destroy@CDestructionNotifier@@QEAAXXZ
pub unsafe fn CDestructionNotifier_Destroy(this: *mut CDestructionNotifier) -> () {
    let address = crate::resolve(0x8fe4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDestructionNotifier@@QEAA@XZ
pub unsafe fn CDestructionNotifier_CDestructionNotifier() -> () {
    let address = crate::resolve(0x904c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDestructionNotifier@@QEAA@XZ
pub unsafe fn CDestructionNotifier_CDestructionNotifier_2(this: *mut CDestructionNotifier) -> () {
    let address = crate::resolve(0x9084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?AdapterSupportsMaximizedWindowedModeForGameDVR@@YA_NIP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z@Z
pub unsafe fn AdapterSupportsMaximizedWindowedModeForGameDVR(p0: u32, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x90fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMultiSession0@@YAHXZ
pub unsafe fn IsMultiSession0() -> i32 {
    let address = crate::resolve(0x9224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@CLockedFactoryChild@@UEAAXXZ
pub unsafe fn CLockedFactoryChild_TakeLock(this: *mut CLockedFactoryChild) -> () {
    let address = crate::resolve(0x9260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedFactoryChild) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@CLockedFactoryChild@@UEAAXXZ
pub unsafe fn CLockedFactoryChild_ReleaseLock(this: *mut CLockedFactoryChild) -> () {
    let address = crate::resolve(0x9270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedFactoryChild) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z
pub unsafe fn CDXGIAdapter_GetDesc2(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z
pub unsafe fn CDXGIAdapter_CloseKernelHandle(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x92e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenKernelHandle@CDXGIAdapter@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGIAdapter_OpenKernelHandle(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDesktopAccessible@CDXGIAdapter@@QEBAHI@Z
pub unsafe fn CDXGIAdapter_IsDesktopAccessible(this: *const CDXGIAdapter, p0: u32) -> i32 {
    let address = crate::resolve(0x93c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIAdapter, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckInterfaceSupport@CDXGIAdapter@@UEAAJAEBU_GUID@@PEAT_LARGE_INTEGER@@@Z
pub unsafe fn CDXGIAdapter_CheckInterfaceSupport(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetOrdinalAndTakeRef@CDXGIAdapter@@QEAAXIPEAVCDXGIFactory@@PEAUHINSTANCE__@@@Z
pub unsafe fn CDXGIAdapter_SetOrdinalAndTakeRef(this: *mut CDXGIAdapter, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x96f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenAdapter@CDXGIAdapter@@IEAAXXZ
pub unsafe fn CDXGIAdapter_OpenAdapter(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0x9920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc3@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC3@@@Z
pub unsafe fn CDXGIAdapter_GetDesc3(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC1@@@Z
pub unsafe fn CDXGIAdapter_GetDesc1(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveOutput@CDXGIAdapter@@QEAAXPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_RemoveOutput(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9bfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputsImpl@CDXGIAdapter@@IEAAJIIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputsImpl(this: *mut CDXGIAdapter, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputs2(this: *mut CDXGIAdapter, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputs@CDXGIAdapter@@UEAAJIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputs(this: *mut CDXGIAdapter, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?NumOutputs@CDXGIAdapter@@QEAAII@Z
pub unsafe fn CDXGIAdapter_NumOutputs(this: *mut CDXGIAdapter, p0: u32) -> u32 {
    let address = crate::resolve(0xa058);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z
pub unsafe fn CDXGIBaseAdapter_GetAdapterCapabilities(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xa110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z
pub unsafe fn CDXGIBaseAdapter_SetAdapterCapabilities(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xa180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LoadThunks@CDXGIBaseAdapter@@IEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_LoadThunks(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0xb224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalGetAdapterDesc@CDXGIBaseAdapter@@QEAAAEBUSAdapterDesc@@XZ
pub unsafe fn CDXGIBaseAdapter_InternalGetAdapterDesc(this: *mut CDXGIBaseAdapter) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xb694);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_IsWARP(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0xb6c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIBaseAdapter_GetParent(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb6f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIBaseAdapter@@QEAAXXZ
pub unsafe fn CDXGIBaseAdapter_FinalRelease(this: *mut CDXGIBaseAdapter) -> () {
    let address = crate::resolve(0xb800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIBaseAdapter@@QEAA@XZ
pub unsafe fn CDXGIBaseAdapter_CDXGIBaseAdapter(this: *mut CDXGIBaseAdapter) -> () {
    let address = crate::resolve(0xb8b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIBaseAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC@@@Z
pub unsafe fn CDXGIBaseAdapter_GetDesc(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIBaseAdapter@@QEAA@XZ
pub unsafe fn CDXGIBaseAdapter_CDXGIBaseAdapter_2() -> () {
    let address = crate::resolve(0xba64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SOutputDesc@@QEAA@PEAU_DISPLAYCONFIG_GET_DISPLAY_INFO@@_N1@Z
pub unsafe fn SOutputDesc_SOutputDesc(p0: *mut ::core::ffi::c_void, p1: bool, p2: bool) -> () {
    let address = crate::resolve(0xbba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SAdapterDesc@@QEAA@XZ
pub unsafe fn SAdapterDesc_SAdapterDesc(this: *mut SAdapterDesc) -> () {
    let address = crate::resolve(0xc0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@PEAU_D3DKMT_ADAPTERINFO@@_NP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z@Z
pub unsafe fn SAdapterDesc_SAdapterDesc_2(p0: *mut ::core::ffi::c_void, p1: bool, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xc124);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSoftware@SAdapterDesc@@QEBA_NXZ
pub unsafe fn SAdapterDesc_IsSoftware(this: *const SAdapterDesc) -> bool {
    let address = crate::resolve(0xc3d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SAdapterDesc) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4SAdapterDesc@@QEAAAEAU0@$$QEAU0@@Z
pub unsafe fn SAdapterDesc_operator(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xc3f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@$$QEAU0@@Z
pub unsafe fn SAdapterDesc_SAdapterDesc_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xc57c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@AEBU0@@Z
pub unsafe fn SAdapterDesc_SAdapterDesc_4(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xc7b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FillInDesc@SAdapterDesc@@AEAAXAEBU_DISPLAYCONFIG_GET_DISPLAY_INFO@@AEBU_D3DKMT_ADAPTERINFO@@P6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z@Z
pub unsafe fn SAdapterDesc_FillInDesc(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xc950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?NTStatusToHResult@@YAJJ@Z
pub unsafe fn NTStatusToHResult(p0: i32) -> i32 {
    let address = crate::resolve(0xccf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIThrowFailure@@YAXJ@Z
pub unsafe fn DXGIThrowFailure(p0: i32) -> () {
    let address = crate::resolve(0xd334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterAndSourceInfo@@YAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z
pub unsafe fn GetAdapterAndSourceInfo(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@EEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z
pub unsafe fn CDXGKernelEnumeration_DisplayConfigGetDeviceInfo(this: *mut CDXGKernelEnumeration, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd3e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGKernelEnumeration, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?D3DKMTEscape@CDXGKernelEnumeration@@EEAAJPEBU_D3DKMT_ESCAPE@@@Z
pub unsafe fn CDXGKernelEnumeration_D3DKMTEscape(this: *mut CDXGKernelEnumeration, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGKernelEnumeration, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertFactory@CModule@@QEAAXPEAVCDXGIFactory@@@Z
pub unsafe fn CModule_InsertFactory(this: *mut CModule, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xd3fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ
pub unsafe fn CModule_QueryMaximizedWindowedFullscreen(this: *mut CModule) -> () {
    let address = crate::resolve(0xd4b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DllMainInt@CModule@@QEAAHPEAUHINSTANCE__@@KPEAX@Z
pub unsafe fn CModule_DllMainInt(this: *mut CModule, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd5ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z
pub unsafe fn CModule_RecordJournalImpl(this: *mut CModule, p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0xd930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CModule@@QEAA@XZ
pub unsafe fn CModule_CModule() -> () {
    let address = crate::resolve(0xdab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CModule@@UEAA@XZ
pub unsafe fn CModule_CModule_2(this: *mut CModule) -> () {
    let address = crate::resolve(0xdcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_TakeLock(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xdf20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveAdapter@CDXGIFactory@@QEAAXPEAVCDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_RemoveAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xdf2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z
pub unsafe fn CDXGIFactory_EnumAdapters1(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xe010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertSwapChain@CDXGIFactory@@QEAAXPEAVCDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_InsertSwapChain(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIFactory@@QEAA@XZ
pub unsafe fn CDXGIFactory_CDXGIFactory() -> () {
    let address = crate::resolve(0xe250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterOcclusionStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIFactory_RegisterOcclusionStatusEvent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xe400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterOcclusionStatus@CDXGIFactory@@UEAAXK@Z
pub unsafe fn CDXGIFactory_UnregisterOcclusionStatus(this: *mut CDXGIFactory, p0: u32) -> () {
    let address = crate::resolve(0xe4b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsStereoEnabled@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsStereoEnabled(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0xe520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_ReleaseLock(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xe670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIFactory@@QEAA@XZ
pub unsafe fn CDXGIFactory_CDXGIFactory_2(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xe67c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWindowAssociation@CDXGIFactory@@UEAAJPEAUHWND__@@I@Z
pub unsafe fn CDXGIFactory_MakeWindowAssociation(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0xe8f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_CreateSwapChainImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xeaf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainValidate@CDXGIFactory@@IEAAXPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@_NPEAPEAX@Z
pub unsafe fn CDXGIFactory_CreateSwapChainValidate(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xee90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustEnumForHybrid@CDXGIFactory@@AEAAXXZ
pub unsafe fn CDXGIFactory_AdjustEnumForHybrid(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xf308);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SampleAdapters@CDXGIFactory@@QEAAJXZ
pub unsafe fn CDXGIFactory_SampleAdapters(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0xf438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SampleAdaptersWorker@CDXGIFactory@@AEAAJP6AJPEBU_D3DKMT_CLOSEADAPTER@@@ZP6AJPEBU_D3DKMT_ENUMADAPTERS2@@@ZP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZPEAPEAX@Z
pub unsafe fn CDXGIFactory_SampleAdaptersWorker(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xf5a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?FindBasicRender@CDXGIFactory@@AEAAXAEAI@Z
pub unsafe fn CDXGIFactory_FindBasicRender(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xf8a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ClearAdapters@CDXGIFactory@@AEAAXP6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z
pub unsafe fn CDXGIFactory_ClearAdapters(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xf904);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Initialize@CDXGIFactory@@QEAAJI@Z
pub unsafe fn CDXGIFactory_Initialize(this: *mut CDXGIFactory, p0: u32) -> i32 {
    let address = crate::resolve(0xf98c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapters@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_EnumAdapters(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xfac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCurrent@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsCurrent(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0xfb60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSoftwareAdapter@CDXGIFactory@@UEAAJPEAUHINSTANCE__@@PEAPEAUIDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_CreateSoftwareAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xfbf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_FinalRelease(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xfccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGIFactory@@QEAAJXZ
pub unsafe fn CDXGIFactory_FinalConstruct(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0xfee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsFullscreenDDAAllowed@CDXGISwapChain@@IEAA_NXZ
pub unsafe fn CDXGISwapChain_IsFullscreenDDAAllowed(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x10000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowedInternal@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsWindowedInternal(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x1005c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UseProxyFlip@CDXGISwapChain@@AEAA_NXZ
pub unsafe fn CDXGISwapChain_UseProxyFlip(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x10088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ChildDeviceInternal@CDXGISwapChain@@QEAAPEAUIUnknown@@PEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_ChildDeviceInternal(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x100f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSurfaceInternalExtended@CDXGISwapChain@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@_N@Z
pub unsafe fn CDXGISwapChain_CreateSurfaceInternalExtended(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: *mut ::core::ffi::c_void, p11: bool) -> i32 {
    let address = crate::resolve(0x1014c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateAdditionalBackBuffer@CDXGISwapChain@@IEAAXPEBI@Z
pub unsafe fn CDXGISwapChain_CreateAdditionalBackBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetBlitParameters@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_ResetBlitParameters(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x10378);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioResizeBuffers@CDXGISwapChain@@IEAAJIPEBIPEBQEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_ScenarioResizeBuffers(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x103e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?TransformDirtyRegions@CDXGISwapChain@@QEAAXAEAU_D3DKMT_DIRTYREGIONS@@PEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_TransformDirtyRegions(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ComposePartialPresentation@CDXGISwapChain@@QEAAJAEAU_D3DKMT_DIRTYREGIONS@@KAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@@Z
pub unsafe fn CDXGISwapChain_ComposePartialPresentation(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x109c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsBltRedirected@CDXGISwapChain@@IEBA_NXZ
pub unsafe fn CDXGISwapChain_IsBltRedirected(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x10bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentImplCore@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@AEA_N44@Z
pub unsafe fn CDXGISwapChain_PresentImplCore(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Method | PDB Internal | ABI __cdecl | ?ValidatePresent@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@PEAUIDXGIResource@@AEA_N@Z
pub unsafe fn CDXGISwapChain_ValidatePresent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWindowAssociation@CDXGISwapChain@@QEAAXI@Z
pub unsafe fn CDXGISwapChain_MakeWindowAssociation(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x12294);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMaximizedWindowedFullscreenEnabled@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsMaximizedWindowedFullscreenEnabled(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x122bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CDXGISwapChain(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x122d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_UCBreakCyclicReferences(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x12450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ
pub unsafe fn CDXGISwapChain_UCBreakCyclicReferences(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x12450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGISwapChain@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CDXGISwapChain_CDXGISwapChain_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x12464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z
pub unsafe fn CDXGISwapChain_FinalConstruct(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x12a8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCompositionBinding@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsCompositionBinding(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x12fe8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BindToDwm@CDXGISwapChain@@IEAAJXZ
pub unsafe fn CDXGISwapChain_BindToDwm(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x13018);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxiesAndActivateFlip@CDXGISwapChain@@IEAAXPEBI_N1@Z
pub unsafe fn CDXGISwapChain_CreateProxiesAndActivateFlip(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool, p2: bool) -> () {
    let address = crate::resolve(0x1350c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateBuffers@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBIPEBQEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_CreateBuffers(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x13694);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InitDirectFlip@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_InitDirectFlip(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x13fe8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_FinalRelease(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x14168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyPrimarySurface@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyPrimarySurface(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x143ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyFocusProxyWindow@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyFocusProxyWindow(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x14424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyBackBuffers@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyBackBuffers(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x14468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnbindFromDwm@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_UnbindFromDwm(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x145c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetBuffer(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x146e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z
pub unsafe fn CDXGISwapChain_GetDesc(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z
pub unsafe fn CDXGISwapChain_GetLastPresentCount(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x149b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChain_PresentDWM(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: u32) -> i32 {
    let address = crate::resolve(0x14aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsDWM(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z
pub unsafe fn CDXGISwapChain_GetMultiplaneOverlayCaps(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z
pub unsafe fn CDXGISwapChain_GetHardwareProtection(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x150b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDwmVidPnOwnership@CDXGISwapChain@@UEAAJPEAH@Z
pub unsafe fn CDXGISwapChain_CheckDwmVidPnOwnership(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x150d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetResourceParent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_TakeLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x151b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddObjectToDebug@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@IEAAXPEAUIUnknown@@@Z
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_AddObjectToDebug(this: *mut CLockedIndirectFactoryChild_class_CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x151f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_ReleaseLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x15230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z
pub unsafe fn CDXGIOutput_GetMultiplaneOverlayCaps(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRemoteOutput@CDXGIOutput@@QEAA_NXZ
pub unsafe fn CDXGIOutput_IsRemoteOutput(this: *mut CDXGIOutput) -> bool {
    let address = crate::resolve(0x153a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMPOAllowed@CDXGIOutput@@QEAA_NXZ
pub unsafe fn CDXGIOutput_IsMPOAllowed(this: *mut CDXGIOutput) -> bool {
    let address = crate::resolve(0x153bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCapsInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@PEAHPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z
pub unsafe fn CDXGIOutput_GetMultiplaneOverlayCapsInternal(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x153f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DriverSupportsKernelOverlayCaps@CDXGIOutput@@QEAA_NXZ
pub unsafe fn CDXGIOutput_DriverSupportsKernelOverlayCaps(this: *mut CDXGIOutput) -> bool {
    let address = crate::resolve(0x155f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHudSupported@CDXGIOutput@@QEBAX_N@Z
pub unsafe fn CDXGIOutput_SetHudSupported(this: *const CDXGIOutput, p0: bool) -> () {
    let address = crate::resolve(0x15694);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIOutput, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDisplaySurfaceInternal@CDXGIOutput@@QEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutput_SetDisplaySurfaceInternal(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15718);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDescImpl@CDXGIOutput@@AEAAJAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC1@@@Z
pub unsafe fn CDXGIOutput_GetDescImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15e58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeRef@CDXGIOutput@@QEAAXAEBUSOutputDesc@@PEAVCDXGIAdapter@@@Z
pub unsafe fn CDXGIOutput_TakeRef(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x16048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIOutput@@QEAAXXZ
pub unsafe fn CDXGIOutput_FinalRelease(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x16218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIOutput@@QEAA@XZ
pub unsafe fn CDXGIOutput_CDXGIOutput() -> () {
    let address = crate::resolve(0x16294);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIOutput_GetParent(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WaitForVBlank@CDXGIOutput@@UEAAJXZ
pub unsafe fn CDXGIOutput_WaitForVBlank(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x16360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?HasDDAClient@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_HasDDAClient(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x16400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z
pub unsafe fn CDXGIOutput_GetDesc(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSyncRefreshCountWaitTarget@CDXGIOutput@@UEAAJI@Z
pub unsafe fn CDXGIOutput_SetSyncRefreshCountWaitTarget(this: *mut CDXGIOutput, p0: u32) -> i32 {
    let address = crate::resolve(0x16780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_IsIndependentFlipSupported(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x16820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z
pub unsafe fn CDXGIOutput_GetDesc_2(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x168c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z
pub unsafe fn CDXGIOutput_GetDesc1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueue_CComPtr_struct_ID3D12CommandQueue(this: *mut ATL_CComPtr_struct_ID3D12CommandQueue) -> () {
    let address = crate::resolve(0x16c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandQueue) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResource@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResource_CComPtr_struct_IDXGIResource(this: *mut ATL_CComPtr_struct_IDXGIResource) -> () {
    let address = crate::resolve(0x16c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UID3D12CommandAllocator@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandAllocator_CComPtr_struct_ID3D12CommandAllocator() -> () {
    let address = crate::resolve(0x16c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueue_CComPtr_struct_ID3D12CommandQueue_2() -> () {
    let address = crate::resolve(0x16c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIDXGIKeyedMutex@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIKeyedMutex_CComPtr_struct_IDXGIKeyedMutex() -> () {
    let address = crate::resolve(0x16c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIDXGIResource@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResource_CComPtr_struct_IDXGIResource_2() -> () {
    let address = crate::resolve(0x16c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIUseCounted@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted_CComPtr_struct_IUseCounted() -> () {
    let address = crate::resolve(0x16c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$unique_usecntptr@UIDXGIResource@@@@QEAA@XZ
pub unsafe fn unique_usecntptr_struct_IDXGIResource_unique_usecntptr_struct_IDXGIResource() -> () {
    let address = crate::resolve(0x16c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyOwnedBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_DestroyOwnedBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x16c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CrossAdapterFence@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_CrossAdapterFence_Release(this: *mut CDXGISwapChain_CrossAdapterFence) -> () {
    let address = crate::resolve(0x16cbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CrossAdapterFence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CrossAdapterFence@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CrossAdapterFence_CrossAdapterFence(this: *mut CDXGISwapChain_CrossAdapterFence) -> () {
    let address = crate::resolve(0x16cf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CrossAdapterFence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?close@SafeHANDLE@@QEAAXXZ
pub unsafe fn SafeHANDLE_close(this: *mut SafeHANDLE) -> () {
    let address = crate::resolve(0x16d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeHANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetBuffer@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetBuffer_CETWEvent_IDXGISwapChain_GetBuffer(this: *mut CETWEvent_IDXGISwapChain_GetBuffer) -> () {
    let address = crate::resolve(0x16d64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unlock@ObjectLock@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_ObjectLock_Unlock(this: *mut CDXGISwapChain_ObjectLock) -> () {
    let address = crate::resolve(0x16d94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ObjectLock@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_ObjectLock_ObjectLock(this: *mut CDXGISwapChain_ObjectLock) -> () {
    let address = crate::resolve(0x16dcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0ObjectLock@CDXGISwapChain@@QEAA@PEAV1@@Z
pub unsafe fn CDXGISwapChain_ObjectLock_ObjectLock_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x16e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAAEAAC@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x16e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IHKAAAE@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid_142213124___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x16e8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@VCDXGIOutput@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_class_CDXGIOutput_CComPtrBase_class_CDXGIOutput(this: *mut ATL_CComPtrBase_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x16f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_UCReleaseUse(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x16f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_UCAddUse(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x16f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_Release(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x16f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_AddRef(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x16ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_QueryInterface(this: *mut CMTUseCountedObject_class_CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CMTUseCountedObject@VCDXGISwapChain@@@@QEAA@PEAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_CMTUseCountedObject_class_CDXGISwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x17054);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_vector_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x171a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_scalar_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x171a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_UCReleaseUse(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x171d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_Release(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x17200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_AddRef(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x17300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_CMTUseCountedObject_class_CDXGISwapChain_2(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> () {
    let address = crate::resolve(0x17334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0HybridInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_HybridInfo_HybridInfo() -> () {
    let address = crate::resolve(0x173ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1HybridInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_HybridInfo_HybridInfo_2(this: *mut CDXGISwapChain_HybridInfo) -> () {
    let address = crate::resolve(0x17534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_HybridInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CopyTo@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAJPEAPEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_CopyTo(this: *mut ATL_CComPtrBase_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17654);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIResource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CMTUseCountedObject@VCDXGISwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CMTUseCountedObject_class_CDXGISwapChain__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x17688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x17698);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CMTUseCountedObject@VCDXGISwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CMTUseCountedObject_class_CDXGISwapChain__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x17698);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CMTUseCountedObject@VCDXGISwapChain@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CMTUseCountedObject@VCDXGISwapChain@@@@SAXPEAV1@@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x177cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RetrieveKMTHandle@@YAIPEAUIUnknown@@@Z
pub unsafe fn RetrieveKMTHandle(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x1780c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyMutex@CDXGIMutexInSeparateThread@@QEAAXXZ
pub unsafe fn CDXGIMutexInSeparateThread_DestroyMutex(this: *mut CDXGIMutexInSeparateThread) -> () {
    let address = crate::resolve(0x186bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIMutexInSeparateThread@@QEAA@XZ
pub unsafe fn CDXGIMutexInSeparateThread_CDXGIMutexInSeparateThread(this: *mut CDXGIMutexInSeparateThread) -> () {
    let address = crate::resolve(0x186e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAXXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_CleanupThread(this: *mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> () {
    let address = crate::resolve(0x18710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$unique_usecntptr@UIDXGIResource@@@@QEAA@XZ
pub unsafe fn unique_usecntptr_struct_IDXGIResource_unique_usecntptr_struct_IDXGIResource_2(this: *mut unique_usecntptr_struct_IDXGIResource) -> () {
    let address = crate::resolve(0x187c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_usecntptr_struct_IDXGIResource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDWORDWatch@CRegistryWatcher@@QEAAJPEAUHKEY__@@PEBD1P6AX_NKPEAX@Z3@Z
pub unsafe fn CRegistryWatcher_SetDWORDWatch(this: *mut CRegistryWatcher, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x18838);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRegistryWatcher, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Cleanup@CRegistryWatcher@@AEAAXXZ
pub unsafe fn CRegistryWatcher_Cleanup(this: *mut CRegistryWatcher) -> () {
    let address = crate::resolve(0x18894);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRegistryWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x18a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IHKAAAG@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270523___class_Valid_142213126___class_Valid_142213127___class_Valid__2005270518___class_Valid_142213121___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x18b1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Set@AutoHRGN@@QEAAAEAV1@PEBUtagRECT@@@Z
pub unsafe fn AutoHRGN_Set(this: *mut AutoHRGN, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18bec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Combine@AutoHRGN@@QEAAHPEAUHRGN__@@H@Z
pub unsafe fn AutoHRGN_Combine(this: *mut AutoHRGN, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x18c6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoHRGN@@QEAA@XZ
pub unsafe fn AutoHRGN_AutoHRGN(this: *mut AutoHRGN) -> () {
    let address = crate::resolve(0x18cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_EnumAdapters@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_EnumAdapters_CETWEvent_IDXGIFactory_EnumAdapters(this: *mut CETWEvent_IDXGIFactory_EnumAdapters) -> () {
    let address = crate::resolve(0x18cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_EnumAdapters) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIAdapter_CheckInterfaceSupport@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIAdapter_CheckInterfaceSupport_CETWEvent_IDXGIAdapter_CheckInterfaceSupport(this: *mut CETWEvent_IDXGIAdapter_CheckInterfaceSupport) -> () {
    let address = crate::resolve(0x18d48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIAdapter_CheckInterfaceSupport) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_MakeWindowAssociation@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_MakeWindowAssociation_CETWEvent_IDXGIFactory_MakeWindowAssociation(this: *mut CETWEvent_IDXGIFactory_MakeWindowAssociation) -> () {
    let address = crate::resolve(0x18db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_MakeWindowAssociation) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_ResizeBuffers@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeBuffers_CETWEvent_IDXGISwapChain_ResizeBuffers(this: *mut CETWEvent_IDXGISwapChain_ResizeBuffers) -> () {
    let address = crate::resolve(0x18e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_ResizeBuffers) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?New@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@SAPEAV1@PEAXPEAVCDXGIOutput@@P6AX10@Z@Z
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_New(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_Release(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x18ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ForgetThisPrimary@CDXGIOutput@@SAXPEAV1@PEAX@Z
pub unsafe fn CDXGIOutput_ForgetThisPrimary(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x18f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1902c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@OcclusionModuleData@@QEAAXXZ
pub unsafe fn OcclusionModuleData_Init(this: *mut OcclusionModuleData) -> () {
    let address = crate::resolve(0x19048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OcclusionModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CFinalConstructHybridInfo@UCDXGISwapChainWrapper@@@@QEAA@PEAUCDXGISwapChainWrapper@@@Z
pub unsafe fn CFinalConstructHybridInfo_struct_CDXGISwapChainWrapper_CFinalConstructHybridInfo_struct_CDXGISwapChainWrapper(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1913c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRemoteDevice@@YAHXZ
pub unsafe fn IsRemoteDevice() -> i32 {
    let address = crate::resolve(0x191e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWARP@@YA_NPEAUHINSTANCE__@@@Z
pub unsafe fn IsWARP(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1935c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADEC@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741790___class_Valid__1071774972___class_Valid__1071774910___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x193c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_CreateSoftwareAdapter@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_CreateSoftwareAdapter_CETWEvent_IDXGIFactory_CreateSoftwareAdapter(this: *mut CETWEvent_IDXGIFactory_CreateSoftwareAdapter) -> () {
    let address = crate::resolve(0x193f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_CreateSoftwareAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConfigValueFromBuffer@@YAIPEBXK@Z
pub unsafe fn GetConfigValueFromBuffer(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x19450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertToKMT@CDXGISwapChain@@SAXPEBUDXGI_MULTIPLANE_OVERLAY_ATTRIBUTES@@PEAU_D3DKMT_MULTIPLANE_OVERLAY_ATTRIBUTES3@@@Z
pub unsafe fn CDXGISwapChain_ConvertToKMT(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x19470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FlushDevice@CDXGIIndirectSwapChain@@AEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_FlushDevice(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x1950c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?HResultFromNT@CDXGIIndirectSwapChain@@CAJJ@Z
pub unsafe fn CDXGIIndirectSwapChain_HResultFromNT(p0: i32) -> i32 {
    let address = crate::resolve(0x19578);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCAddUse(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x195e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_UCAddUse(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x195e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetPrivateFrameDuration(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x195f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_AddRef(this: *mut ATL_CComObject_class_CDXGIAdapter) -> u32 {
    let address = crate::resolve(0x19610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_AddRef(this: *mut ATL_CComObject_class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x19610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_AddRef(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> u32 {
    let address = crate::resolve(0x19610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_AddRef(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 {
    let address = crate::resolve(0x19610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_AddRef(this: *mut ATL_CComObject_class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x19610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_AddRef(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 {
    let address = crate::resolve(0x19610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHMonitor@CDXGIHMDEmulatedOutput@@UEAAPEAUHMONITOR__@@XZ
pub unsafe fn CDXGIHMDEmulatedOutput_GetHMonitor(this: *mut CDXGIHMDEmulatedOutput) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIHMDEmulatedOutput) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetDevice(this: *mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetDevice(this: *mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z
pub unsafe fn CDXGIBaseAdapter_RetireUsage(this: *mut CDXGIBaseAdapter, p0: u32) -> () {
    let address = crate::resolve(0x19640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetParent(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_GetParent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_POOL_DESC@@PEAPEAUIDXGISwapPool@@@Z
pub unsafe fn CDXGIFactory_CreateSwapPoolInternal(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIFactory_GetVidPnSourceId(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x19670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCreationFlags@CDXGIFactory@@UEAAIXZ
pub unsafe fn CDXGIFactory_GetCreationFlags(this: *mut CDXGIFactory) -> u32 {
    let address = crate::resolve(0x19680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z
pub unsafe fn CDXGIOutputDuplication_GetDesc(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x19690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ
pub unsafe fn CDXGILightweightDevice_GetKernelContextHandle(this: *mut CDXGILightweightDevice) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x196b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Display_AddRef(this: *mut ATL_CComObject_class_CDXGI2Display) -> u32 {
    let address = crate::resolve(0x196c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_AddRef(this: *mut ATL_CComObject_class_CDXGI2Enumeration) -> u32 {
    let address = crate::resolve(0x196c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_AddRef(this: *mut ATL_CComObject_class_CDXGI2Factory) -> u32 {
    let address = crate::resolve(0x196c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGI2Display@@UEAAJPEAUDXGI2_PREVIEW_DISPLAY_DESC@@@Z
pub unsafe fn CDXGI2Display_GetDesc(this: *mut CDXGI2Display, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_AddRef(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x19790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_AddRef(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x19790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@InterfaceAndModuleRef@@UEAAKXZ
pub unsafe fn InterfaceAndModuleRef_AddRef(this: *mut InterfaceAndModuleRef) -> u32 {
    let address = crate::resolve(0x19790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLockCount@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_GetLockCount(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x197a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_ShouldExitThread(this: *mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> bool {
    let address = crate::resolve(0x197b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??_FAutoHRGN@@QEAAXXZ
pub unsafe fn AutoHRGN_default_constructor_closure(this: *mut AutoHRGN) -> () {
    let address = crate::resolve(0x197c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CSourceBitsDIBSection_GetDesc(this: *mut CSourceBitsDIBSection, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x197e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CSourceBitsDIBSection_Map(this: *mut CSourceBitsDIBSection, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x197f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CSourceBits@@UEAA@XZ
pub unsafe fn CSourceBits_CSourceBits(this: *mut CSourceBits) -> () {
    let address = crate::resolve(0x19818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@CDXGIOutput@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIOutput_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseOwnershipImpl@CDXGIOutput@@QEAAX_N@Z
pub unsafe fn CDXGIOutput_ReleaseOwnershipImpl(this: *mut CDXGIOutput, p0: bool) -> () {
    let address = crate::resolve(0x19878);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_ReleaseOwnership@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_ReleaseOwnership_CETWEvent_IDXGIOutput_ReleaseOwnership(this: *mut CETWEvent_IDXGIOutput_ReleaseOwnership) -> () {
    let address = crate::resolve(0x19a84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_ReleaseOwnership) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepUser@CPrepWin32Sentinel@CDXGISwapChain@@AEAAJAEBUDXGI_OUTPUT_DESC@@PEBVCDXGIModeDesc@@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_PrepUser(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepWin32AndReturnAddRefedOutput@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_NPEAPEAV3@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_PrepWin32AndReturnAddRefedOutput(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: bool, p6: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x19af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPrepWin32Sentinel@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_CPrepWin32Sentinel(this: *mut CDXGISwapChain_CPrepWin32Sentinel) -> () {
    let address = crate::resolve(0x19d14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CPrepWin32Sentinel@CDXGISwapChain@@QEAA@PEAV1@PEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_N@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_CPrepWin32Sentinel_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: bool) -> () {
    let address = crate::resolve(0x19d4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHMonitor@CDXGIOutput@@UEAAPEAUHMONITOR__@@XZ
pub unsafe fn CDXGIOutput_GetHMonitor(this: *mut CDXGIOutput) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeDwm@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeDwm(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGIOutput_GetVBlankEvent(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIModeDesc@@QEAA@AEBUDXGI_MODE_DESC1@@@Z
pub unsafe fn CDXGIModeDesc_CDXGIModeDesc_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x19f0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ApplyHighDPIAwareShim@@YA_NPEAUHMONITOR__@@@Z
pub unsafe fn ApplyHighDPIAwareShim(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x19f64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateFullscreenObjects@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIPEBI@Z
pub unsafe fn CDXGISwapChain_CreateFullscreenObjects(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x19fe4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDriverCompatiblePrimary@CDXGISwapChain@@IEAAPEAUIDXGIResource@@PEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@PEBI@Z
pub unsafe fn CDXGISwapChain_CreateDriverCompatiblePrimary(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1a2d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseHybridFSSurfaces@CDXGISwapChain@@AEAAXXZ
pub unsafe fn CDXGISwapChain_ReleaseHybridFSSurfaces(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x1a5dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeWindow@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@J@Z
pub unsafe fn CDXGISwapChain_ResizeWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x1a674);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioEnterOrLeaveFullscreen@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@_N@Z
pub unsafe fn CDXGISwapChain_ScenarioEnterOrLeaveFullscreen(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x1a6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingOutputImpl@CDXGISwapChain@@QEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetContainingOutputImpl(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ab18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_SetFullscreenState(this: *mut CDXGISwapChain, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ab90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetFullscreenState(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1adf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenStateNonInvasive@CDXGISwapChain@@QEAAXPEAH@Z
pub unsafe fn CDXGISwapChain_GetFullscreenStateNonInvasive(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1aea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetContainingOutput(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1aed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1af80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetContainingOutput@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetContainingOutput_CETWEvent_IDXGISwapChain_GetContainingOutput(this: *mut CETWEvent_IDXGISwapChain_GetContainingOutput) -> () {
    let address = crate::resolve(0x1afcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetContainingOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrimarySurfacePrivateData@@YAXPEAUIDXGIResource@@IAEBVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn SetPrimarySurfacePrivateData(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1affc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildBackBufferPrimaryDescs@CDXGISwapChain@@KAXPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBUDXGI_MODE_DESC1@@IAEAVCDDI_PRIMARY_DESC@@3@Z
pub unsafe fn CDXGISwapChain_BuildBackBufferPrimaryDescs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1b060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?flip_compatible@CDDI_PRIMARY_DESC@@QEBA_NAEBV1@@Z
pub unsafe fn CDDI_PRIMARY_DESC_flip_compatible(this: *const CDDI_PRIMARY_DESC, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1b24c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDDI_PRIMARY_DESC, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??8@YA_NAEBUDXGI_DDI_MODE_DESC@@0@Z
pub unsafe fn operator(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1b288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@UIDXGIResource@@@ATL@@IEAA@PEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_CComPtrBase_struct_IDXGIResource(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1b2e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@VCDXGIOutput@@@ATL@@IEAA@PEAVCDXGIOutput@@@Z
pub unsafe fn ATL_CComPtrBase_class_CDXGIOutput_CComPtrBase_class_CDXGIOutput_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1b2e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCreateFullscreenSentinel@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CCreateFullscreenSentinel_CCreateFullscreenSentinel(this: *mut CDXGISwapChain_CCreateFullscreenSentinel) -> () {
    let address = crate::resolve(0x1b314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CCreateFullscreenSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1b33c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_SetFullscreenState@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_SetFullscreenState_CETWEvent_IDXGISwapChain_SetFullscreenState(this: *mut CETWEvent_IDXGISwapChain_SetFullscreenState) -> () {
    let address = crate::resolve(0x1b358);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_SetFullscreenState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1b388);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDWMImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDWMImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b3a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChain(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainDWMForwardEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChainDWM@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainDWMForwardEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x1b61c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?DescToDesc1@CDXGISwapChain@@SAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z
pub unsafe fn CDXGISwapChain_DescToDesc1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1b70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_ReleaseBuffer(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1c280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_AcquireBuffer(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1c300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1d0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1d0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?what@exception@@UEBAPEBDXZ
pub unsafe fn exception_what(this: *const exception) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1d0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const exception) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1exception@@UEAA@XZ
pub unsafe fn exception_exception(this: *mut exception) -> () {
    let address = crate::resolve(0x1d0f6);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut exception) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0exception@@QEAA@AEBV0@@Z
pub unsafe fn exception_exception_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1d0fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0exception@@QEAA@AEBQEBD@Z
pub unsafe fn exception_exception_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1d1b2);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckOcclusion@CDXGIFactory@@SAJPEAUHWND__@@0PEA_N@Z
pub unsafe fn CDXGIFactory_CheckOcclusion(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ed6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPreviousBackBufferInitialized@CDXGISwapChain@@IEAAXI@Z
pub unsafe fn CDXGISwapChain_SetPreviousBackBufferInitialized(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x34c58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMonitorPowerAndVidPnOwnership@CDXGISwapChain@@QEAAJXZ
pub unsafe fn CDXGISwapChain_CheckMonitorPowerAndVidPnOwnership(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x34c84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TransitionBackBuffer0ForProtection@CDXGISwapChain@@QEAAJXZ
pub unsafe fn CDXGISwapChain_TransitionBackBuffer0ForProtection(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x34cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertInvalidPresentCountToZero@CDXGISwapChain@@IEBAII@Z
pub unsafe fn CDXGISwapChain_ConvertInvalidPresentCountToZero(this: *const CDXGISwapChain, p0: u32) -> u32 {
    let address = crate::resolve(0x34e38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFlipRedirected@CDXGISwapChain@@QEAAX_N@Z
pub unsafe fn CDXGISwapChain_SetFlipRedirected(this: *mut CDXGISwapChain, p0: bool) -> () {
    let address = crate::resolve(0x34e5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RotateBackBufferIdentities@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@_N@Z
pub unsafe fn CDXGISwapChain_RotateBackBufferIdentities(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x34eb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDWMPlane@CDXGISwapChain@@AEBA_NI@Z
pub unsafe fn CDXGISwapChain_IsDWMPlane(this: *const CDXGISwapChain, p0: u32) -> bool {
    let address = crate::resolve(0x34fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, u32) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_SetPrivateDataInterface(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x350d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_UCEstablishCyclicReferences(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x35100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ
pub unsafe fn CDXGISwapChain_UCEstablishCyclicReferences(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x35100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain_CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x35114);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain4@@@@QEAA@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4_CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4) -> () {
    let address = crate::resolve(0x35114);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckExclusiveOwnership@CDXGIOutput@@QEAAJXZ
pub unsafe fn CDXGIOutput_CheckExclusiveOwnership(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x3513c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPowerState@CDXGIOutput@@QEAAJXZ
pub unsafe fn CDXGIOutput_CheckPowerState(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x351dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWMImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsDWMImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x352b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsDWM(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@QEAA@XZ
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4) -> () {
    let address = crate::resolve(0x354f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIHMDEmulatedOutput@@QEAA@XZ
pub unsafe fn CDXGIHMDEmulatedOutput_CDXGIHMDEmulatedOutput(this: *mut CDXGIHMDEmulatedOutput) -> () {
    let address = crate::resolve(0x354f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIHMDEmulatedOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIOutput@@QEAA@XZ
pub unsafe fn CDXGIOutput_CDXGIOutput_2(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x354f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIAdapter@@QEAA@XZ
pub unsafe fn CDXGIAdapter_CDXGIAdapter(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0x3551c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCriticalSection@@QEAA@XZ
pub unsafe fn CCriticalSection_CCriticalSection(this: *mut CCriticalSection) -> () {
    let address = crate::resolve(0x355e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CCriticalSection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIFactory1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIFactory1_CComPtr_struct_IDXGIFactory1(this: *mut ATL_CComPtr_struct_IDXGIFactory1) -> () {
    let address = crate::resolve(0x355ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIFactory1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUnknown@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUnknown_CComPtr_struct_IUnknown(this: *mut ATL_CComPtr_struct_IUnknown) -> () {
    let address = crate::resolve(0x355ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUnknown) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObjectRootExDxgi@VCComMultiThreadModelDxgi@@@@QEAA@XZ
pub unsafe fn CComObjectRootExDxgi_class_CComMultiThreadModelDxgi_CComObjectRootExDxgi_class_CComMultiThreadModelDxgi(this: *mut CComObjectRootExDxgi_class_CComMultiThreadModelDxgi) -> () {
    let address = crate::resolve(0x35620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComObjectRootExDxgi_class_CComMultiThreadModelDxgi) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1NotificationRegistry@@QEAA@XZ
pub unsafe fn NotificationRegistry_NotificationRegistry(this: *mut NotificationRegistry) -> () {
    let address = crate::resolve(0x358b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1OcclusionFactoryData@@QEAA@XZ
pub unsafe fn OcclusionFactoryData_OcclusionFactoryData(this: *mut OcclusionFactoryData) -> () {
    let address = crate::resolve(0x358b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OcclusionFactoryData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1StereoFactoryData@@QEAA@XZ
pub unsafe fn StereoFactoryData_StereoFactoryData(this: *mut StereoFactoryData) -> () {
    let address = crate::resolve(0x358b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoFactoryData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLock@CCriticalSection@@QEAA@XZ
pub unsafe fn CCriticalSection_CLock_CLock(this: *mut CCriticalSection_CLock) -> () {
    let address = crate::resolve(0x358ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CCriticalSection_CLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1COptLock@CCriticalSection@@QEAA@XZ
pub unsafe fn CCriticalSection_COptLock_COptLock(this: *mut CCriticalSection_COptLock) -> () {
    let address = crate::resolve(0x358f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CCriticalSection_COptLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CWriterLock@CSRWLock@@QEAA@XZ
pub unsafe fn CSRWLock_CWriterLock_CWriterLock(this: *mut CSRWLock_CWriterLock) -> () {
    let address = crate::resolve(0x35910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSRWLock_CWriterLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSwapChain@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAUHWND__@@@Z
pub unsafe fn CLazyModule_GetSwapChain(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x35938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1LockOwnerLock@@QEAA@XZ
pub unsafe fn LockOwnerLock_LockOwnerLock(this: *mut LockOwnerLock) -> () {
    let address = crate::resolve(0x3597c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LockOwnerLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1UniqueHMODULE@@QEAA@XZ
pub unsafe fn UniqueHMODULE_UniqueHMODULE(this: *mut UniqueHMODULE) -> () {
    let address = crate::resolve(0x35990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut UniqueHMODULE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UICompositionTargetHostPartner@Composition@UI@Windows@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner(this: *mut ATL_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D11Device@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11Device_CComPtr_struct_ID3D11Device(this: *mut ATL_CComPtr_struct_ID3D11Device) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D11Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandAllocator@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandAllocator_CComPtr_struct_ID3D12CommandAllocator_2(this: *mut ATL_CComPtr_struct_ID3D12CommandAllocator) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandAllocator) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandQueueInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueueInternal_CComPtr_struct_ID3D12CommandQueueInternal(this: *mut ATL_CComPtr_struct_ID3D12CommandQueueInternal) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandQueueInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12DebugDeviceInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12DebugDeviceInternal_CComPtr_struct_ID3D12DebugDeviceInternal(this: *mut ATL_CComPtr_struct_ID3D12DebugDeviceInternal) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12DebugDeviceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Device@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Device_CComPtr_struct_ID3D12Device(this: *mut ATL_CComPtr_struct_ID3D12Device) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12DeviceTest@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12DeviceTest_CComPtr_struct_ID3D12DeviceTest(this: *mut ATL_CComPtr_struct_ID3D12DeviceTest) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12DeviceTest) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Object@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Object_CComPtr_struct_ID3D12Object(this: *mut ATL_CComPtr_struct_ID3D12Object) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Object) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionDevice_CComPtr_struct_IDCompositionDevice(this: *mut ATL_CComPtr_struct_IDCompositionDevice) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionTarget@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionTarget_CComPtr_struct_IDCompositionTarget(this: *mut ATL_CComPtr_struct_IDCompositionTarget) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionTarget) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionVisual@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionVisual_CComPtr_struct_IDCompositionVisual(this: *mut ATL_CComPtr_struct_IDCompositionVisual) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionVisual) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionVisualPartner@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionVisualPartner_CComPtr_struct_IDCompositionVisualPartner(this: *mut ATL_CComPtr_struct_IDCompositionVisualPartner) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionVisualPartner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGI2PreviewFactory@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGI2PreviewFactory_CComPtr_struct_IDXGI2PreviewFactory(this: *mut ATL_CComPtr_struct_IDXGI2PreviewFactory) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGI2PreviewFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapter1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapter1_CComPtr_struct_IDXGIAdapter1(this: *mut ATL_CComPtr_struct_IDXGIAdapter1) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapter1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapterInternal2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapterInternal2_CComPtr_struct_IDXGIAdapterInternal2(this: *mut ATL_CComPtr_struct_IDXGIAdapterInternal2) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapterInternal2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDevice1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDevice1_CComPtr_struct_IDXGIDevice1(this: *mut ATL_CComPtr_struct_IDXGIDevice1) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDevice1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDevice2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDevice2_CComPtr_struct_IDXGIDevice2(this: *mut ATL_CComPtr_struct_IDXGIDevice2) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDevice2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDevice_CComPtr_struct_IDXGIDevice(this: *mut ATL_CComPtr_struct_IDXGIDevice) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDeviceInternal3@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDeviceInternal3_CComPtr_struct_IDXGIDeviceInternal3(this: *mut ATL_CComPtr_struct_IDXGIDeviceInternal3) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDeviceInternal3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIFactory@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIFactory_CComPtr_struct_IDXGIFactory(this: *mut ATL_CComPtr_struct_IDXGIFactory) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIFenceInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIFenceInternal_CComPtr_struct_IDXGIFenceInternal(this: *mut ATL_CComPtr_struct_IDXGIFenceInternal) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIFenceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIIndirectSwapChain@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIIndirectSwapChain_CComPtr_struct_IDXGIIndirectSwapChain(this: *mut ATL_CComPtr_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIKeyedMutex@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIKeyedMutex_CComPtr_struct_IDXGIKeyedMutex_2(this: *mut ATL_CComPtr_struct_IDXGIKeyedMutex) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIKeyedMutex) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGILightweightDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGILightweightDevice_CComPtr_struct_IDXGILightweightDevice(this: *mut ATL_CComPtr_struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIObject@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIObject_CComPtr_struct_IDXGIObject(this: *mut ATL_CComPtr_struct_IDXGIObject) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIObject) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIOutputDuplication@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIOutputDuplication_CComPtr_struct_IDXGIOutputDuplication(this: *mut ATL_CComPtr_struct_IDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResourceInternal2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResourceInternal2_CComPtr_struct_IDXGIResourceInternal2(this: *mut ATL_CComPtr_struct_IDXGIResourceInternal2) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResourceInternal2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResourceInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResourceInternal_CComPtr_struct_IDXGIResourceInternal(this: *mut ATL_CComPtr_struct_IDXGIResourceInternal) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResourceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISurface1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISurface1_CComPtr_struct_IDXGISurface1(this: *mut ATL_CComPtr_struct_IDXGISurface1) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISurface1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISurface@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISurface_CComPtr_struct_IDXGISurface(this: *mut ATL_CComPtr_struct_IDXGISurface) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UILockOwner@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ILockOwner_CComPtr_struct_ILockOwner(this: *mut ATL_CComPtr_struct_ILockOwner) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ILockOwner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUseCounted2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted2_CComPtr_struct_IUseCounted2(this: *mut ATL_CComPtr_struct_IUseCounted2) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUseCounted2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUseCounted@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted_CComPtr_struct_IUseCounted_2(this: *mut ATL_CComPtr_struct_IUseCounted) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUseCounted) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VIWarpPrivateAPI@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_IWarpPrivateAPI_CComPtr_class_IWarpPrivateAPI(this: *mut ATL_CComPtr_class_IWarpPrivateAPI) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_IWarpPrivateAPI) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VInterfaceAndModuleRef@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_InterfaceAndModuleRef_CComPtr_class_InterfaceAndModuleRef(this: *mut ATL_CComPtr_class_InterfaceAndModuleRef) -> () {
    let address = crate::resolve(0x359b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_InterfaceAndModuleRef) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLockedDLLGlobals@@QEAA@XZ
pub unsafe fn CLockedDLLGlobals_CLockedDLLGlobals(this: *mut CLockedDLLGlobals) -> () {
    let address = crate::resolve(0x359d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedDLLGlobals) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CThreadLock@@QEAA@XZ
pub unsafe fn CThreadLock_CThreadLock(this: *mut CThreadLock) -> () {
    let address = crate::resolve(0x359f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CThreadLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SafeHANDLE@@QEAA@XZ
pub unsafe fn SafeHANDLE_SafeHANDLE(this: *mut SafeHANDLE) -> () {
    let address = crate::resolve(0x35a58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeHANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$unique_usecntptr@UIDXGIFenceInternal@@@@QEAA@XZ
pub unsafe fn unique_usecntptr_struct_IDXGIFenceInternal_unique_usecntptr_struct_IDXGIFenceInternal(this: *mut unique_usecntptr_struct_IDXGIFenceInternal) -> () {
    let address = crate::resolve(0x35a8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_usecntptr_struct_IDXGIFenceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CRegistryWatcher@@QEAA@XZ
pub unsafe fn CRegistryWatcher_CRegistryWatcher(this: *mut CRegistryWatcher) -> () {
    let address = crate::resolve(0x35abc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRegistryWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213125___class_Valid_142213121___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213125___class_Valid_142213121___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x35b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213125___class_Valid_142213121___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x35b54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapChainIndexToPresent@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_SwapChainIndexToPresent(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 {
    let address = crate::resolve(0x35bc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Retrieve@CPrivateData@@QEBAXPEAX@Z
pub unsafe fn CPrivateData_Retrieve(this: *const CPrivateData, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x35bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CPrivateData, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapter@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapter_CComPtr_struct_IDXGIAdapter(this: *mut ATL_CComPtr_struct_IDXGIAdapter) -> () {
    let address = crate::resolve(0x35c44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCDXGIAdapter@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CDXGIAdapter_CComPtr_class_CDXGIAdapter(this: *mut ATL_CComPtr_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x35c44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetFrameStatistics@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetFrameStatistics_CETWEvent_IDXGISwapChain_GetFrameStatistics(this: *mut CETWEvent_IDXGISwapChain_GetFrameStatistics) -> () {
    let address = crate::resolve(0x35c78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetFrameStatistics) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LogMultiSwapChainPresentEvent@CDXGITelemetryHelper@@QEAAXXZ
pub unsafe fn CDXGITelemetryHelper_LogMultiSwapChainPresentEvent(this: *mut CDXGITelemetryHelper) -> () {
    let address = crate::resolve(0x35cd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCDXGIOutput@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CDXGIOutput_CComPtr_class_CDXGIOutput(this: *mut ATL_CComPtr_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x35d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrEx@VCDXGIOutput@@@@QEAA@XZ
pub unsafe fn CComPtrEx_class_CDXGIOutput_CComPtrEx_class_CDXGIOutput(this: *mut CComPtrEx_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x35d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComPtrEx_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIOutput@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIOutput_CComPtr_struct_IDXGIOutput(this: *mut ATL_CComPtr_struct_IDXGIOutput) -> () {
    let address = crate::resolve(0x35dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoHSDB@@QEAA@XZ
pub unsafe fn AutoHSDB_AutoHSDB(this: *mut AutoHSDB) -> () {
    let address = crate::resolve(0x35e08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHSDB) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISwapChain@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISwapChain_CComPtr_struct_IDXGISwapChain(this: *mut ATL_CComPtr_struct_IDXGISwapChain) -> () {
    let address = crate::resolve(0x35e34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoUnbindFromDWM@@QEAA@XZ
pub unsafe fn AutoUnbindFromDWM_AutoUnbindFromDWM(this: *mut AutoUnbindFromDWM) -> () {
    let address = crate::resolve(0x35e68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoUnbindFromDWM) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RotateBackBufferIdentities@?$CRotateBackBufferIdentities@UCDXGISwapChainWrapper@@@@QEAAJ_N@Z
pub unsafe fn CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper_RotateBackBufferIdentities(this: *mut CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper, p0: bool) -> i32 {
    let address = crate::resolve(0x35e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ObjectLock@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock_ObjectLock(this: *mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () {
    let address = crate::resolve(0x36084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@V?$Valid@$0MABOADED@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741653___class_Valid__1073741790___class_Valid__1073741637___class_Valid__2147483611___class_Valid__1073740008___class_Valid__1071774909___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x360b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741275___class_Valid__1073741823___class_Valid__1073741789___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x36118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741275___class_Valid__1073741789___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x36170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741275___class_Valid__1073741823___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x361c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741275___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3620c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIOutputDuplication@@QEAA@XZ
pub unsafe fn CDXGIOutputDuplication_CDXGIOutputDuplication() -> () {
    let address = crate::resolve(0x36250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x363a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAD@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x363e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAACH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x36430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x36470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutputDuplication_AcquireNextFrame(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x364b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertNTStatusToHResult@CDXGIOutputDuplication@@AEAAJJ@Z
pub unsafe fn CDXGIOutputDuplication_ConvertNTStatusToHResult(this: *mut CDXGIOutputDuplication, p0: i32) -> i32 {
    let address = crate::resolve(0x36e48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIOutputDuplication@@QEAAXXZ
pub unsafe fn CDXGIOutputDuplication_FinalRelease(this: *mut CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x36ed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z
pub unsafe fn CDXGIOutputDuplication_GetFrameDirtyRects(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z
pub unsafe fn CDXGIOutputDuplication_GetFrameMoveRects(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z
pub unsafe fn CDXGIOutputDuplication_GetFramePointerShape(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIOutputDuplication_GetParent(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Initialize@CDXGIOutputDuplication@@QEAAJPEAUIUnknown@@PEAVCDXGIBaseAdapter@@PEAVCDXGIOutput@@AEBUDXGI_OUTDUPL_DESC@@IPEBW4DXGI_FORMAT@@I@Z
pub unsafe fn CDXGIOutputDuplication_Initialize(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: u32) -> i32 {
    let address = crate::resolve(0x374a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsEqualObject@?$CComPtrBase@UIDXGISurface@@@ATL@@QEAA_NPEAUIUnknown@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGISurface_IsEqualObject(this: *mut ATL_CComPtrBase_struct_IDXGISurface, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x37c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGISurface, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CDXGIOutputDuplication_MapDesktopSurface(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ
pub unsafe fn CDXGIOutputDuplication_ReleaseFrame(this: *mut CDXGIOutputDuplication) -> i32 {
    let address = crate::resolve(0x37f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIOutput_ReleaseLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x38230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIOutput_TakeLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x38250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ
pub unsafe fn CDXGIOutputDuplication_UnMapDesktopSurface(this: *mut CDXGIOutputDuplication) -> i32 {
    let address = crate::resolve(0x38270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WarpBeginSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@@Z
pub unsafe fn CDXGIOutputDuplication_WarpBeginSystemMemoryCreation(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38374);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WarpEndSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@J@Z
pub unsafe fn CDXGIOutputDuplication_WarpEndSystemMemoryCreation(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x383a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateMandatoryAcl@@YAJPEAXPEAPEAU_ACL@@@Z
pub unsafe fn CreateMandatoryAcl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38674);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DxSecurityAttributesCreate@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z
pub unsafe fn DxSecurityAttributesCreate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitMutex@CDXGIMutexInSeparateThread@@QEAAJPEBG@Z
pub unsafe fn CDXGIMutexInSeparateThread_InitMutex(this: *mut CDXGIMutexInSeparateThread, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x388e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHandleIntegrityLevel@@YAJPEAX0@Z
pub unsafe fn SetHandleIntegrityLevel(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38b08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_CComObject_class_CDXGIHMDEmulatedOutput(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38c04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_CComObject_class_CDXGIHMDEmulatedOutput_2(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> () {
    let address = crate::resolve(0x38c88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1_com_error@@UEAA@XZ
pub unsafe fn com_error_com_error(this: *mut com_error) -> () {
    let address = crate::resolve(0x38d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x38d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x38d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E_com_error@@UEAAPEAXI@Z
pub unsafe fn com_error_vector_deleting_destructor(this: *mut com_error, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x38da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G_com_error@@UEAAPEAXI@Z
pub unsafe fn com_error_scalar_deleting_destructor(this: *mut com_error, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x38da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlComPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@@Z
pub unsafe fn ATL_AtlComPtrAssign(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x38dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38e24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGIAdapter@@QEAAXXZ
pub unsafe fn CDXGIAdapter_ETWWrite(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0x38ed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InlineIsEqualUnknown@ATL@@YAHAEBU_GUID@@@Z
pub unsafe fn ATL_InlineIsEqualUnknown(this: *mut ATL, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39158);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsD3D10Level9@@YA_NPEAUHINSTANCE__@@@Z
pub unsafe fn IsD3D10Level9(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3917c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLda@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_IsLda(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0x391a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_MismatchedVendorLda(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0x391c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_QueryInterface(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x391e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z
pub unsafe fn CDestructionNotifier_RegisterDestructionCallback(this: *mut CDestructionNotifier, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_Release(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> u32 {
    let address = crate::resolve(0x39290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_SetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x39314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x395f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z
pub unsafe fn CDestructionNotifier_UnregisterDestructionCallback(this: *mut CDestructionNotifier, p0: u32) -> i32 {
    let address = crate::resolve(0x39720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?next@OutputEnumerator@@QEAAPEBGXZ
pub unsafe fn OutputEnumerator_next(this: *mut OutputEnumerator) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x39a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OutputEnumerator) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$00@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$01@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$02@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$03@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$0A@@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39ed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$00@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x39ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$01@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x39ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$02@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x39f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$03@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x39f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x39f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$09@@YAXPEAEPEAM@Z
pub unsafe fn Sample_10(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BI@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_24(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BM@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_28(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BN@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_29(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FI@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_88(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FJ@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_89(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FH@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_87(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FL@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_91(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3a8a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3a92c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3a9bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3a9bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3aa4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3aadc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3ab6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3ab6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3ab6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3abfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3ac8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3ad10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3adbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3adbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3ae68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3af14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3afc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3afc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3afc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b06c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b19c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b19c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b248);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b248);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b2f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b2f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b2f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b2f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b2f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b2f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b44c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b44c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b4f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b4f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b4f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b4f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b5a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b5a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3b978);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3ba78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3ba78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3bb78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3bc78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3bd78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3bd78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3bd78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3be78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3bf78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3bffc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c08c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c08c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c11c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c1ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c23c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c23c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c23c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c2cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c35c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c35c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3c680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$00@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_1(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3c790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$01@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_2(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3c7a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$02@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_3(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3c7b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$03@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_4(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3c7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_0(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3c7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$09@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_10(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3c7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BI@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_24(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3c890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BM@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_28(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3c970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BN@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_29(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3c970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FF@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_85(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ca50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FG@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_86(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3cae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FH@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_87(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3cb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FI@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_88(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3cb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FL@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_91(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3cb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FJ@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_89(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3cc70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3df00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADDF@@@V?$Valid@$0MABOADFM@@@V?$Valid@$0EABOADEM@@@V?$Valid@$0MABOADDJ@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741823___class_Valid__1071775742___class_Valid__1071774923___class_Valid__1071774884___class_Valid_1075708748___class_Valid__1071774919___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3df2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0MABOAAAM@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1071775738___class_Valid__1071775739___class_Valid__1071775732___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3df98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3dfe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADDD@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADEB@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1071774972___class_Valid__1071774925___class_Valid__1073741130___class_Valid__1071775742___class_Valid__1071774911___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3e014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIOutputDuplication@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CComObject_class_CDXGIOutputDuplication(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CClosestMMHelper@@QEAA@AEBUDXGI_MODE_DESC1@@AEBVCDXGIModeDesc@@@Z
pub unsafe fn CClosestMMHelper_CClosestMMHelper(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIModeDesc@@QEAA@AEBU_devicemodeW@@@Z
pub unsafe fn CDXGIModeDesc_CDXGIModeDesc_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_FindClosestMatchingMode@@QEAA@PEAXPEBUDXGI_MODE_DESC@@1PEBUIUnknown@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_FindClosestMatchingMode_CETWEvent_IDXGIOutput_FindClosestMatchingMode(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e444);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetDisplaySurfaceData@@QEAA@PEAXPEAUIDXGISurface@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplaySurfaceData_CETWEvent_IDXGIOutput_GetDisplaySurfaceData(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e648);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetFrameStatistics@@QEAA@PEAXPEBUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetFrameStatistics_CETWEvent_IDXGIOutput_GetFrameStatistics(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e6f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetGammaControl@@QEAA@PEAXPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControl_CETWEvent_IDXGIOutput_GetGammaControl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e7b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetGammaControlCapabilities@@QEAA@PEAXPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControlCapabilities_CETWEvent_IDXGIOutput_GetGammaControlCapabilities(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e894);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_SetDisplaySurface@@QEAA@PEAXPEAUIDXGISurface@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_SetDisplaySurface_CETWEvent_IDXGIOutput_SetDisplaySurface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_SetGammaControl@@QEAA@PEAXPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_SetGammaControl_CETWEvent_IDXGIOutput_SetGammaControl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e9ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_TakeOwnership@@QEAA@PEAXPEBUIUnknown@@H@Z
pub unsafe fn CETWEvent_IDXGIOutput_TakeOwnership_CETWEvent_IDXGIOutput_TakeOwnership(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x3eacc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CSourceBitsDIBSection@@QEAA@AEBUDXGI_SURFACE_DESC@@PEAPEAUHDC__@@@Z
pub unsafe fn CSourceBitsDIBSection_CSourceBitsDIBSection(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3eb8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CComObject_class_CDXGIOutputDuplication_2(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x3ed90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIOutputDuplication@@QEAA@XZ
pub unsafe fn CDXGIOutputDuplication_CDXGIOutputDuplication_2(this: *mut CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x3ee04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_FindClosestMatchingMode@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_FindClosestMatchingMode_CETWEvent_IDXGIOutput_FindClosestMatchingMode_2(this: *mut CETWEvent_IDXGIOutput_FindClosestMatchingMode) -> () {
    let address = crate::resolve(0x3ef50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_FindClosestMatchingMode) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetDisplaySurfaceData@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplaySurfaceData_CETWEvent_IDXGIOutput_GetDisplaySurfaceData_2(this: *mut CETWEvent_IDXGIOutput_GetDisplaySurfaceData) -> () {
    let address = crate::resolve(0x3f010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetDisplaySurfaceData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetFrameStatistics@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetFrameStatistics_CETWEvent_IDXGIOutput_GetFrameStatistics_2(this: *mut CETWEvent_IDXGIOutput_GetFrameStatistics) -> () {
    let address = crate::resolve(0x3f070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetFrameStatistics) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetGammaControl@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControl_CETWEvent_IDXGIOutput_GetGammaControl_2(this: *mut CETWEvent_IDXGIOutput_GetGammaControl) -> () {
    let address = crate::resolve(0x3f0d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetGammaControl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetGammaControlCapabilities@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControlCapabilities_CETWEvent_IDXGIOutput_GetGammaControlCapabilities_2(this: *mut CETWEvent_IDXGIOutput_GetGammaControlCapabilities) -> () {
    let address = crate::resolve(0x3f130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetGammaControlCapabilities) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_SetDisplaySurface@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_SetDisplaySurface_CETWEvent_IDXGIOutput_SetDisplaySurface_2(this: *mut CETWEvent_IDXGIOutput_SetDisplaySurface) -> () {
    let address = crate::resolve(0x3f190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_SetDisplaySurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_SetGammaControl@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_SetGammaControl_CETWEvent_IDXGIOutput_SetGammaControl_2(this: *mut CETWEvent_IDXGIOutput_SetGammaControl) -> () {
    let address = crate::resolve(0x3f1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_SetGammaControl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_TakeOwnership@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_TakeOwnership_CETWEvent_IDXGIOutput_TakeOwnership_2(this: *mut CETWEvent_IDXGIOutput_TakeOwnership) -> () {
    let address = crate::resolve(0x3f250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_TakeOwnership) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??8CDXGIModeDesc@@QEBA_NAEBV0@@Z
pub unsafe fn CDXGIModeDesc_operator(this: *const CDXGIModeDesc, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3f2b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIModeDesc, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAACI@@@V?$Valid@$0IIHKAADC@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_Valid__2005270478___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_Valid__2005270478___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x3f310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_Valid__2005270478___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3f3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3f3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBits@@UEAAPEAXI@Z
pub unsafe fn CSourceBits_vector_deleting_destructor(this: *mut CSourceBits, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3f3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBits@@UEAAPEAXI@Z
pub unsafe fn CSourceBits_scalar_deleting_destructor(this: *mut CSourceBits, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3f3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBitsDIBSection@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsDIBSection_vector_deleting_destructor(this: *mut CSourceBitsDIBSection, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3f420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBitsDIBSection@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsDIBSection_scalar_deleting_destructor(this: *mut CSourceBitsDIBSection, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3f420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBitsExistingDXGISurface@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsExistingDXGISurface_vector_deleting_destructor(this: *mut CSourceBitsExistingDXGISurface, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3f490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBitsExistingDXGISurface@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsExistingDXGISurface_scalar_deleting_destructor(this: *mut CSourceBitsExistingDXGISurface, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3f490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_1_CloserDMF(this: *const CCloserDMF_1, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3f880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_1, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_2_CloserDMF(this: *const CCloserDMF_2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3f8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_3_CloserDMF(this: *const CCloserDMF_3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3f920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_4_CloserDMF(this: *const CCloserDMF_4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3f9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_0_CloserDMF(this: *const CCloserDMF_0, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3fa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_0, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertingRotatingStretchBlt@@YAXPEAVCSourceBits@@PEAUIDXGIResource@@PEBUSUBRESOURCE_BLT_MAP@@PEAUIDXGIFactory@@@Z
pub unsafe fn ConvertingRotatingStretchBlt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3fa70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIOutputDuplication@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x415ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyAllDuplicateOutputKernelContexts@CDXGIOutput@@QEAAXXZ
pub unsafe fn CDXGIOutput_DestroyAllDuplicateOutputKernelContexts(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x416d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z
pub unsafe fn CDXGIOutput_DuplicateOutput1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z
pub unsafe fn CDXGIOutput_DuplicateOutput(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DuplicateOutputInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@_NPEAPEAUIDXGIOutputDuplication@@@Z
pub unsafe fn CDXGIOutput_DuplicateOutputInternal(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: bool, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x417b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktop@CDXGIOutput@@QEAAXAEAVCDXGIModeDesc@@K@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x41ad4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktopWithQDC@CDXGIOutput@@QEAAXAEAUDXGI_MODE_DESC1@@I@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktopWithQDC(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x41bbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromRemoteDesktop@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGIOutput_FillModeDescFromRemoteDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x41d84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingMode1@CDXGIHMDEmulatedOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIHMDEmulatedOutput_FindClosestMatchingMode1(this: *mut CDXGIHMDEmulatedOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIHMDEmulatedOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingMode1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingMode(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeFromDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeImpl@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@K@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x421e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeValidate@CDXGIOutput@@QEAAXPEBXPEAX@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeValidate(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x42a28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z
pub unsafe fn CDXGIHMDEmulatedOutput_GetDesc1(this: *mut CDXGIHMDEmulatedOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIHMDEmulatedOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z
pub unsafe fn CDXGIHMDEmulatedOutput_GetDesc(this: *mut CDXGIHMDEmulatedOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIHMDEmulatedOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CSourceBitsExistingDXGISurface_GetDesc(this: *mut CSourceBitsExistingDXGISurface, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x42b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceData1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceData(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceDataForDIB@CDXGIOutput@@QEAAJPEAVCDXGISurfaceDIBSection@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceDataForDIB(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatistics(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43d68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CDXGIOutput_GetGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CDXGIOutput_GetGammaControlCapabilities(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMonitorRect@CDXGIOutput@@QEAAXPEAUtagRECT@@@Z
pub unsafe fn CDXGIOutput_GetMonitorRect(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x44810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOwnerDevice@CDXGIOutput@@AEAAJPEAPEAUIDXGIDeviceInternal3@@PEAPEAUILockOwner@@@Z
pub unsafe fn CDXGIOutput_GetOwnerDevice(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x448d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCompatibleWithDevice@@YA_NPEAUIUnknown@@PEAUIDXGIDeviceSubObject@@@Z
pub unsafe fn IsCompatibleWithDevice(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x44b18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CSourceBitsExistingDXGISurface_Map(this: *mut CSourceBitsExistingDXGISurface, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x44c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z
pub unsafe fn CDXGIOutput_ModifyGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_QueryInterface(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_QueryInterface(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_QueryInterface(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_Release(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 {
    let address = crate::resolve(0x44df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseOwnership@CDXGIOutput@@UEAAXXZ
pub unsafe fn CDXGIOutput_ReleaseOwnership(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x44e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResolvingNonConvertingCopy@@YAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1PEBUSUBRESOURCE_BLT_MAP@@@Z
pub unsafe fn ResolvingNonConvertingCopy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x44e68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z
pub unsafe fn CDXGIOutput_SetDisplaySurface(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGamma@CDXGIOutput@@IEAAJI@Z
pub unsafe fn CDXGIOutput_SetGamma(this: *mut CDXGIOutput, p0: u32) -> i32 {
    let address = crate::resolve(0x4514c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CDXGIOutput_SetGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x451e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x453b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x453b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIFactory_SetPrivateData(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x453b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x453c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x453c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x453c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetStretchSupported@CDXGIOutput@@QEBAX_N@Z
pub unsafe fn CDXGIOutput_SetStretchSupported(this: *const CDXGIOutput, p0: bool) -> () {
    let address = crate::resolve(0x456b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIOutput, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z
pub unsafe fn CDXGIOutput_TakeOwnership(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x45740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ
pub unsafe fn CSourceBitsExistingDXGISurface_Unmap(this: *mut CSourceBitsExistingDXGISurface) -> () {
    let address = crate::resolve(0x458a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ValidModeDesc@@YA_NPEAUDXGI_MODE_DESC1@@PEAUIDXGIDeviceInternal3@@PEBDPEAUIDXGIFactory@@@Z
pub unsafe fn ValidModeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x458d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z
pub unsafe fn CDXGIOutput_WaitForVBlankOrObjects(this: *mut CDXGIOutput, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x459a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?gammaToLinear@@YAMM@Z
pub unsafe fn gammaToLinear(p0: f32) -> f32 {
    let address = crate::resolve(0x45fc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?linearToGamma@@YAMM@Z
pub unsafe fn linearToGamma(p0: f32) -> f32 {
    let address = crate::resolve(0x45ffc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?toFloat32_AsUINT32Bits@float16@@QEBAIXZ
pub unsafe fn float16_toFloat32_AsUINT32Bits(this: *const float16) -> u32 {
    let address = crate::resolve(0x46374);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const float16) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECModule@@UEAAPEAXI@Z
pub unsafe fn CModule_vector_deleting_destructor(this: *mut CModule, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCModule@@UEAAPEAXI@Z
pub unsafe fn CModule_scalar_deleting_destructor(this: *mut CModule, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??_V@YAXPEAX@Z
pub unsafe fn operator_delete_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x46eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireExclusiveModeMutex@CModule@@QEAAJXZ
pub unsafe fn CModule_AcquireExclusiveModeMutex(this: *mut CModule) -> i32 {
    let address = crate::resolve(0x46eb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z
pub unsafe fn ATL_CAtlModuleT_class_CModule_AddCommonRGSReplacements(this: *mut ATL_CAtlModuleT_class_CModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModuleT_class_CModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlCallTermFunc@ATL@@YAXPEAU_ATL_MODULE70@1@@Z
pub unsafe fn ATL_AtlCallTermFunc(this: *mut ATL, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x46f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CheckDxgiDebugDll@@YAXXZ
pub unsafe fn CheckDxgiDebugDll() -> () {
    let address = crate::resolve(0x46fec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIGetDebugInterface1Impl@@YAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn DXGIGetDebugInterface1Impl(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIOutputMessage@@YAXP6AXPEBD@ZIKKPEAX0@Z
pub unsafe fn DXGIOutputMessage(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47248);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWRundown@CLazyModule@@QEAAXXZ
pub unsafe fn CLazyModule_ETWRundown(this: *mut CLazyModule) -> () {
    let address = crate::resolve(0x473e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_ETWWrite(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x47730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z
pub unsafe fn ATL_CAtlModule_GetGITPtr(this: *mut ATL_CAtlModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RecordJournal@@YAXIPEBD_N@Z
pub unsafe fn RecordJournal(p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x47b48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveGlobalDCompositionInfo@CLazyModule@@QEAAXPEAUHWND__@@PEAUIUnknown@@_N@Z
pub unsafe fn CLazyModule_RemoveGlobalDCompositionInfo(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x47b54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z
pub unsafe fn CModule_SDKLoadLibraryW(this: *mut CModule, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47d24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SafeAddUse@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAHXZ
pub unsafe fn CMTUseCountedObjectRootEx_struct_ILockOwner_SafeAddUse(this: *mut CMTUseCountedObjectRootEx_struct_ILockOwner) -> i32 {
    let address = crate::resolve(0x47ef4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObjectRootEx_struct_ILockOwner) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateGlobalDCompositionInfo@CLazyModule@@QEAAXPEAUHWND__@@PEAUIUnknown@@_N1@Z
pub unsafe fn CLazyModule_UpdateGlobalDCompositionInfo(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@PEAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CMTUseCountedObject_class_CDXGIIndirectSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a434);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CD3DX11ON12_RESOURCE_DESC_FROM11@@QEAA@AEBUD3D11_TEXTURE2D_DESC@@@Z
pub unsafe fn CD3DX11ON12_RESOURCE_DESC_FROM11_CD3DX11ON12_RESOURCE_DESC_FROM11(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a6bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIFactory_CreateSwapChain@@QEAA@PEAXPEBUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEBQEAUIDXGISwapChain@@@Z
pub unsafe fn CETWEvent_IDXGIFactory_CreateSwapChain_CETWEvent_IDXGIFactory_CreateSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a7ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIFactory_GetWindowAssociation@@QEAA@PEAXPEBQEAUHWND__@@@Z
pub unsafe fn CETWEvent_IDXGIFactory_GetWindowAssociation_CETWEvent_IDXGIFactory_GetWindowAssociation(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a8a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0InterfaceAndModuleRef@@QEAA@PEAUIUnknown@@PEAUHINSTANCE__@@@Z
pub unsafe fn InterfaceAndModuleRef_InterfaceAndModuleRef(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a968);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SPerNodeData@SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerNodeData_SPerNodeData() -> () {
    let address = crate::resolve(0x4a9d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerQueueTypeData() -> () {
    let address = crate::resolve(0x4a9e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0ScopedD3D12InternalDeviceChildCreation@@QEAA@PEAUID3D12DebugDeviceInternal@@@Z
pub unsafe fn ScopedD3D12InternalDeviceChildCreation_ScopedD3D12InternalDeviceChildCreation(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4aa64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_com_error@@QEAA@AEBV0@@Z
pub unsafe fn com_error_com_error_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4aa90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CMTUseCountedObject_class_CDXGIIndirectSwapChain_2(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x4ac68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGISurfaceDIBSection@@QEAA@XZ
pub unsafe fn CDXGISurfaceDIBSection_CDXGISurfaceDIBSection(this: *mut CDXGISurfaceDIBSection) -> () {
    let address = crate::resolve(0x4ad48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISurfaceDIBSection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_CreateSwapChain@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_CreateSwapChain_CETWEvent_IDXGIFactory_CreateSwapChain_2(this: *mut CETWEvent_IDXGIFactory_CreateSwapChain) -> () {
    let address = crate::resolve(0x4ad80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_CreateSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_GetWindowAssociation@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_GetWindowAssociation_CETWEvent_IDXGIFactory_GetWindowAssociation_2(this: *mut CETWEvent_IDXGIFactory_GetWindowAssociation) -> () {
    let address = crate::resolve(0x4ade0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_GetWindowAssociation) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x4ae40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@QEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x4ae64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@QEAA@XZ
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x4ae78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@QEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x4ae88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList____CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1InterfaceAndModuleRef@@UEAA@XZ
pub unsafe fn InterfaceAndModuleRef_InterfaceAndModuleRef_2(this: *mut InterfaceAndModuleRef) -> () {
    let address = crate::resolve(0x4aeb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ObjectLock@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__ObjectLock_ObjectLock(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__ObjectLock) -> () {
    let address = crate::resolve(0x4af0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SPerNodeData@SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerNodeData_SPerNodeData_2(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerNodeData) -> () {
    let address = crate::resolve(0x4af30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerNodeData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_SPerQueueTypeData_2(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData) -> () {
    let address = crate::resolve(0x4af80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ScopedD3D12InternalDeviceChildCreation@@QEAA@XZ
pub unsafe fn ScopedD3D12InternalDeviceChildCreation_ScopedD3D12InternalDeviceChildCreation_2(this: *mut ScopedD3D12InternalDeviceChildCreation) -> () {
    let address = crate::resolve(0x4aff4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ScopedD3D12InternalDeviceChildCreation) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4SAdapterDesc@@QEAAAEAU0@AEBU0@@Z
pub unsafe fn SAdapterDesc_operator_2(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4b290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??R?$unique_usecntptr_deleter@UIDXGIResource@@@@QEBAXPEAUIDXGIResource@@@Z
pub unsafe fn unique_usecntptr_deleter_struct_IDXGIResource_operator(this: *const unique_usecntptr_deleter_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const unique_usecntptr_deleter_struct_IDXGIResource, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_vector_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4b4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_scalar_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4b4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EInterfaceAndModuleRef@@UEAAPEAXI@Z
pub unsafe fn InterfaceAndModuleRef_vector_deleting_destructor(this: *mut InterfaceAndModuleRef, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4b560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GInterfaceAndModuleRef@@UEAAPEAXI@Z
pub unsafe fn InterfaceAndModuleRef_scalar_deleting_destructor(this: *mut InterfaceAndModuleRef, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4b560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_AddRef(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x4b5e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_ApplicationPresentationMode(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?ApplicationPresentationModeImpl@CDXGIFactory@@QEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_ApplicationPresentationModeImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CloseAdapters@CDXGIFactory@@AEAAXAEAU_D3DKMT_ENUMADAPTERS2@@P6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z
pub unsafe fn CDXGIFactory_CloseAdapters(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4bcb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CommandListSubmitted@SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAAXXZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData_CommandListSubmitted(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData) -> () {
    let address = crate::resolve(0x4bee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList__SPerQueueTypeData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z
pub unsafe fn CDXGIFactory_CreateDecodeSwapChainForCompositionSurfaceHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDisplaySwapChainInternal@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_CreateDisplaySwapChainInternal(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c1c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateIndirectSwapChainImpl@CDXGIFactory@@AEAAJPEAUIDXGIDevice@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z
pub unsafe fn CDXGIFactory_CreateIndirectSwapChainImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4c5a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChain_2(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDDA(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDWM(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForCoreWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForHwnd(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForHwndImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForHwndImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d9cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXPEAV1@@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4e100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CDXGIFactory_DumpObject(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DumpProducer@CDXGIFactory@@UEAAJXZ
pub unsafe fn CDXGIFactory_DumpProducer(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x4e4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_ETWWrite(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x4e6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_EnumWarpAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ef20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EscapeCB@@YAJPEAXPEBU_D3DDDICB_ESCAPE@@@Z
pub unsafe fn EscapeCB(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain_GetDevice(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fb50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetDevice(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fb50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@?QIDXGIIndirectSwapChain@@CDXGIIndirectSwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain__IDXGIIndirectSwapChain_GetParent(this: *mut CDXGIIndirectSwapChain__IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fb50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain__IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_GetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x501d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4_GetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x501d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIFactory_GetPrivateData(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x502d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGISwapChain_GetPrivateData(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x502e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z
pub unsafe fn CDXGIFactory_GetSharedResourceAdapterLuid(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x502f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z
pub unsafe fn CDXGIFactory_GetSummaryInfoQueueMessageID(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x50380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z
pub unsafe fn CDXGIFactory_GetWindowAssociation(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CDXGISurfaceDIBSection@@QEAAJII@Z
pub unsafe fn CDXGISurfaceDIBSection_Init(this: *mut CDXGISurfaceDIBSection, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x504d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISurfaceDIBSection, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowCloaked@@YAHPEAUHWND__@@@Z
pub unsafe fn IsWindowCloaked(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50b38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowTransparent@@YAHPEAUHWND__@@PEAUtagWINDOWINFO@@@Z
pub unsafe fn IsWindowTransparent(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50b78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LOEnter@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_LOEnter(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x50c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOLeave@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_LOLeave(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x50c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOTryEnter@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_LOTryEnter(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x50c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?NodeIndexFromQueue@@YAIPEAUID3D12CommandQueue@@@Z
pub unsafe fn NodeIndexFromQueue(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x50ca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?OnAltEnter@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_OnAltEnter(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x50cf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryHybridDiscreteList@@YAHPEAGI@Z
pub unsafe fn QueryHybridDiscreteList(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x51f04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryHybridVetoList@@YAHXZ
pub unsafe fn QueryHybridVetoList() -> i32 {
    let address = crate::resolve(0x51f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_QueryInterface(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@InterfaceAndModuleRef@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn InterfaceAndModuleRef_QueryInterface(this: *mut InterfaceAndModuleRef, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegistryAppOnHMDChangedCallback@CDXGIFactory@@SAX_NKPEAX@Z
pub unsafe fn CDXGIFactory_RegistryAppOnHMDChangedCallback(p0: bool, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x52050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(bool, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_Release(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x520c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@InterfaceAndModuleRef@@UEAAKXZ
pub unsafe fn InterfaceAndModuleRef_Release(this: *mut InterfaceAndModuleRef) -> u32 {
    let address = crate::resolve(0x522e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InterfaceAndModuleRef) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGISwapChain_SetPrivateData(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateDataHelper(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x52664);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateDataInterface(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIFactory_SetPrivateDataInterface(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x529c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TryCreateWatchdogThread@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_TryCreateWatchdogThread(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x529e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCDestroy(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x52b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_UCDestroy(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> () {
    let address = crate::resolve(0x52b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCReleaseUse(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x52b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0CGDAAF@@@V?$Valid@$0CGDAAI@@@V?$Valid@$0IACGDAAB@@@V?$Valid@$0IACGDAAF@@@V?$Valid@$0IACGDAAH@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_2502661___class_Valid_2502664___class_Valid__2144980991___class_Valid__2144980987___class_Valid__2144980985___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x534b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147467263___class_Valid__2147024809___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x534f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_DXGIContract_class_Valid_0___class_Valid__2147467262___class_Valid__2147467261___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270523___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x53534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2005270523___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x53584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGISwapChain_ResizeTarget@@QEAA@PEAXPEBUDXGI_MODE_DESC@@@Z
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeTarget_CETWEvent_IDXGISwapChain_ResizeTarget(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x535b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CMapHelper@@QEAA@PEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@II@Z
pub unsafe fn CMapHelper_CMapHelper(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> () {
    let address = crate::resolve(0x53670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$AutoHDC@V?$CComPtr@UIDXGISurface1@@@ATL@@@@QEAA@XZ
pub unsafe fn AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1_AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1(this: *mut AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1) -> () {
    let address = crate::resolve(0x536dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_ResizeTarget@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeTarget_CETWEvent_IDXGISwapChain_ResizeTarget_2(this: *mut CETWEvent_IDXGISwapChain_ResizeTarget) -> () {
    let address = crate::resolve(0x5375c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_ResizeTarget) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CMapHelper@@QEAA@XZ
pub unsafe fn CMapHelper_CMapHelper_2(this: *mut CMapHelper) -> () {
    let address = crate::resolve(0x537bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMapHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$CComPtrEx@VCDXGIOutput@@@@QEAAPEAVCDXGIOutput@@PEAV1@@Z
pub unsafe fn CComPtrEx_class_CDXGIOutput_operator(this: *mut CComPtrEx_class_CDXGIOutput, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x537dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComPtrEx_class_CDXGIOutput, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x53904);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBufferDecode@CDXGISwapChain@@QEAAJI@Z
pub unsafe fn CDXGISwapChain_AcquireBufferDecode(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x5396c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireNextIndirectBuffer@CDXGISwapChain@@AEAAJXZ
pub unsafe fn CDXGISwapChain_AcquireNextIndirectBuffer(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x539e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?AddAppCompatHighDPIAwareRegKey@@YAXXZ
pub unsafe fn AddAppCompatHighDPIAwareRegKey() -> () {
    let address = crate::resolve(0x53ac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?AddUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_AddUseBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x53ce8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AppPreventedFlip@CDXGISwapChain@@QEBAXXZ
pub unsafe fn CDXGISwapChain_AppPreventedFlip(this: *const CDXGISwapChain) -> () {
    let address = crate::resolve(0x53d60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Attach@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAXPEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_Attach(this: *mut ATL_CComPtrBase_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x53e58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIResource, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Blt@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1K@Z
pub unsafe fn CDXGISwapChainWrapper_Blt(this: *mut CDXGISwapChainWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> () {
    let address = crate::resolve(0x53e8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?BltRegion@CDXGISwapChain@@QEAAXPEAUIDXGIResource@@0PEBUSUBRESOURCE_BLT_MAP@@PEAUHRGN__@@PEBUtagPOINT@@@Z
pub unsafe fn CDXGISwapChain_BltRegion(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x53f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z
pub unsafe fn CDXGISwapChain_CheckDirectFlipSupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z
pub unsafe fn CDXGISwapChain_CheckMultiplaneOverlaySupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x541d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@QEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH11@Z
pub unsafe fn CDXGISwapChain_CheckMultiplaneOverlaySupportInternal(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x543b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CopyFrontToBack@CDXGISwapChain@@QEAAJXZ
pub unsafe fn CDXGISwapChain_CopyFrontToBack(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x549a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateFocusProxyWindow@CDXGISwapChain@@QEAAXAEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_CreateFocusProxyWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateHybridFSSurfaces@CDXGISwapChain@@AEAAJIIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn CDXGISwapChain_CreateHybridFSSurfaces(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54a8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreatePresentViaGdiTempSurface@CDXGISwapChain@@AEAAXXZ
pub unsafe fn CDXGISwapChain_CreatePresentViaGdiTempSurface(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x55190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxyFlipHelper@CDXGISwapChain@@AEAAJPEBUDXGI_SURFACE_DESC@@IIIIIPEAXPEBIPEAPEAUIDXGIResource@@_N4@Z
pub unsafe fn CDXGISwapChain_CreateProxyFlipHelper(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: bool, p10: bool) -> i32 {
    let address = crate::resolve(0x552dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// Method | PDB Internal | ABI __cdecl | ?DeviceInternalPresent@CDXGISwapChain@@IEAAJPEBUDXGI_PRESENTSURFACE@@PEBQEAUIDXGIResource@@IPEAU3@PEAXII@Z
pub unsafe fn CDXGISwapChain_DeviceInternalPresent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x55638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?EmulateScalingNone@CDXGISwapChain@@QEAAXAEAU_D3DKMT_PRESENT@@AEAU_D3DKMT_DIRTYREGIONS@@AEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_EmulateScalingNone(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x556fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z
pub unsafe fn CDXGISwapChain_EmulateXBOXBehavior(this: *mut CDXGISwapChain, p0: i32) -> () {
    let address = crate::resolve(0x55a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnableRedirection@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_EnableRedirection(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x55a0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ExplicitSynch@CDXGISwapChain@@IEAAXI@Z
pub unsafe fn CDXGISwapChain_ExplicitSynch(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x55af8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FLOAT_to_SRGB@@YAMM@Z
pub unsafe fn FLOAT_to_SRGB(p0: f32) -> f32 {
    let address = crate::resolve(0x55cf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipHybridPrimary@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@IPEAU_D3DKMT_PRESENT@@@Z
pub unsafe fn CDXGISwapChain_FlipHybridPrimary(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55d34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z
pub unsafe fn CDXGISwapChain_GetBackgroundColor(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x563e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetChildDeviceRemovedReason@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetChildDeviceRemovedReason(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5642c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCompositionSurface(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainedOutputHwnd@@YAJPEAUHWND__@@AEBV?$CComPtr@VCDXGIAdapter@@@ATL@@PEAPEAUIDXGIOutput@@@Z
pub unsafe fn GetContainedOutputHwnd(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5654c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCoreWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCrossAdapterFenceFlags@CDXGISwapChain@@AEAAIXZ
pub unsafe fn CDXGISwapChain_GetCrossAdapterFenceFlags(this: *mut CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x56680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ
pub unsafe fn CDXGISwapChain_GetCurrentBackBufferIndex(this: *mut CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x56710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCurrentCommandQueue(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentProxySurface@CDXGISwapChain@@IEAAPEAUIDXGIResource@@XZ
pub unsafe fn CDXGISwapChain_GetCurrentProxySurface(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x567c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z
pub unsafe fn CDXGISwapChain_GetDestSize(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x567f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatistics(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x568d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsPartner(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x568f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsTest(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z
pub unsafe fn CDXGISwapChain_GetFullscreenDesc(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z
pub unsafe fn CDXGISwapChain_GetHwnd(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn CDXGISwapChain_GetMatrixTransform(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z
pub unsafe fn CDXGISwapChain_GetMaximumFrameLatency(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56b90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMonitorRect@CDXGISwapChain@@IEBAHPEAUHWND__@@PEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetMonitorRect(this: *const CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayPriority@CDXGISwapChain@@IEAAXPEAH0@Z
pub unsafe fn CDXGISwapChain_GetMultiplaneOverlayPriority(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x56da8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetParent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGISwapChain_GetRotation(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetSourceRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z
pub unsafe fn CDXGISwapChain_GetSourceSize(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x570c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetTargetRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x571e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ
pub unsafe fn CDXGISwapChain_HasProxyFrontBufferSurface(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x572b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IncreaseBufferCountForeFSE@CDXGISwapChain@@QEAAXAEAI@Z
pub unsafe fn CDXGISwapChain_IncreaseBufferCountForeFSE(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x572c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitCrossAdapterFence@CDXGISwapChain@@AEAAJAEAUCrossAdapterFence@1@@Z
pub unsafe fn CDXGISwapChain_InitCrossAdapterFence(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5730c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIndirectUsingPrimaries@CDXGISwapChain@@AEAA_NPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_IsIndirectUsingPrimaries(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x57410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRectInSize@@YA_NPEBUtagRECT@@II@Z
pub unsafe fn IsRectInSize(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> bool {
    let address = crate::resolve(0x574fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRedirected@CDXGISwapChain@@IEBA_NXZ
pub unsafe fn CDXGISwapChain_IsRedirected(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x57558);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ
pub unsafe fn CDXGISwapChain_IsTemporaryMonoSupported(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x57590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTemporaryMonoSupportedImpl@CDXGISwapChain@@QEAAHXZ
pub unsafe fn CDXGISwapChain_IsTemporaryMonoSupportedImpl(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x575c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MSAAResolveBlit@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAXXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_MSAAResolveBlit(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> () {
    let address = crate::resolve(0x575e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareIndirectPresent@CDXGISwapChain@@AEAAJI@Z
pub unsafe fn CDXGISwapChain_PrepareIndirectPresent(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x5764c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z
pub unsafe fn CDXGISwapChain_PresentBuffer(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x57770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentViaGDI@CDXGISwapChain@@QEAAJPEBUtagRECT@@I0@Z
pub unsafe fn CDXGISwapChain_PresentViaGDI(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x579a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ProxyFlipBufferIndex@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_ProxyFlipBufferIndex(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 {
    let address = crate::resolve(0x57ba4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPublicUseCountWatcher_QueryInterface(this: *mut CPublicUseCountWatcher, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReCreateSwapchainBufferForProtection@CDXGISwapChain@@IEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_ReCreateSwapchainBufferForProtection(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57bf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecreateWindowedBuffers@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_RecreateWindowedBuffers(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x57e4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGIDeviceInternal3@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGIDeviceInternal3_Release(this: *mut ATL_CComPtrBase_struct_IDXGIDeviceInternal3) -> () {
    let address = crate::resolve(0x58270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIDeviceInternal3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGIIndirectSwapChain@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGIIndirectSwapChain_Release(this: *mut ATL_CComPtrBase_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x58270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGILightweightDevice@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGILightweightDevice_Release(this: *mut ATL_CComPtrBase_struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x58270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLastIndirectBuffer@CDXGISwapChain@@AEAAJIPEAX@Z
pub unsafe fn CDXGISwapChain_ReleaseLastIndirectBuffer(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_ReleaseUseBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x582e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z
pub unsafe fn CDXGISwapChain_ResizeTarget(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x586f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RestoreDesktopMode@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_RestoreDesktopMode(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x587f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioResizeTarget@CDXGISwapChain@@IEAAJPEBUDXGI_MODE_DESC1@@@Z
pub unsafe fn CDXGISwapChain_ScenarioResizeTarget(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z
pub unsafe fn CDXGISwapChain_SetBackgroundColor(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBltRedirected@CDXGISwapChain@@IEAAX_N0@Z
pub unsafe fn CDXGISwapChain_SetBltRedirected(this: *mut CDXGISwapChain, p0: bool, p1: bool) -> () {
    let address = crate::resolve(0x58ee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBltRedirected@CDXGISwapChain@@IEAAX_N@Z
pub unsafe fn CDXGISwapChain_SetBltRedirected_2(this: *mut CDXGISwapChain, p0: bool) -> () {
    let address = crate::resolve(0x58f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDecodeBuffer@CDXGISwapChain@@IEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_SetDecodeBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x590d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDestSize@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SetDestSize(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x591b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z
pub unsafe fn CDXGISwapChain_SetHardwareProtection(this: *mut CDXGISwapChain, p0: i32) -> i32 {
    let address = crate::resolve(0x59280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetPresentDuration(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x59370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_SetSourceRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x593d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_SetTargetRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x594d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SetupIndirectSwapChain@CDXGISwapChain@@AEAAJHPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_SetupIndirectSwapChain(this: *mut CDXGISwapChain, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x595c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldTerminateOnIndirectStall@CDXGISwapChain@@AEAA_NXZ
pub unsafe fn CDXGISwapChain_ShouldTerminateOnIndirectStall(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x598b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?StretchBlt@CDXGISwapChain@@AEAAJPEAUHDC__@@0PEBUtagRECT@@IAEBU3@@Z
pub unsafe fn CDXGISwapChain_StretchBlt(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapBuffers@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SwapBuffers(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x59d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SynchronizeCurrentDisplayProperties@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_SynchronizeCurrentDisplayProperties(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x59e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ
pub unsafe fn CPublicUseCountWatcher_UCBreakCyclicReferences(this: *mut CPublicUseCountWatcher) -> () {
    let address = crate::resolve(0x59f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ
pub unsafe fn CPublicUseCountWatcher_UCEstablishCyclicReferences(this: *mut CPublicUseCountWatcher) -> () {
    let address = crate::resolve(0x59f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_UCQueryInterface(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPublicUseCountWatcher_UCQueryInterface(this: *mut CPublicUseCountWatcher, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a0c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateEmulatedFrameStatistics@CDXGISwapChain@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGISwapChain_UpdateEmulatedFrameStatistics(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdatePrintScreenHandling@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_UpdatePrintScreenHandling(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x5a208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@VideoMemoryBudgetModuleData@@QEAAJXZ
pub unsafe fn VideoMemoryBudgetModuleData_Init(this: *mut VideoMemoryBudgetModuleData) -> i32 {
    let address = crate::resolve(0x5b0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut VideoMemoryBudgetModuleData) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsStereoEnabledInternal@StereoModuleData@@SA_NXZ
pub unsafe fn StereoModuleData_IsStereoEnabledInternal() -> bool {
    let address = crate::resolve(0x5b1ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidWindowMessage@NotificationRecord@NotificationRegistry@@QEBA_NXZ
pub unsafe fn NotificationRegistry_NotificationRecord_IsValidWindowMessage(this: *const NotificationRegistry_NotificationRecord) -> bool {
    let address = crate::resolve(0x5b220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry_NotificationRecord) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn CDXGIFactory_RegisterOcclusionStatusWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusWinRTDisplayPropertiesCB(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5b330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIAdapter_RegisterVideoMemoryBudgetChangeNotificationEvent(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterWindowMessageA@NotificationRegistry@@QEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn NotificationRegistry_RegisterWindowMessageA(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b5f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z
pub unsafe fn CDXGIFactory_SetStereoEnabled(this: *mut CDXGIFactory, p0: i32) -> () {
    let address = crate::resolve(0x5b640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z
pub unsafe fn CDXGIAdapter_UnregisterHardwareContentProtectionTeardownStatus(this: *mut CDXGIAdapter, p0: u32) -> () {
    let address = crate::resolve(0x5b720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z
pub unsafe fn CDXGIFactory_UnregisterStereoStatus(this: *mut CDXGIFactory, p0: u32) -> () {
    let address = crate::resolve(0x5b7b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_UnregisterStereoStatusWinRTDisplayPropertiesCB(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x5b810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z
pub unsafe fn CDXGIAdapter_UnregisterVideoMemoryBudgetChangeNotification(this: *mut CDXGIAdapter, p0: u32) -> () {
    let address = crate::resolve(0x5b860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIIndirectSwapChain@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CDXGIIndirectSwapChain_CDXGIIndirectSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5b970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGILightweightDevice@@IEAA@XZ
pub unsafe fn CDXGILightweightDevice_CDXGILightweightDevice() -> () {
    let address = crate::resolve(0x5ba8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GDI_THUNKS@@QEAA@XZ
pub unsafe fn GDI_THUNKS_GDI_THUNKS() -> () {
    let address = crate::resolve(0x5bb2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_CComObject_class_CDXGILightweightDevice(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> () {
    let address = crate::resolve(0x5bca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x5bd04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x5bd04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ADAPTER_HANDLE@@QEAA@XZ
pub unsafe fn ADAPTER_HANDLE_ADAPTER_HANDLE(this: *mut ADAPTER_HANDLE) -> () {
    let address = crate::resolve(0x5bd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ADAPTER_HANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIIndirectSwapChain@@QEAA@XZ
pub unsafe fn CDXGIIndirectSwapChain_CDXGIIndirectSwapChain_2(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x5bd90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGILightweightDevice@@IEAA@XZ
pub unsafe fn CDXGILightweightDevice_CDXGILightweightDevice_2(this: *mut CDXGILightweightDevice) -> () {
    let address = crate::resolve(0x5be48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DEVICE_HANDLE@@QEAA@XZ
pub unsafe fn DEVICE_HANDLE_DEVICE_HANDLE(this: *mut DEVICE_HANDLE) -> () {
    let address = crate::resolve(0x5bf74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEVICE_HANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5bfb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5bfb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDXGIIndirectSwapChain@@AEAAXPEBU_SECURITY_ATTRIBUTES@@KPEBGKPEAPEAUIDXGIResource@@PEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_Create(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5bfe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateForAdapter@CDXGILightweightDevice@@SAXPEAUIDXGIAdapter@@PEAPEAUIDXGILightweightDevice@@@Z
pub unsafe fn CDXGILightweightDevice_CreateForAdapter(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5c260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGILightweightDevice@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGICreateLightweightDeviceForAdapter@@YAJPEAUIDXGIAdapter@@PEAPEAUIDXGILightweightDevice@@@Z
pub unsafe fn DXGICreateLightweightDeviceForAdapter(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c5e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGIIndirectSwapChain@@QEAAXAEBUTConstructorArgs@1@@Z
pub unsafe fn CDXGIIndirectSwapChain_FinalConstruct(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5c630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIIndirectSwapChain@@QEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_FinalRelease(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x5c720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ
pub unsafe fn CDXGILightweightDevice_GetDeviceRemovedReason(this: *mut CDXGILightweightDevice) -> i32 {
    let address = crate::resolve(0x5c800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z
pub unsafe fn CDXGIIndirectSwapChain_GetGlobalMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z
pub unsafe fn CDXGIIndirectSwapChain_GetMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMetaDataInternal@CDXGIIndirectSwapChain@@AEAAJIPEAXPEAI_N@Z
pub unsafe fn CDXGIIndirectSwapChain_GetMetaDataInternal(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool) -> i32 {
    let address = crate::resolve(0x5c8d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?InitThunks@CDXGIIndirectSwapChain@@AEAAJXZ
pub unsafe fn CDXGIIndirectSwapChain_InitThunks(this: *mut CDXGIIndirectSwapChain) -> i32 {
    let address = crate::resolve(0x5c998);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Open@CDXGIIndirectSwapChain@@AEAAXPEAXKHPEBG0K@Z
pub unsafe fn CDXGIIndirectSwapChain_Open(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32) -> () {
    let address = crate::resolve(0x5cac8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_QueryInterface(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5cd50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_Release(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 {
    let address = crate::resolve(0x5cd70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5cde0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetForOutput@CDXGIIndirectSwapChain@@QEAAJPEAUIDXGIOutput@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIIndirectSwapChain_SetForOutput(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5cee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_SetGlobalMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5cfa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMetaData@CDXGIIndirectSwapChain@@QEAAJIPEAX_N@Z
pub unsafe fn CDXGIIndirectSwapChain_SetMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> i32 {
    let address = crate::resolve(0x5cfa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5d060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5d060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?StopIndirectDisplaySession@CDXGIIndirectSwapChain@@QEAAXPEAUIDXGIOutput@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIIndirectSwapChain_StopIndirectDisplaySession(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5d088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_UCQueryInterface(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5d120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainDDAEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChainDWM1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainDDAEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x5d244);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainDWMEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChainDWM@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainDWMEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: i32) -> () {
    let address = crate::resolve(0x5d31c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x5d3f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCoreWindowEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCoreWindowEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x5d4e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForHwndEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForHwndEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: i32) -> () {
    let address = crate::resolve(0x5d5c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGI2Display@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Display_CComObject_class_CDXGI2Display(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5d8f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGI2Enumeration@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_CComObject_class_CDXGI2Enumeration(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5d9e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGI2Factory@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_CComObject_class_CDXGI2Factory(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5da64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGI2Display@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGI2Display_CComObject_class_CDXGI2Display_2(this: *mut ATL_CComObject_class_CDXGI2Display) -> () {
    let address = crate::resolve(0x5dad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_CComObject_class_CDXGI2Enumeration_2(this: *mut ATL_CComObject_class_CDXGI2Enumeration) -> () {
    let address = crate::resolve(0x5db48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGI2Factory@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_CComObject_class_CDXGI2Factory_2(this: *mut ATL_CComObject_class_CDXGI2Factory) -> () {
    let address = crate::resolve(0x5dbe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGI2Enumeration@@QEAA@XZ
pub unsafe fn CDXGI2Enumeration_CDXGI2Enumeration(this: *mut CDXGI2Enumeration) -> () {
    let address = crate::resolve(0x5dc44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Enumeration) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGI2Display@@QEAA@XZ
pub unsafe fn CDXGI2Display_CDXGI2Display(this: *mut CDXGI2Display) -> () {
    let address = crate::resolve(0x5dc9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGI2Factory@@QEAA@XZ
pub unsafe fn CDXGI2Factory_CDXGI2Factory(this: *mut CDXGI2Factory) -> () {
    let address = crate::resolve(0x5dc9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Factory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGI2Display@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Display_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Display, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGI2Display@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Display_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Display, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Enumeration, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Enumeration, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dcf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGI2Factory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Factory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dd20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGI2Factory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGI2Factory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dd20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGI2FactoryImpl@@YAJPEAPEAUIDXGI2PreviewFactory@@@Z
pub unsafe fn CreateDXGI2FactoryImpl(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dd50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDisplayEnumeration@CDXGI2Factory@@UEAAJIPEAPEAUIDXGI2PreviewDisplayEnumeration@@@Z
pub unsafe fn CDXGI2Factory_CreateDisplayEnumeration(this: *mut CDXGI2Factory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Factory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDisplaySwapChain@CDXGI2Factory@@UEAAJPEAUIUnknown@@PEAUIDXGI2PreviewDisplay@@PEBUDXGI2_PREVIEW_SWAPCHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z
pub unsafe fn CDXGI2Factory_CreateDisplaySwapChain(this: *mut CDXGI2Factory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ddf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Factory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGI2Display@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Display_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e0d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGI2Enumeration@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e1c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGI2Factory@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e2ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Disable@CDXGI2Display@@QEAAXXZ
pub unsafe fn CDXGI2Display_Disable(this: *mut CDXGI2Display) -> () {
    let address = crate::resolve(0x5e398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Enable@CDXGI2Display@@QEAAXXZ
pub unsafe fn CDXGI2Display_Enable(this: *mut CDXGI2Display) -> () {
    let address = crate::resolve(0x5e41c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGI2Enumeration@@QEAAJXZ
pub unsafe fn CDXGI2Enumeration_FinalConstruct(this: *mut CDXGI2Enumeration) -> i32 {
    let address = crate::resolve(0x5e4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Enumeration) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCount@CDXGI2Enumeration@@UEAAIXZ
pub unsafe fn CDXGI2Enumeration_GetCount(this: *mut CDXGI2Enumeration) -> u32 {
    let address = crate::resolve(0x5e670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Enumeration) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetItem@CDXGI2Enumeration@@UEAAJIPEAPEAUIDXGI2PreviewDisplay@@@Z
pub unsafe fn CDXGI2Enumeration_GetItem(this: *mut CDXGI2Enumeration, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Enumeration, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPowerState@CDXGI2Display@@UEAAHXZ
pub unsafe fn CDXGI2Display_GetPowerState(this: *mut CDXGI2Display) -> i32 {
    let address = crate::resolve(0x5e790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?HmdDisplayControl@@YAJPEAU_D3DKMT_HMD_DISPLAY_CONTROL@@@Z
pub unsafe fn HmdDisplayControl(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e81c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGI2Display@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Display_QueryInterface(this: *mut ATL_CComObject_class_CDXGI2Display, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ea80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_QueryInterface(this: *mut ATL_CComObject_class_CDXGI2Enumeration, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5eaa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_QueryInterface(this: *mut ATL_CComObject_class_CDXGI2Factory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5eac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Display_Release(this: *mut ATL_CComObject_class_CDXGI2Display) -> u32 {
    let address = crate::resolve(0x5eae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Display) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Enumeration_Release(this: *mut ATL_CComObject_class_CDXGI2Enumeration) -> u32 {
    let address = crate::resolve(0x5eb50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Enumeration) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGI2Factory_Release(this: *mut ATL_CComObject_class_CDXGI2Factory) -> u32 {
    let address = crate::resolve(0x5eb50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGI2Factory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateModeAndSource@CDXGI2Display@@QEAAXXZ
pub unsafe fn CDXGI2Display_UpdateModeAndSource(this: *mut CDXGI2Display) -> () {
    let address = crate::resolve(0x5ebb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WaitForVBlank@CDXGI2Display@@UEAAJXZ
pub unsafe fn CDXGI2Display_WaitForVBlank(this: *mut CDXGI2Display) -> i32 {
    let address = crate::resolve(0x5ed10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGI2Display) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReparentOutputs@@YAXPEAUSAdapterDesc@@0@Z
pub unsafe fn ReparentOutputs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5f100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SOutputDesc@@QEAA@IAEBU_DISPLAY_DEVICEW@@_N@Z
pub unsafe fn SOutputDesc_SOutputDesc_2(p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x5f20c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SOutputDesc@@QEAA@IPEBG_N1@Z
pub unsafe fn SOutputDesc_SOutputDesc_3(p0: u32, p1: *mut ::core::ffi::c_void, p2: bool, p3: bool) -> () {
    let address = crate::resolve(0x5f2a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, bool, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?InitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAJXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_InitThread(this: *mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> i32 {
    let address = crate::resolve(0x5f52c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@KAKPEAX@Z
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_WorkerThread(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5f640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnderlyingHwnd@@YAPEAUHWND__@@PEAUIUnknown@@@Z
pub unsafe fn GetUnderlyingHwnd(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5f704);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegDWORD@@YA_NPEAUHKEY__@@PEBDPEAK@Z
pub unsafe fn RegDWORD(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x5f880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegDWORDPresentAndNonZero@@YA_NPEAUHKEY__@@PEBD@Z
pub unsafe fn RegDWORDPresentAndNonZero(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x5f8e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?WaitCallback@@YAXPEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_WAIT@@K@Z
pub unsafe fn WaitCallback(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> () {
    let address = crate::resolve(0x5f940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?WaitWorker@@YAXPEAVCRegistryWatcher@@PEAU_TP_WAIT@@@Z
pub unsafe fn WaitWorker(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5f95c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

