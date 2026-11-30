//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
    /// Dtor | PE Export | ABI __cdecl | ??1?$CUseCountedObjectRootEx@UID3D12LayeredDevice@@@@QEAA@XZ
    #[link_name = "??1?$CUseCountedObjectRootEx@UID3D12LayeredDevice@@@@QEAA@XZ"]
    pub fn CUseCountedObjectRootEx_struct_ID3D12LayeredDevice_CUseCountedObjectRootEx_struct_ID3D12LayeredDevice(this: *mut CUseCountedObjectRootEx_struct_ID3D12LayeredDevice) -> ();

    /// Dtor | PE Export | ABI __cdecl | ??1CDXGIEnumeratedMode@@QEAA@XZ
    #[link_name = "??1CDXGIEnumeratedMode@@QEAA@XZ"]
    pub fn CDXGIEnumeratedMode_CDXGIEnumeratedMode(this: *mut CDXGIEnumeratedMode) -> ();

    /// Dtor | PE Export | ABI __cdecl | ??1CDXGIModeDesc@@QEAA@XZ
    #[link_name = "??1CDXGIModeDesc@@QEAA@XZ"]
    pub fn CDXGIModeDesc_CDXGIModeDesc_3(this: *mut CDXGIModeDesc) -> ();

    /// Dtor | PE Export | ABI __cdecl | ??1SGuid@@QEAA@XZ
    #[link_name = "??1SGuid@@QEAA@XZ"]
    pub fn SGuid_SGuid(this: *mut SGuid) -> ();

    /// Operator | PE Export | ABI __cdecl | ??3@YAXPEAX0@Z
    #[link_name = "??3@YAXPEAX0@Z"]
    pub fn operator_delete_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ();

    /// Method | PE Export | ABI __cdecl | ?DeviceCompletedHWNDFullscreenTransition@CD3D12Device@@UEAAXXZ
    #[link_name = "?DeviceCompletedHWNDFullscreenTransition@CD3D12Device@@UEAAXXZ"]
    pub fn CD3D12Device_DeviceCompletedHWNDFullscreenTransition(this: *mut CD3D12Device) -> ();

    /// Method | PE Export | ABI __cdecl | ?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ
    #[link_name = "?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"]
    pub fn CDelegatingUseCountedObject_class_CD3D12Resource_LUCBeginLayerDestruction(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> ();

    /// Method | PE Export | ABI __cdecl | ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ
    #[link_name = "?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"]
    pub fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_LUCBeginLayerDestruction(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> ();

    /// Method | PE Export | ABI __cdecl | ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ
    #[link_name = "?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ"]
    pub fn CMTUseCountedObject_class_CDXGISwapChain_LUCBeginLayerDestruction(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> ();

    /// Method | PE Export | ABI __cdecl | ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAXXZ
    #[link_name = "?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAXXZ"]
    pub fn CMTUseCountedObject_class_CDXGISwapPool_LUCBeginLayerDestruction(this: *mut CMTUseCountedObject_class_CDXGISwapPool) -> ();

    /// Method | PE Export | ABI __cdecl | ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ
    #[link_name = "?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"]
    pub fn CUseCountedObject_class_CD3D12Resource_LUCBeginLayerDestruction(this: *mut CUseCountedObject_class_CD3D12Resource) -> ();

    /// Method | PE Export | ABI __cdecl | ?ReleaseResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z
    #[link_name = "?ReleaseResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"]
    pub fn CD3D12Device_ReleaseResource(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> ();

    /// Accessor | PE Export | ABI __cdecl | ?SetTransitionalPrimaryResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z
    #[link_name = "?SetTransitionalPrimaryResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"]
    pub fn CD3D12Device_SetTransitionalPrimaryResource(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> ();

    /// Method | PE Export | ABI __cdecl | ?UCBreakCyclicReferences@CD3D12Resource@@UEAAXXZ
    #[link_name = "?UCBreakCyclicReferences@CD3D12Resource@@UEAAXXZ"]
    pub fn CD3D12Resource_UCBreakCyclicReferences(this: *mut CD3D12Resource) -> ();

    /// Method | PE Export | ABI __cdecl | ?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ
    #[link_name = "?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ"]
    pub fn CPublicUseCountWatcher_UCDestroy(this: *mut CPublicUseCountWatcher) -> ();

    /// Method | PE Export | ABI __cdecl | ?UCEstablishCyclicReferences@CD3D12Resource@@UEAAXXZ
    #[link_name = "?UCEstablishCyclicReferences@CD3D12Resource@@UEAAXXZ"]
    pub fn CD3D12Resource_UCEstablishCyclicReferences(this: *mut CD3D12Resource) -> ();

    /// Method | PE Export | ABI __cdecl | ?Unmap@CD3D12Device@@UEAAXPEAUIDXGIResource@@I@Z
    #[link_name = "?Unmap@CD3D12Device@@UEAAXPEAUIDXGIResource@@I@Z"]
    pub fn CD3D12Device_Unmap(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32) -> ();

    /// Method | PE Export | ABI __cdecl | ?Unmap@CSourceBitsDIBSection@@UEAAXXZ
    #[link_name = "?Unmap@CSourceBitsDIBSection@@UEAAXXZ"]
    pub fn CSourceBitsDIBSection_Unmap(this: *mut CSourceBitsDIBSection) -> ();

    /// CFunc | PE Export | ABI __cdecl | ?ApplyCompatResolutionQuirking@@YAXPEAI0@Z
    #[link_name = "?ApplyCompatResolutionQuirking@@YAXPEAI0@Z"]
    pub fn ApplyCompatResolutionQuirking(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ();

    /// CFunc | PE Export | ABI __cdecl | ?CompatValue@@YAHPEBDPEA_K@Z
    #[link_name = "?CompatValue@@YAHPEBDPEA_K@Z"]
    pub fn CompatValue(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?CompatString@@YAHPEBDPEA_KPEAD_N@Z
    #[link_name = "?CompatString@@YAHPEBDPEA_KPEAD_N@Z"]
    pub fn CompatString(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool) -> i32;

    /// Method | PE Export | ABI __cdecl | ?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z
    #[link_name = "?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z"]
    pub fn CD3D12Resource_CreateSubresourceSurface(this: *mut CD3D12Resource, p0: u32, p1: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetContextResolver@CD3D12Device@@UEAAJPEAPEAX@Z
    #[link_name = "?GetContextResolver@CD3D12Device@@UEAAJPEAPEAX@Z"]
    pub fn CD3D12Device_GetContextResolver(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetCurrentCommandQueue@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z
    #[link_name = "?GetCurrentCommandQueue@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z"]
    pub fn CDXGISwapPool_GetCurrentCommandQueue(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEA_K@Z
    #[link_name = "?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetDDIHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@UEAAJPEA_K@Z
    #[link_name = "?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4_GetDDIHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEA_K@Z
    #[link_name = "?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetSharedHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@UEAAJPEA_K@Z
    #[link_name = "?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4_GetSharedHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z
    #[link_name = "?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"]
    pub fn CD3D12Resource_GetSharedHandle(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEAI@Z
    #[link_name = "?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEAI@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetUsage(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@UEAAJPEAI@Z
    #[link_name = "?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@UEAAJPEAI@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4_GetUsage(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, p0: *mut ::core::ffi::c_void) -> i32;

    /// Method | PE Export | ABI __cdecl | ?Map@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z
    #[link_name = "?Map@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z"]
    pub fn CD3D12Device_Map(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32;

    /// Method | PE Export | ABI __cdecl | ?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z
    #[link_name = "?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z"]
    pub fn CD3D12Resource_Map(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: u32) -> i32;

    /// Method | PE Export | ABI __cdecl | ?PresentMultiplaneOverlay@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z
    #[link_name = "?PresentMultiplaneOverlay@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z"]
    pub fn CD3D12Device_PresentMultiplaneOverlay(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z
    #[link_name = "?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z"]
    pub fn CD3D12Resource_SetEvictionPriority(this: *mut CD3D12Resource, p0: u32) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?SetHardwareProtection@CD3D12Device@@UEAAJPEAUIDXGIResource@@H@Z
    #[link_name = "?SetHardwareProtection@CD3D12Device@@UEAAJPEAUIDXGIResource@@H@Z"]
    pub fn CD3D12Device_SetHardwareProtection(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: i32) -> i32;

    /// Method | PE Export | ABI __cdecl | ?Unmap@CD3D12Resource@@UEAAJXZ
    #[link_name = "?Unmap@CD3D12Resource@@UEAAJXZ"]
    pub fn CD3D12Resource_Unmap(this: *mut CD3D12Resource) -> i32;

    /// Method | PE Export | ABI __cdecl | ?AcquireBuffer@CDXGISwapPool@@UEAAJPEAUIDXGIResource@@I@Z
    #[link_name = "?AcquireBuffer@CDXGISwapPool@@UEAAJPEAUIDXGIResource@@I@Z"]
    pub fn CDXGISwapPool_AcquireBuffer(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: u32) -> i32;

    /// Refcount | PE Export | ABI __cdecl | ?AddRef@CSwapBuffer@@UEAAKXZ
    #[link_name = "?AddRef@CSwapBuffer@@UEAAKXZ"]
    pub fn CSwapBuffer_AddRef(this: *mut CSwapBuffer) -> u32;

    /// Accessor | PE Export | ABI __cdecl | ?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ
    #[link_name = "?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ"]
    pub fn CDXGIAdapter_GetRdpAdapter(this: *mut CDXGIAdapter) -> *mut ::core::ffi::c_void;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"]
    pub fn CDelegatingUseCountedObject_class_CD3D12Resource_LUCCompleteLayerConstruction(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ"]
    pub fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_LUCCompleteLayerConstruction(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJXZ"]
    pub fn CMTUseCountedObject_class_CDXGISwapChain_LUCCompleteLayerConstruction(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAJXZ"]
    pub fn CMTUseCountedObject_class_CDXGISwapPool_LUCCompleteLayerConstruction(this: *mut CMTUseCountedObject_class_CDXGISwapPool) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"]
    pub fn CUseCountedObject_class_CD3D12Resource_LUCCompleteLayerConstruction(this: *mut CUseCountedObject_class_CD3D12Resource) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?PIXBeginCapture@@YAJIPEAX@Z
    #[link_name = "?PIXBeginCapture@@YAJIPEAX@Z"]
    pub fn PIXBeginCapture(p0: u32, p1: *mut ::core::ffi::c_void) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?PIXEndCapture@@YAJH@Z
    #[link_name = "?PIXEndCapture@@YAJH@Z"]
    pub fn PIXEndCapture(p0: i32) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?PIXGetCaptureState@@YAIXZ
    #[link_name = "?PIXGetCaptureState@@YAIXZ"]
    pub fn PIXGetCaptureState() -> u32;

    /// Method | PE Export | ABI __cdecl | ?RotateResourceIdentities@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z
    #[link_name = "?RotateResourceIdentities@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z"]
    pub fn CD3D12Device_RotateResourceIdentities(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z
    #[link_name = "?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z"]
    pub fn DXGIDumpJournal(p0: *mut ::core::ffi::c_void) -> ();

    /// CFunc | PE Export | ABI __cdecl | ?DXGIRevertToSxS@@YAHXZ
    #[link_name = "?DXGIRevertToSxS@@YAHXZ"]
    pub fn DXGIRevertToSxS() -> i32;

}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsWindowedStereoEnabled(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x1130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusEvent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForCompositionSurfaceHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z
pub unsafe fn CDXGIAdapter_UnregisterHardwareContentProtectionTeardownStatus(this: *mut CDXGIAdapter, p0: u32) -> () {
    let address = crate::resolve(0x1350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterHardwareContentProtectionTeardownStatusEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIAdapter_RegisterHardwareContentProtectionTeardownStatusEvent(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x14f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@HardwareContentProtectionTeardownModuleData@@QEAAJXZ
pub unsafe fn HardwareContentProtectionTeardownModuleData_Init(this: *mut HardwareContentProtectionTeardownModuleData) -> i32 {
    let address = crate::resolve(0x1518);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HardwareContentProtectionTeardownModuleData) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetRestrictToOutput(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z
pub unsafe fn CDXGISwapChain_GetDesc1(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z
pub unsafe fn CDXGISwapChain_CheckDirectFlipSupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z
pub unsafe fn CDXGISwapChain_CheckPresentDurationSupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x18a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsMedia(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1ce8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__CheckPresentDurationSupport_unsigned_int__unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__CheckPresentDurationSupport_unsigned_int__unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1d0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__CheckPresentDurationSupport_unsigned_int__unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCompositionSurfaceHandleEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCompositionSurfaceHandleEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x1dfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1edc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ
pub unsafe fn CDXGIBaseAdapter_GetPrimaryVidPnSourceId(this: *mut CDXGIBaseAdapter) -> u32 {
    let address = crate::resolve(0x2cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsProcessDWM@@YAHXZ
pub unsafe fn IsProcessDWM() -> i32 {
    let address = crate::resolve(0x2d7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?DuplicateHandleSameAccess@@YAJPEAXPEAPEAX@Z
pub unsafe fn DuplicateHandleSameAccess(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x30b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SupportsOverlays@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_SupportsOverlays(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x3150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_UCReleaseUse(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x3520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_UCAddUse(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x3570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_Release(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x35c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_AddRef(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x3650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0HybridInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_HybridInfo_HybridInfo() -> () {
    let address = crate::resolve(0x3c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1HybridInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_HybridInfo_HybridInfo_2(this: *mut CDXGISwapChain_HybridInfo) -> () {
    let address = crate::resolve(0x3cfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_HybridInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResource@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResource_CComPtr_struct_IDXGIResource(this: *mut ATL_CComPtr_struct_IDXGIResource) -> () {
    let address = crate::resolve(0x3e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrBase@VCDXGIOutput@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtrBase_class_CDXGIOutput_CComPtrBase_class_CDXGIOutput(this: *mut ATL_CComPtrBase_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x3e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UID3D12CommandAllocator@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandAllocator_CComPtr_struct_ID3D12CommandAllocator() -> () {
    let address = crate::resolve(0x3e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueue_CComPtr_struct_ID3D12CommandQueue() -> () {
    let address = crate::resolve(0x3e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIDXGIResource@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResource_CComPtr_struct_IDXGIResource_2() -> () {
    let address = crate::resolve(0x3e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIUseCounted@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted_CComPtr_struct_IUseCounted() -> () {
    let address = crate::resolve(0x3e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@UIDXGIResource@@@ATL@@IEAA@PEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_CComPtrBase_struct_IDXGIResource(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@VCDXGIOutput@@@ATL@@IEAA@PEAVCDXGIOutput@@@Z
pub unsafe fn ATL_CComPtrBase_class_CDXGIOutput_CComPtrBase_class_CDXGIOutput_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?close@SafeHANDLE@@QEAAXXZ
pub unsafe fn SafeHANDLE_close(this: *mut SafeHANDLE) -> () {
    let address = crate::resolve(0x3ebc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeHANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SafeHANDLE@@QEAA@XZ
pub unsafe fn SafeHANDLE_SafeHANDLE(this: *mut SafeHANDLE) -> () {
    let address = crate::resolve(0x3ee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeHANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unlock@ObjectLock@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAXXZ
pub unsafe fn CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock_Unlock(this: *mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () {
    let address = crate::resolve(0x4108);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyOwnedBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_DestroyOwnedBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4158);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueue_CComPtr_struct_ID3D12CommandQueue_2(this: *mut ATL_CComPtr_struct_ID3D12CommandQueue) -> () {
    let address = crate::resolve(0x42b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandQueue) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RetrieveKMTHandle@@YAIPEAUIUnknown@@@Z
pub unsafe fn RetrieveKMTHandle(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x42d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_EnumAdapters@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_EnumAdapters_CETWEvent_IDXGIFactory_EnumAdapters(this: *mut CETWEvent_IDXGIFactory_EnumAdapters) -> () {
    let address = crate::resolve(0x4394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_EnumAdapters) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CMTUseCountedObject@VCDXGISwapChain@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x43c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoHRGN@@QEAA@XZ
pub unsafe fn AutoHRGN_AutoHRGN(this: *mut AutoHRGN) -> () {
    let address = crate::resolve(0x4570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_Release(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x4590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_Release(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x4590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@QEAA@PEAXPEAVCDXGIOutput@@P6AX10@Z@Z
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_CDXGIIUnknownNotifier_void__class_CDXGIOutput(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ForgetThisPrimary@CDXGIOutput@@SAXPEAV1@PEAX@Z
pub unsafe fn CDXGIOutput_ForgetThisPrimary(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIAdapter_CheckInterfaceSupport@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIAdapter_CheckInterfaceSupport_CETWEvent_IDXGIAdapter_CheckInterfaceSupport(this: *mut CETWEvent_IDXGIAdapter_CheckInterfaceSupport) -> () {
    let address = crate::resolve(0x4744);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIAdapter_CheckInterfaceSupport) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetBuffer@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetBuffer_CETWEvent_IDXGISwapChain_GetBuffer(this: *mut CETWEvent_IDXGISwapChain_GetBuffer) -> () {
    let address = crate::resolve(0x4778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_MakeWindowAssociation@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_MakeWindowAssociation_CETWEvent_IDXGIFactory_MakeWindowAssociation(this: *mut CETWEvent_IDXGIFactory_MakeWindowAssociation) -> () {
    let address = crate::resolve(0x4920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_MakeWindowAssociation) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x4970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CMTUseCountedObject@VCDXGISwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CMTUseCountedObject_class_CDXGISwapChain__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x4970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CMTUseCountedObject@VCDXGISwapPool@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CMTUseCountedObject_class_CDXGISwapPool__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x4970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoesProcessHaveAnyAdapterBlockList@@YAHXZ
pub unsafe fn DoesProcessHaveAnyAdapterBlockList() -> i32 {
    let address = crate::resolve(0x4acc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_ResizeBuffers@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeBuffers_CETWEvent_IDXGISwapChain_ResizeBuffers(this: *mut CETWEvent_IDXGISwapChain_ResizeBuffers) -> () {
    let address = crate::resolve(0x4b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_ResizeBuffers) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CompositionEnabled@@YA_NXZ
pub unsafe fn CompositionEnabled() -> bool {
    let address = crate::resolve(0x4b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?isfinitematrix@@YA_NAEBUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn isfinitematrix(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4bbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CMTUseCountedObject@VCDXGISwapChain@@@@SAXPEAV1@@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CMTUseCountedObject@VCDXGISwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CMTUseCountedObject_class_CDXGISwapChain__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x4c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoUnbindFromDWM@@QEAA@XZ
pub unsafe fn AutoUnbindFromDWM_AutoUnbindFromDWM(this: *mut AutoUnbindFromDWM) -> () {
    let address = crate::resolve(0x4d28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoUnbindFromDWM) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConfigValueFromBuffer@@YAIPEBXK@Z
pub unsafe fn GetConfigValueFromBuffer(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x4d88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CLockedDLLWatchdogThread@@QEAA@XZ
pub unsafe fn CLockedDLLWatchdogThread_CLockedDLLWatchdogThread() -> () {
    let address = crate::resolve(0x4db4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain3@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain3_SetPrivateDataHelper(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain3, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x4e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain3, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ValidModeDesc@@YA_NPEAUDXGI_MODE_DESC1@@PEAUIDXGIDeviceInternal3@@PEBDPEAUIDXGIFactory@@@Z
pub unsafe fn ValidModeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x5010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CClosestMMHelper@@QEAA@AEBUDXGI_MODE_DESC1@@AEBVCDXGIModeDesc@@@Z
pub unsafe fn CClosestMMHelper_CClosestMMHelper(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x50b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$00@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x51b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_0(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x51c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$00@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_1(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x51d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$01@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_2(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x51e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$02@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_3(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x51f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$03@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_4(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x5200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIModeDesc@@QEAA@AEBUDXGI_MODE_DESC1@@@Z
pub unsafe fn CDXGIModeDesc_CDXGIModeDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??8CDXGIModeDesc@@QEBA_NAEBV0@@Z
pub unsafe fn CDXGIModeDesc_operator(this: *const CDXGIModeDesc, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x5270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIModeDesc, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIModeDesc@@QEAA@AEBU_devicemodeW@@@Z
pub unsafe fn CDXGIModeDesc_CDXGIModeDesc_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x52cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?NotifyAll@NotificationRegistry@@QEBAXXZ
pub unsafe fn NotificationRegistry_NotifyAll(this: *const NotificationRegistry) -> () {
    let address = crate::resolve(0x55e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertNotificationRecord@NotificationRegistry@@AEAAJPEAUNotificationRecord@1@_N@Z
pub unsafe fn NotificationRegistry_InsertNotificationRecord(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x561c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Unregister@NotificationRegistry@@QEAAJK@Z
pub unsafe fn NotificationRegistry_Unregister(this: *mut NotificationRegistry, p0: u32) -> i32 {
    let address = crate::resolve(0x56c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterEvent@NotificationRegistry@@QEAAJPEAX_NPEAK@Z
pub unsafe fn NotificationRegistry_RegisterEvent(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: bool, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Notify@NotificationRecord@NotificationRegistry@@QEBA_NXZ
pub unsafe fn NotificationRegistry_NotificationRecord_Notify(this: *const NotificationRegistry_NotificationRecord) -> bool {
    let address = crate::resolve(0x5748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry_NotificationRecord) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CLockedDLLGlobals@@QEAA@XZ
pub unsafe fn CLockedDLLGlobals_CLockedDLLGlobals() -> () {
    let address = crate::resolve(0x577c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?Unlock@?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComCritSecLock_class_ATL__CComCriticalSection_Unlock(this: *mut ATL_CComCritSecLock_class_ATL__CComCriticalSection) -> () {
    let address = crate::resolve(0x57a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComCritSecLock_class_ATL__CComCriticalSection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAA@AEAVCComCriticalSection@1@_N@Z
pub unsafe fn ATL_CComCritSecLock_class_ATL__CComCriticalSection_CComCritSecLock_class_ATL__CComCriticalSection(p0: *mut ::core::ffi::c_void, p1: bool) -> () {
    let address = crate::resolve(0x57c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRemoteDevice@@YAHXZ
pub unsafe fn IsRemoteDevice() -> i32 {
    let address = crate::resolve(0x57f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl@@YAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl2@@YAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl2(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DeInit@StereoModuleData@@QEAAXXZ
pub unsafe fn StereoModuleData_DeInit(this: *mut StereoModuleData) -> () {
    let address = crate::resolve(0x61c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EvalAvailability@StereoModuleData@@QEAAXXZ
pub unsafe fn StereoModuleData_EvalAvailability(this: *mut StereoModuleData) -> () {
    let address = crate::resolve(0x6224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@StereoModuleData@@QEAAXPEA_N0@Z
pub unsafe fn StereoModuleData_Init(this: *mut StereoModuleData, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x63dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl1@@YAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIOutput@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_Release(this: *mut ATL_CComObject_class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x66c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIOutput@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CComObject_class_CDXGIOutput(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_QueryInterface(this: *mut ATL_CComObject_class_CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIOutput@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CComObject_class_CDXGIOutput_2(this: *mut ATL_CComObject_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x6898);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRemoteOutput@CDXGIOutput@@QEAA_NXZ
pub unsafe fn CDXGIOutput_IsRemoteOutput(this: *mut CDXGIOutput) -> bool {
    let address = crate::resolve(0x6f08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDisplaySurfaceInternal@CDXGIOutput@@QEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutput_SetDisplaySurfaceInternal(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHMonitor@CDXGIOutput@@QEAAPEAUHMONITOR__@@XZ
pub unsafe fn CDXGIOutput_GetHMonitor(this: *mut CDXGIOutput) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeImpl@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@K@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x7748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeValidate@CDXGIOutput@@QEAAXPEBXPEAX@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeValidate(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7948);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?StereoModesPresent@CDXGIOutput@@QEAA_NXZ
pub unsafe fn CDXGIOutput_StereoModesPresent(this: *mut CDXGIOutput) -> bool {
    let address = crate::resolve(0x79d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktop@CDXGIOutput@@QEAAXAEAVCDXGIModeDesc@@K@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x7fc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktopWithKernel@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktopWithKernel(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x80c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeRef@CDXGIOutput@@QEAAXAEBUSOutputDesc@@PEAVCDXGIAdapter@@@Z
pub unsafe fn CDXGIOutput_TakeRef(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x81d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIOutput@@QEAAXXZ
pub unsafe fn CDXGIOutput_FinalRelease(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x82fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIOutput_GetParent(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z
pub unsafe fn CDXGIOutput_GetDesc(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WaitForVBlank@CDXGIOutput@@UEAAJXZ
pub unsafe fn CDXGIOutput_WaitForVBlank(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x8520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?HasDDAClient@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_HasDDAClient(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x85d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z
pub unsafe fn CDXGIOutput_GetDesc_2(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x86b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeFromDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSyncRefreshCountWaitTarget@CDXGIOutput@@UEAAJI@Z
pub unsafe fn CDXGIOutput_SetSyncRefreshCountWaitTarget(this: *mut CDXGIOutput, p0: u32) -> i32 {
    let address = crate::resolve(0x89e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_IsIndependentFlipSupported(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x8a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterHandle@CDXGIOutput@@QEAAIXZ
pub unsafe fn CDXGIOutput_GetAdapterHandle(this: *mut CDXGIOutput) -> u32 {
    let address = crate::resolve(0x8b1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDescImpl@CDXGIOutputBase@@KAJAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC@@@Z
pub unsafe fn CDXGIOutputBase_GetDescImpl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x95e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Cached_WinSqmIsOptedIn@@YAHXZ
pub unsafe fn Cached_WinSqmIsOptedIn() -> i32 {
    let address = crate::resolve(0x99d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsModernApp@@YAHXZ
pub unsafe fn IsModernApp() -> i32 {
    let address = crate::resolve(0x9a1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryImpl@@YAJIPEAPEAUIDXGIFactory1@@@Z
pub unsafe fn CreateDXGIFactoryImpl(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIAdapter@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9b2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIFactory@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9bd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Lock@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_Lock(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x9c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unlock@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_Unlock(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x9cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlInternalQueryInterface@ATL@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@1@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_AtlInternalQueryInterface(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_UCReleaseUse(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x9ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CMTUseCountedObject@VCDXGISwapChain@@@@QEAA@PEAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_CMTUseCountedObject_class_CDXGISwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_vector_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xa060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_scalar_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xa060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_QueryInterface(this: *mut CMTUseCountedObject_class_CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_Release(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0xa0c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_AddRef(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0xa1e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_CMTUseCountedObject_class_CDXGISwapChain_2(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> () {
    let address = crate::resolve(0xa218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoHMODULE@@QEAA@XZ
pub unsafe fn AutoHMODULE_AutoHMODULE(this: *mut AutoHMODULE) -> () {
    let address = crate::resolve(0xa354);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHMODULE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_Release(this: *mut ATL_CComObject_class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0xa380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIFactory@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CComObject_class_CDXGIFactory(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xa440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIFactory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIFactory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xa530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIFactory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIFactory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xa530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_QueryInterface(this: *mut ATL_CComObject_class_CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIFactory@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CComObject_class_CDXGIFactory_2(this: *mut ATL_CComObject_class_CDXGIFactory) -> () {
    let address = crate::resolve(0xa588);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z
pub unsafe fn InlineIsEqualGUID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa704);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_SetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0xa93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xaaf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPrivateData@@QEAA@XZ
pub unsafe fn CPrivateData_CPrivateData(this: *mut CPrivateData) -> () {
    let address = crate::resolve(0xaba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPrivateData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Set@CPrivateData@@IEAAXPEBXII@Z
pub unsafe fn CPrivateData_Set(this: *mut CPrivateData, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0xabec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPrivateData, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CPrivateData@@QEAA@AEBV0@@Z
pub unsafe fn CPrivateData_CPrivateData_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xac74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Retrieve@CPrivateData@@QEBAXPEAX@Z
pub unsafe fn CPrivateData_Retrieve(this: *const CPrivateData, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xacbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CPrivateData, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?AdapterSupportsMaximizedWindowedModeForGameDVR@@YA_NIP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z@Z
pub unsafe fn AdapterSupportsMaximizedWindowedModeForGameDVR(p0: u32, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0xad18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?NumOutputs@CDXGIAdapter@@QEAAII@Z
pub unsafe fn CDXGIAdapter_NumOutputs(this: *mut CDXGIAdapter, p0: u32) -> u32 {
    let address = crate::resolve(0xadcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIAdapter@@QEAA@XZ
pub unsafe fn CDXGIAdapter_CDXGIAdapter(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0xae68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z
pub unsafe fn CDXGIAdapter_CloseKernelHandle(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xaef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenKernelHandle@CDXGIAdapter@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGIAdapter_OpenKernelHandle(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xaf50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckInterfaceSupport@CDXGIAdapter@@UEAAJAEBU_GUID@@PEAT_LARGE_INTEGER@@@Z
pub unsafe fn CDXGIAdapter_CheckInterfaceSupport(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetOrdinalAndTakeRef@CDXGIAdapter@@QEAAXIPEAVCDXGIFactory@@PEAUHINSTANCE__@@@Z
pub unsafe fn CDXGIAdapter_SetOrdinalAndTakeRef(this: *mut CDXGIAdapter, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xb2d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenAdapter@CDXGIAdapter@@IEAAXXZ
pub unsafe fn CDXGIAdapter_OpenAdapter(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0xb50c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z
pub unsafe fn CDXGIAdapter_GetDesc2(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC1@@@Z
pub unsafe fn CDXGIAdapter_GetDesc1(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb7a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveOutput@CDXGIAdapter@@QEAAXPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_RemoveOutput(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xb834);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputsImpl@CDXGIAdapter@@IEAAJIIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputsImpl(this: *mut CDXGIAdapter, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb95c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputs@CDXGIAdapter@@UEAAJIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputs(this: *mut CDXGIAdapter, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xbb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LoadThunks@CDXGIBaseAdapter@@IEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_LoadThunks(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0xbc1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z
pub unsafe fn CDXGIBaseAdapter_GetAdapterCapabilities(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xc060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z
pub unsafe fn CDXGIBaseAdapter_SetAdapterCapabilities(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xc0d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalGetAdapterDesc@CDXGIBaseAdapter@@QEAAAEBUSAdapterDesc@@XZ
pub unsafe fn CDXGIBaseAdapter_InternalGetAdapterDesc(this: *mut CDXGIBaseAdapter) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xd2e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_IsWARP(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0xd330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIBaseAdapter_GetParent(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIBaseAdapter@@QEAAXXZ
pub unsafe fn CDXGIBaseAdapter_FinalRelease(this: *mut CDXGIBaseAdapter) -> () {
    let address = crate::resolve(0xd45c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIBaseAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC@@@Z
pub unsafe fn CDXGIBaseAdapter_GetDesc(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIBaseAdapter@@QEAA@XZ
pub unsafe fn CDXGIBaseAdapter_CDXGIBaseAdapter(this: *mut CDXGIBaseAdapter) -> () {
    let address = crate::resolve(0xd634);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIBaseAdapter@@QEAA@XZ
pub unsafe fn CDXGIBaseAdapter_CDXGIBaseAdapter_2() -> () {
    let address = crate::resolve(0xd6ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMultiSession0@@YAHXZ
pub unsafe fn IsMultiSession0() -> i32 {
    let address = crate::resolve(0xd774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@CLockedFactoryChild@@UEAAXXZ
pub unsafe fn CLockedFactoryChild_TakeLock(this: *mut CLockedFactoryChild) -> () {
    let address = crate::resolve(0xd7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedFactoryChild) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@CLockedFactoryChild@@UEAAXXZ
pub unsafe fn CLockedFactoryChild_ReleaseLock(this: *mut CLockedFactoryChild) -> () {
    let address = crate::resolve(0xd7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedFactoryChild) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SOutputDesc@@QEAA@IPEBG_N1@Z
pub unsafe fn SOutputDesc_SOutputDesc(p0: u32, p1: *mut ::core::ffi::c_void, p2: bool, p3: bool) -> () {
    let address = crate::resolve(0xd870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, bool, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterAndSourceInfo@@YAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z
pub unsafe fn GetAdapterAndSourceInfo(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xe000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4SAdapterDesc@@QEAAAEAU0@AEBU0@@Z
pub unsafe fn SAdapterDesc_operator(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xe0c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@AEBU0@@Z
pub unsafe fn SAdapterDesc_SAdapterDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSoftware@SAdapterDesc@@QEBA_NXZ
pub unsafe fn SAdapterDesc_IsSoftware(this: *const SAdapterDesc) -> bool {
    let address = crate::resolve(0xe54c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SAdapterDesc) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FillInDesc@SAdapterDesc@@QEAAXAEBU_DISPLAYCONFIG_GET_DISPLAY_INFO@@AEBU_D3DKMT_ADAPTERINFO@@P6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z@Z
pub unsafe fn SAdapterDesc_FillInDesc(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SAdapterDesc@@QEAA@XZ
pub unsafe fn SAdapterDesc_SAdapterDesc_2(this: *mut SAdapterDesc) -> () {
    let address = crate::resolve(0xe8d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@XZ
pub unsafe fn SAdapterDesc_SAdapterDesc_3() -> () {
    let address = crate::resolve(0xe904);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIThrowFailure@@YAXJ@Z
pub unsafe fn DXGIThrowFailure(p0: i32) -> () {
    let address = crate::resolve(0xe97c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?NTStatusToHResult@CUMDAdapter@@SAJJ@Z
pub unsafe fn CUMDAdapter_NTStatusToHResult(p0: i32) -> i32 {
    let address = crate::resolve(0xe9bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_TakeLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0xf070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_ReleaseLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0xf0c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_TakeLock(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xf0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsStereoEnabled@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsStereoEnabled(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0xf100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_ReleaseLock(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xf150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIFactory@@QEAA@XZ
pub unsafe fn CDXGIFactory_CDXGIFactory(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xf164);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWindowAssociation@CDXGIFactory@@UEAAJPEAUHWND__@@I@Z
pub unsafe fn CDXGIFactory_MakeWindowAssociation(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0xf2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForComposition@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForComposition(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xf4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_CreateSwapChainImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xf620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainValidate@CDXGIFactory@@IEAAXPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@_NPEAPEAX@Z
pub unsafe fn CDXGIFactory_CreateSwapChainValidate(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xf9f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?ValidateSwapChainSource@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUSWAP_CHAIN_CREATION_SOURCE@@@Z
pub unsafe fn CDXGIFactory_ValidateSwapChainSource(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xfe70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustEnumForHybrid@CDXGIFactory@@AEAAXXZ
pub unsafe fn CDXGIFactory_AdjustEnumForHybrid(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x100a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SampleAdapters@CDXGIFactory@@IEAAJXZ
pub unsafe fn CDXGIFactory_SampleAdapters(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x101d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SampleAdaptersWorker@CDXGIFactory@@AEAAJP6AJPEBU_D3DKMT_CLOSEADAPTER@@@ZP6AJPEBU_D3DKMT_ENUMADAPTERS2@@@ZP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZPEAPEAX@Z
pub unsafe fn CDXGIFactory_SampleAdaptersWorker(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10344);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?ClearAdapters@CDXGIFactory@@AEAAXP6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z
pub unsafe fn CDXGIFactory_ClearAdapters(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Initialize@CDXGIFactory@@QEAAJI@Z
pub unsafe fn CDXGIFactory_Initialize(this: *mut CDXGIFactory, p0: u32) -> i32 {
    let address = crate::resolve(0x1080c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapters@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_EnumAdapters(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCurrent@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsCurrent(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x109f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_FinalRelease(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x10a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGIFactory@@QEAAJXZ
pub unsafe fn CDXGIFactory_FinalConstruct(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x10c84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveAdapter@CDXGIFactory@@QEAAXPEAVCDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_RemoveAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z
pub unsafe fn CDXGIFactory_EnumAdapters1(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertSwapChain@CDXGIFactory@@IEAAXPEAVCDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_InsertSwapChain(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x11068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIFactory@@QEAA@XZ
pub unsafe fn CDXGIFactory_CDXGIFactory_2() -> () {
    let address = crate::resolve(0x110e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_Release(this: *mut ATL_CComObject_class_CDXGIAdapter) -> u32 {
    let address = crate::resolve(0x11280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIAdapter@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_CComObject_class_CDXGIAdapter(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x11340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIAdapter@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x11420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIAdapter@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x11420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_QueryInterface(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIAdapter@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_CComObject_class_CDXGIAdapter_2(this: *mut ATL_CComObject_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x11478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsFullscreenDDAAllowed@CDXGISwapChain@@IEAA_NXZ
pub unsafe fn CDXGISwapChain_IsFullscreenDDAAllowed(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x11598);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_FinalRelease(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x11604);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyPrimarySurface@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyPrimarySurface(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x11884);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyFocusProxyWindow@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyFocusProxyWindow(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x118c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyBackBuffers@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyBackBuffers(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x1193c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnbindFromDwm@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_UnbindFromDwm(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x11a44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Present@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_Present(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x11b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetBuffer(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z
pub unsafe fn CDXGISwapChain_GetDesc(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z
pub unsafe fn CDXGISwapChain_GetLastPresentCount(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn CDXGISwapChain_SetMatrixTransform(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x121f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChain_PresentDWM(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: u32) -> i32 {
    let address = crate::resolve(0x12320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z
pub unsafe fn CDXGISwapChain_GetLogicalSurfaceHandle(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x125e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsDWM(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z
pub unsafe fn CDXGISwapChain_GetMultiplaneOverlayCaps(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChain_AcquireBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x12a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowedInternal@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsWindowedInternal(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x12b1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsYUVSwapChain@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsYUVSwapChain(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x12b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UseHybridCrossAdapterDirectFlip@CDXGISwapChain@@AEAA_NXZ
pub unsafe fn CDXGISwapChain_UseHybridCrossAdapterDirectFlip(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x12b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UseProxyFlip@CDXGISwapChain@@AEAA_NXZ
pub unsafe fn CDXGISwapChain_UseProxyFlip(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x12b88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ChildDeviceInternal@CDXGISwapChain@@QEAAPEAUIUnknown@@PEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_ChildDeviceInternal(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x12bf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSurfaceInternalExtended@CDXGISwapChain@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@_N@Z
pub unsafe fn CDXGISwapChain_CreateSurfaceInternalExtended(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: *mut ::core::ffi::c_void, p11: bool) -> i32 {
    let address = crate::resolve(0x12c6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateAdditionalBackBuffer@CDXGISwapChain@@IEAAXPEBI@Z
pub unsafe fn CDXGISwapChain_CreateAdditionalBackBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x12d44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDirectFlipAddRefedOutput@CDXGISwapChain@@IEAAPEAVCDXGIOutput@@H@Z
pub unsafe fn CDXGISwapChain_GetDirectFlipAddRefedOutput(this: *mut CDXGISwapChain, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x12eec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetBlitParameters@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_ResetBlitParameters(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x130e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioResizeBuffers@CDXGISwapChain@@IEAAJIPEBIPEBQEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_ScenarioResizeBuffers(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1315c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ComposePartialPresentation@CDXGISwapChain@@QEAAJAEAU_D3DKMT_DIRTYREGIONS@@KAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@@Z
pub unsafe fn CDXGISwapChain_ComposePartialPresentation(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipPresentToDWM@CDXGISwapChain@@IEAAJPEBUSPresentArgs@@IIAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@@Z
pub unsafe fn CDXGISwapChain_FlipPresentToDWM(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?RotateBackBufferIdentities@CDXGISwapChain@@QEAAJPEAUIDXGIResource@@PEBQEAU2@IK@Z
pub unsafe fn CDXGISwapChain_RotateBackBufferIdentities(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> i32 {
    let address = crate::resolve(0x14140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentImplCore@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@AEA_N44@Z
pub unsafe fn CDXGISwapChain_PresentImplCore(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x142a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWindowAssociation@CDXGISwapChain@@QEAAXI@Z
pub unsafe fn CDXGISwapChain_MakeWindowAssociation(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x15c74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMaximizedWindowedFullscreenEnabled@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsMaximizedWindowedFullscreenEnabled(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x15cbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CDXGISwapChain(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x15d34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_UCBreakCyclicReferences(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x15e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ
pub unsafe fn CDXGISwapChain_UCBreakCyclicReferences(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x15e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CDXGISwapPool@@UEAAXXZ
pub unsafe fn CDXGISwapPool_UCBreakCyclicReferences(this: *mut CDXGISwapPool) -> () {
    let address = crate::resolve(0x15e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGISwapChain@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CDXGISwapChain_CDXGISwapChain_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x15e88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z
pub unsafe fn CDXGISwapChain_FinalConstruct(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x163f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCompositionBinding@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsCompositionBinding(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x16f9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BindToDwm@CDXGISwapChain@@IEAAJXZ
pub unsafe fn CDXGISwapChain_BindToDwm(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x16fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxiesAndActivateFlip@CDXGISwapChain@@IEAAXPEBI_N1@Z
pub unsafe fn CDXGISwapChain_CreateProxiesAndActivateFlip(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool, p2: bool) -> () {
    let address = crate::resolve(0x174f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateBuffers@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBIPEBQEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_CreateBuffers(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x17688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InitDirectFlip@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_InitDirectFlip(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x17f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IHKAAAG@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270523___class_Valid_142213126___class_Valid_142213127___class_Valid__2005270518___class_Valid_142213121___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x18134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IHKAAAE@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid_142213124___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x18154);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAAEAAC@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x18174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x18198);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_CLazyModule() -> () {
    let address = crate::resolve(0x18238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?InsertSwapChain@CLazyModule@@QEAAJPEAVCDXGISwapChain@@@Z
pub unsafe fn CLazyModule_InsertSwapChain(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x18368);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_CLazyModule_2(this: *mut CLazyModule) -> () {
    let address = crate::resolve(0x18438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenAppRegKey@@YAPEAUHKEY__@@PEBD@Z
pub unsafe fn OpenAppRegKey(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18508);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindAppRegKey@@YA_NPEBDPEADPEA_KPEA_N0I@Z
pub unsafe fn FindAppRegKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32) -> bool {
    let address = crate::resolve(0x185c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetModuleInfo@@YA_NPEADPEA_K1@Z
pub unsafe fn GetModuleInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x186d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CModule@@QEAA@XZ
pub unsafe fn CModule_CModule() -> () {
    let address = crate::resolve(0x1883c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CModule@@UEAA@XZ
pub unsafe fn CModule_CModule_2(this: *mut CModule) -> () {
    let address = crate::resolve(0x18a14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertFactory@CModule@@QEAAXPEAVCDXGIFactory@@@Z
pub unsafe fn CModule_InsertFactory(this: *mut CModule, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x18ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MaximizedWindowedModeFullscreenEnabledForGameDVR@CModule@@QEBA_NPEAVCDXGIAdapter@@@Z
pub unsafe fn CModule_MaximizedWindowedModeFullscreenEnabledForGameDVR(this: *const CModule, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x18b6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CModule, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ
pub unsafe fn CModule_QueryMaximizedWindowedFullscreen(this: *mut CModule) -> () {
    let address = crate::resolve(0x18b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DllMainInt@CModule@@QEAAHPEAUHINSTANCE__@@KPEAX@Z
pub unsafe fn CModule_DllMainInt(this: *mut CModule, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x18c84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordJournal@CModule@@QEAAXIPEBD_N@Z
pub unsafe fn CModule_RecordJournal(this: *mut CModule, p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x19050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAppCompatString@@YAHPEA_KPEAD_N@Z
pub unsafe fn GetAppCompatString(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> i32 {
    let address = crate::resolve(0x19348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGITelemetryHelper@@QEAA@XZ
pub unsafe fn CDXGITelemetryHelper_CDXGITelemetryHelper() -> () {
    let address = crate::resolve(0x19840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?LogResizeBuffersFullscreenProxyModeEvent@CDXGITelemetryHelper@@QEAAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIResource@@@Z
pub unsafe fn CDXGITelemetryHelper_LogResizeBuffersFullscreenProxyModeEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x19894);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCompositionEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCompositionEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x198f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetStringFileInfo@@YAPEAGPEBEPEBUtagLANGANDCODEPAGE@@QEAG@Z
pub unsafe fn GetStringFileInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19c74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNumericFileVersion@@YAXPEBEPEAUtagFILEVERSION@@@Z
pub unsafe fn GetNumericFileVersion(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x19d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReadVersionInfoBlock@@YAXQEAGPEAPEAE@Z
pub unsafe fn ReadVersionInfoBlock(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x19e04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlWinModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlWinModule_CAtlWinModule() -> () {
    let address = crate::resolve(0x19e7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlWinModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlWinModule_CAtlWinModule_2(this: *mut ATL_CAtlWinModule) -> () {
    let address = crate::resolve(0x19ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlWinModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ExecuteObjectMain@CAtlComModule@ATL@@QEAAX_N@Z
pub unsafe fn ATL_CAtlComModule_ExecuteObjectMain(this: *mut ATL_CAtlComModule, p0: bool) -> () {
    let address = crate::resolve(0x19f54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlComModule, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlComModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlComModule_CAtlComModule() -> () {
    let address = crate::resolve(0x19f94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlComModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlComModule_CAtlComModule_2(this: *mut ATL_CAtlComModule) -> () {
    let address = crate::resolve(0x1a010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlComModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlBaseModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlBaseModule_CAtlBaseModule() -> () {
    let address = crate::resolve(0x1a078);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlBaseModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlBaseModule_CAtlBaseModule_2(this: *mut ATL_CAtlBaseModule) -> () {
    let address = crate::resolve(0x1a11c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlBaseModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory4@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4) -> () {
    let address = crate::resolve(0x1a158);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CComCriticalSection@ATL@@QEAAJXZ
pub unsafe fn ATL_CComCriticalSection_Init(this: *mut ATL_CComCriticalSection) -> i32 {
    let address = crate::resolve(0x1a190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComCriticalSection) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TestIndirectRecreatePeriod@@YAKXZ
pub unsafe fn TestIndirectRecreatePeriod() -> u32 {
    let address = crate::resolve(0x1a21c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?MaximizedWindowedFullscreenGame@@YA_NXZ
pub unsafe fn MaximizedWindowedFullscreenGame() -> bool {
    let address = crate::resolve(0x1a2ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GameConfigStore@@QEAA@XZ
pub unsafe fn GameConfigStore_GameConfigStore(this: *mut GameConfigStore) -> () {
    let address = crate::resolve(0x1a330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GameConfigStore) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GameConfigStore@@QEAA@XZ
pub unsafe fn GameConfigStore_GameConfigStore_2() -> () {
    let address = crate::resolve(0x1a388);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryMaximizedWindowedModeFromGameConfigStore@@YA_NPEAUIGameConfigStore@ExecutionModel@@@Z
pub unsafe fn QueryMaximizedWindowedModeFromGameConfigStore(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1a4f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyMutex@CDXGIMutexInSeparateThread@@QEAAXXZ
pub unsafe fn CDXGIMutexInSeparateThread_DestroyMutex(this: *mut CDXGIMutexInSeparateThread) -> () {
    let address = crate::resolve(0x1a5b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1NotificationRegistry@@QEAA@XZ
pub unsafe fn NotificationRegistry_NotificationRegistry(this: *mut NotificationRegistry) -> () {
    let address = crate::resolve(0x1a68c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1StereoFactoryData@@QEAA@XZ
pub unsafe fn StereoFactoryData_StereoFactoryData(this: *mut StereoFactoryData) -> () {
    let address = crate::resolve(0x1a68c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoFactoryData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAHAAAF@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2147024891___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x1a6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveAll@?$CSimpleArray@GV?$CSimpleArrayEqualHelper@G@ATL@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short_RemoveAll(this: *mut ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short) -> () {
    let address = crate::resolve(0x1a6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CheckDirectFlipSupportOnSpecifiedDevice@@YA_NPEAUIDXGIDeviceInternal3@@@Z
pub unsafe fn CheckDirectFlipSupportOnSpecifiedDevice(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1a72c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADEC@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741790___class_Valid__1071774972___class_Valid__1071774910___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x1a78c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@QEAA@PEAVCDXGISwapChain@@PEAVCDXGIFactory@@P6AX10@Z@Z
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1a7b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapChainDeath@CDXGIFactory@@KAXPEAV1@PEAVCDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_SwapChainDeath(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1a820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@VNoOp@@V2@V2@V2@V2@V2@V2@V2@V2@V2@V2@V2@V2@V2@V2@V2@V2@V2@V2@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x1a958);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x1a98c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1a98c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseOwnershipImpl@CDXGIOutput@@QEAAX_N@Z
pub unsafe fn CDXGIOutput_ReleaseOwnershipImpl(this: *mut CDXGIOutput, p0: bool) -> () {
    let address = crate::resolve(0x1aa70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_ReleaseOwnership@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_ReleaseOwnership_CETWEvent_IDXGIOutput_ReleaseOwnership(this: *mut CETWEvent_IDXGIOutput_ReleaseOwnership) -> () {
    let address = crate::resolve(0x1ac80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_ReleaseOwnership) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_com_error@@QEAA@JPEAUIErrorInfo@@_N@Z
pub unsafe fn com_error_com_error(p0: i32, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x1ac90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1_com_error@@UEAA@XZ
pub unsafe fn com_error_com_error_2(this: *mut com_error) -> () {
    let address = crate::resolve(0x1acb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterOcclusionStatus@CDXGIFactory@@UEAAXK@Z
pub unsafe fn CDXGIFactory_UnregisterOcclusionStatus(this: *mut CDXGIFactory, p0: u32) -> () {
    let address = crate::resolve(0x1ad10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@OcclusionModuleData@@QEAAXXZ
pub unsafe fn OcclusionModuleData_Init(this: *mut OcclusionModuleData) -> () {
    let address = crate::resolve(0x1ad74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OcclusionModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1ae04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainDWMEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChainDWM@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainDWMEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x1ae28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChainDWM@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x1aefc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DescToDesc1@CDXGISwapChain@@SAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z
pub unsafe fn CDXGISwapChain_DescToDesc1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1afd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterOcclusionStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIFactory_RegisterOcclusionStatusEvent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChain(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDWM(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b1a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputs2(this: *mut CDXGIAdapter, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IIHKAACC@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@USAPIETWHelper@?1??EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x1b458);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IIHKAACC@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@USAPIETWHelper@?1??EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1b484);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270526___class_Valid__2005270494___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGIAdapter__EnumOutputs2_unsigned_int__unsigned_int__struct_IDXGIOutput_________2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1b484);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepUser@CPrepWin32Sentinel@CDXGISwapChain@@AEAAJAEBUDXGI_OUTPUT_DESC@@PEBVCDXGIModeDesc@@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_PrepUser(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepWin32AndReturnAddRefedOutput@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_NPEAPEAV3@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_PrepWin32AndReturnAddRefedOutput(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: bool, p6: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1b540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPrepWin32Sentinel@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_CPrepWin32Sentinel(this: *mut CDXGISwapChain_CPrepWin32Sentinel) -> () {
    let address = crate::resolve(0x1b734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CPrepWin32Sentinel@CDXGISwapChain@@QEAA@PEAV1@PEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_N@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_CPrepWin32Sentinel_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: bool) -> () {
    let address = crate::resolve(0x1b770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeDwm@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeDwm(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGIOutput_GetVBlankEvent(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ApplyHighDPIAwareShim@@YAXPEAUHMONITOR__@@@Z
pub unsafe fn ApplyHighDPIAwareShim(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1b8e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetResourceParent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetContainingOutput(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b9c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z
pub unsafe fn CDXGISwapChain_GetHardwareProtection(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ba70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateFullscreenObjects@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIPEBI@Z
pub unsafe fn CDXGISwapChain_CreateFullscreenObjects(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ba94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDriverCompatiblePrimary@CDXGISwapChain@@IEAAPEAUIDXGIResource@@PEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@PEBI@Z
pub unsafe fn CDXGISwapChain_CreateDriverCompatiblePrimary(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1bdc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseHybridFSSurfaces@CDXGISwapChain@@AEAAXXZ
pub unsafe fn CDXGISwapChain_ReleaseHybridFSSurfaces(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x1c0b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ChooseAndAddRefTargetOutput@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEAPEAV2@@Z
pub unsafe fn CDXGISwapChain_ChooseAndAddRefTargetOutput(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1c188);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeWindow@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@J@Z
pub unsafe fn CDXGISwapChain_ResizeWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x1c1e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioEnterOrLeaveFullscreen@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@_N@Z
pub unsafe fn CDXGISwapChain_ScenarioEnterOrLeaveFullscreen(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x1c24c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingOutputImpl@CDXGISwapChain@@QEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetContainingOutputImpl(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1c690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_SetFullscreenState(this: *mut CDXGISwapChain, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1c750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetFullscreenState(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ca10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenStateNonInvasive@CDXGISwapChain@@QEAAXPEAH@Z
pub unsafe fn CDXGISwapChain_GetFullscreenStateNonInvasive(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1cafc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1cb24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrimarySurfacePrivateData@@YAXPEAUIDXGIResource@@IAEBVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn SetPrimarySurfacePrivateData(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1cb48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildBackBufferPrimaryDescs@CDXGISwapChain@@KAXPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBUDXGI_MODE_DESC1@@IAEAVCDDI_PRIMARY_DESC@@3@Z
pub unsafe fn CDXGISwapChain_BuildBackBufferPrimaryDescs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1cbcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?flip_compatible@CDDI_PRIMARY_DESC@@QEBA_NAEBV1@@Z
pub unsafe fn CDDI_PRIMARY_DESC_flip_compatible(this: *const CDDI_PRIMARY_DESC, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1cd14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDDI_PRIMARY_DESC, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??8@YA_NAEBUDXGI_DDI_MODE_DESC@@0@Z
pub unsafe fn operator(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1cd54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetContainingOutput@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetContainingOutput_CETWEvent_IDXGISwapChain_GetContainingOutput(this: *mut CETWEvent_IDXGISwapChain_GetContainingOutput) -> () {
    let address = crate::resolve(0x1cdb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetContainingOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCreateFullscreenSentinel@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CCreateFullscreenSentinel_CCreateFullscreenSentinel(this: *mut CDXGISwapChain_CCreateFullscreenSentinel) -> () {
    let address = crate::resolve(0x1cdec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CCreateFullscreenSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_SetFullscreenState@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_SetFullscreenState_CETWEvent_IDXGISwapChain_SetFullscreenState(this: *mut CETWEvent_IDXGISwapChain_SetFullscreenState) -> () {
    let address = crate::resolve(0x1ce1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_SetFullscreenState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x1ce50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BlitOcclusionWarn@CLazyModule@@QEAAXPEAVCDXGIFactory@@@Z
pub unsafe fn CLazyModule_BlitOcclusionWarn(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ce74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1dc50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1dc50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?what@exception@@UEBAPEBDXZ
pub unsafe fn exception_what(this: *const exception) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const exception) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1exception@@UEAA@XZ
pub unsafe fn exception_exception(this: *mut exception) -> () {
    let address = crate::resolve(0x1dcbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut exception) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0exception@@QEAA@AEBV0@@Z
pub unsafe fn exception_exception_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1dcc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0exception@@QEAA@AEBQEBD@Z
pub unsafe fn exception_exception_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1dfd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z
pub unsafe fn CDXGIOutputDuplication_GetDesc(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1f1b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_GetDevice(this: *mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4_GetDevice(this: *mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z
pub unsafe fn CDXGIBaseAdapter_RetireUsage(this: *mut CDXGIBaseAdapter, p0: u32) -> () {
    let address = crate::resolve(0x1f240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CSourceBits@@UEAA@XZ
pub unsafe fn CSourceBits_CSourceBits(this: *mut CSourceBits) -> () {
    let address = crate::resolve(0x1f248);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CSourceBitsDIBSection_GetDesc(this: *mut CSourceBitsDIBSection, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1f260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CSourceBitsDIBSection_Map(this: *mut CSourceBitsDIBSection, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1f270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLockCount@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_GetLockCount(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x1f2b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_AddRef(this: *mut ATL_CComObject_class_CDXGIAdapter) -> u32 {
    let address = crate::resolve(0x1f2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_AddRef(this: *mut ATL_CComObject_class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x1f2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_AddRef(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 {
    let address = crate::resolve(0x1f2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_AddRef(this: *mut ATL_CComObject_class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x1f2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_AddRef(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 {
    let address = crate::resolve(0x1f2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$TComObject@VCD3D12Device@@@@UEAAKXZ
pub unsafe fn TComObject_class_CD3D12Device_AddRef(this: *mut TComObject_class_CD3D12Device) -> u32 {
    let address = crate::resolve(0x1f2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_AddRef(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x1f390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_AddRef(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x1f390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z
pub unsafe fn CD3D12Device_CheckMultiplaneOverlaySupport(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCreationFlags@CDXGIFactory@@UEAAIXZ
pub unsafe fn CDXGIFactory_GetCreationFlags(this: *mut CDXGIFactory) -> u32 {
    let address = crate::resolve(0x1f4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z
pub unsafe fn CD3D12Device_GetHardwareProtectionCaps(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1f4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetParent(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_GetParent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIFactory_GetVidPnSourceId(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x1f570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??_FAutoHRGN@@QEAAXXZ
pub unsafe fn AutoHRGN_default_constructor_closure(this: *mut AutoHRGN) -> () {
    let address = crate::resolve(0x1f890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetPrivateFrameDuration(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x1f8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCompositionSurface@CSwapBuffer@@UEAAPEAXXZ
pub unsafe fn CSwapBuffer_GetCompositionSurface(this: *mut CSwapBuffer) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1f910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSwapBuffer) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGISwapPool@@UEAAXPEAUDXGI_SWAP_POOL_DESC@@@Z
pub unsafe fn CDXGISwapPool_GetDesc(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1f920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CSwapBuffer@@UEAAXPEAUDXGI_SWAP_BUFFER_DESC@@@Z
pub unsafe fn CSwapBuffer_GetDesc(this: *mut CSwapBuffer, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1f930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSwapBuffer, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CSwapBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CSwapBuffer_QueryInterface(this: *mut CSwapBuffer, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSwapBuffer, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCAddUse(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x1fa10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_UCAddUse(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x1fa10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_UCAddUse(this: *mut CMTUseCountedObject_class_CDXGISwapPool) -> u32 {
    let address = crate::resolve(0x1fa10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ScopeExit@V<lambda_48283c0c6b61cc7a0f157533709862e0>@@@@QEAA@XZ
pub unsafe fn ScopeExit_class__lambda_48283c0c6b61cc7a0f157533709862e0_ScopeExit_class__lambda_48283c0c6b61cc7a0f157533709862e0(this: *mut ScopeExit_class__lambda_48283c0c6b61cc7a0f157533709862e0) -> () {
    let address = crate::resolve(0x1fa20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ScopeExit_class__lambda_48283c0c6b61cc7a0f157533709862e0) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEvictionPriority@CD3D12Resource@@UEAAJPEAI@Z
pub unsafe fn CD3D12Resource_GetEvictionPriority(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUsage@CD3D12Resource@@UEAAJPEAI@Z
pub unsafe fn CD3D12Resource_GetUsage(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_UCAddUse(this: *mut CUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x1fb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ
pub unsafe fn CDXGILightweightDevice_GetKernelContextHandle(this: *mut CDXGILightweightDevice) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1fba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPreviousBackBufferInitialized@CDXGISwapChain@@IEAAXI@Z
pub unsafe fn CDXGISwapChain_SetPreviousBackBufferInitialized(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x32334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeviceInternalPresent@CDXGISwapChain@@IEAAJPEBUDXGI_PRESENTSURFACE@@PEBQEAUIDXGIResource@@IPEAU3@PEAXII@Z
pub unsafe fn CDXGISwapChain_DeviceInternalPresent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x32364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?TransitionBackBuffer0ForProtection@CDXGISwapChain@@QEAAJXZ
pub unsafe fn CDXGISwapChain_TransitionBackBuffer0ForProtection(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x32454);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertInvalidPresentCountToZero@CDXGISwapChain@@IEBAII@Z
pub unsafe fn CDXGISwapChain_ConvertInvalidPresentCountToZero(this: *const CDXGISwapChain, p0: u32) -> u32 {
    let address = crate::resolve(0x32638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFlipRedirected@CDXGISwapChain@@QEAAX_N@Z
pub unsafe fn CDXGISwapChain_SetFlipRedirected(this: *mut CDXGISwapChain, p0: bool) -> () {
    let address = crate::resolve(0x32664);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_SetPrivateDataInterface(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x326c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentImpl@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_PresentImpl(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x326ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_UCEstablishCyclicReferences(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x32900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ
pub unsafe fn CDXGISwapChain_UCEstablishCyclicReferences(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x32900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CDXGISwapPool@@UEAAXXZ
pub unsafe fn CDXGISwapPool_UCEstablishCyclicReferences(this: *mut CDXGISwapPool) -> () {
    let address = crate::resolve(0x32900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain_CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x32938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain3@@@@QEAA@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain3_CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain3(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain3) -> () {
    let address = crate::resolve(0x32938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapPool@@@@QEAA@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapPool_CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapPool(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapPool) -> () {
    let address = crate::resolve(0x32938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapPool) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckExclusiveOwnership@CDXGIOutput@@QEAAJXZ
pub unsafe fn CDXGIOutput_CheckExclusiveOwnership(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x32958);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPowerState@CDXGIOutput@@QEAAJXZ
pub unsafe fn CDXGIOutput_CheckPowerState(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x329f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWMImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsDWMImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x32a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsDWM(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x32b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIOutput@@QEAA@XZ
pub unsafe fn CDXGIOutput_CDXGIOutput(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x32cf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDesktopAccessible@CDXGIAdapter@@QEBAHI@Z
pub unsafe fn CDXGIAdapter_IsDesktopAccessible(this: *const CDXGIAdapter, p0: u32) -> i32 {
    let address = crate::resolve(0x32d18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIAdapter, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@QEAA@XZ
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3) -> () {
    let address = crate::resolve(0x32d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UICompositionTargetHostPartner@Composition@UI@Windows@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner(this: *mut ATL_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D11Device@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11Device_CComPtr_struct_ID3D11Device(this: *mut ATL_CComPtr_struct_ID3D11Device) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D11Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D11PartnerDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11PartnerDevice_CComPtr_struct_ID3D11PartnerDevice(this: *mut ATL_CComPtr_struct_ID3D11PartnerDevice) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D11PartnerDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandAllocator@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandAllocator_CComPtr_struct_ID3D12CommandAllocator_2(this: *mut ATL_CComPtr_struct_ID3D12CommandAllocator) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandAllocator) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandQueueInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueueInternal_CComPtr_struct_ID3D12CommandQueueInternal(this: *mut ATL_CComPtr_struct_ID3D12CommandQueueInternal) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandQueueInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Device@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Device_CComPtr_struct_ID3D12Device(this: *mut ATL_CComPtr_struct_ID3D12Device) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12DeviceTest@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12DeviceTest_CComPtr_struct_ID3D12DeviceTest(this: *mut ATL_CComPtr_struct_ID3D12DeviceTest) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12DeviceTest) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Fence@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Fence_CComPtr_struct_ID3D12Fence(this: *mut ATL_CComPtr_struct_ID3D12Fence) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Fence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12LayeredDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12LayeredDevice_CComPtr_struct_ID3D12LayeredDevice(this: *mut ATL_CComPtr_struct_ID3D12LayeredDevice) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12LayeredDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Object@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Object_CComPtr_struct_ID3D12Object(this: *mut ATL_CComPtr_struct_ID3D12Object) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Object) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionDevice_CComPtr_struct_IDCompositionDevice(this: *mut ATL_CComPtr_struct_IDCompositionDevice) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionTarget@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionTarget_CComPtr_struct_IDCompositionTarget(this: *mut ATL_CComPtr_struct_IDCompositionTarget) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionTarget) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionVisual@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionVisual_CComPtr_struct_IDCompositionVisual(this: *mut ATL_CComPtr_struct_IDCompositionVisual) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionVisual) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDCompositionVisualPartner@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDCompositionVisualPartner_CComPtr_struct_IDCompositionVisualPartner(this: *mut ATL_CComPtr_struct_IDCompositionVisualPartner) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDCompositionVisualPartner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapter1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapter1_CComPtr_struct_IDXGIAdapter1(this: *mut ATL_CComPtr_struct_IDXGIAdapter1) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapter1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapterInternal2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapterInternal2_CComPtr_struct_IDXGIAdapterInternal2(this: *mut ATL_CComPtr_struct_IDXGIAdapterInternal2) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapterInternal2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDevice_CComPtr_struct_IDXGIDevice(this: *mut ATL_CComPtr_struct_IDXGIDevice) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDeviceDWM@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDeviceDWM_CComPtr_struct_IDXGIDeviceDWM(this: *mut ATL_CComPtr_struct_IDXGIDeviceDWM) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDeviceDWM) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDeviceInternal3@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDeviceInternal3_CComPtr_struct_IDXGIDeviceInternal3(this: *mut ATL_CComPtr_struct_IDXGIDeviceInternal3) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDeviceInternal3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIFactory@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIFactory_CComPtr_struct_IDXGIFactory(this: *mut ATL_CComPtr_struct_IDXGIFactory) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIIndirectSwapChain@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIIndirectSwapChain_CComPtr_struct_IDXGIIndirectSwapChain(this: *mut ATL_CComPtr_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGILightweightDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGILightweightDevice_CComPtr_struct_IDXGILightweightDevice(this: *mut ATL_CComPtr_struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIObject@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIObject_CComPtr_struct_IDXGIObject(this: *mut ATL_CComPtr_struct_IDXGIObject) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIObject) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIOutput@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIOutput_CComPtr_struct_IDXGIOutput(this: *mut ATL_CComPtr_struct_IDXGIOutput) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIOutputDuplication@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIOutputDuplication_CComPtr_struct_IDXGIOutputDuplication(this: *mut ATL_CComPtr_struct_IDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResourceInternal2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResourceInternal2_CComPtr_struct_IDXGIResourceInternal2(this: *mut ATL_CComPtr_struct_IDXGIResourceInternal2) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResourceInternal2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResourceInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResourceInternal_CComPtr_struct_IDXGIResourceInternal(this: *mut ATL_CComPtr_struct_IDXGIResourceInternal) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResourceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISurface1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISurface1_CComPtr_struct_IDXGISurface1(this: *mut ATL_CComPtr_struct_IDXGISurface1) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISurface1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISurface@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISurface_CComPtr_struct_IDXGISurface(this: *mut ATL_CComPtr_struct_IDXGISurface) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UILockOwner@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ILockOwner_CComPtr_struct_ILockOwner(this: *mut ATL_CComPtr_struct_ILockOwner) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ILockOwner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUnknown@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUnknown_CComPtr_struct_IUnknown(this: *mut ATL_CComPtr_struct_IUnknown) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUnknown) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUseCounted2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted2_CComPtr_struct_IUseCounted2(this: *mut ATL_CComPtr_struct_IUseCounted2) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUseCounted2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUseCounted@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted_CComPtr_struct_IUseCounted_2(this: *mut ATL_CComPtr_struct_IUseCounted) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUseCounted) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCD3D12Device@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CD3D12Device_CComPtr_class_CD3D12Device(this: *mut ATL_CComPtr_class_CD3D12Device) -> () {
    let address = crate::resolve(0x32dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CD3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObjectRootExDxgi@VCComMultiThreadModelDxgi@@@@QEAA@XZ
pub unsafe fn CComObjectRootExDxgi_class_CComMultiThreadModelDxgi_CComObjectRootExDxgi_class_CComMultiThreadModelDxgi(this: *mut CComObjectRootExDxgi_class_CComMultiThreadModelDxgi) -> () {
    let address = crate::resolve(0x32df8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComObjectRootExDxgi_class_CComMultiThreadModelDxgi) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLockedDLLGlobals@@QEAA@XZ
pub unsafe fn CLockedDLLGlobals_CLockedDLLGlobals_2(this: *mut CLockedDLLGlobals) -> () {
    let address = crate::resolve(0x32f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedDLLGlobals) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CThreadLock@@QEAA@XZ
pub unsafe fn CThreadLock_CThreadLock(this: *mut CThreadLock) -> () {
    let address = crate::resolve(0x32f3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CThreadLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CWriterLock@CSRWLock@@QEAA@XZ
pub unsafe fn CSRWLock_CWriterLock_CWriterLock(this: *mut CSRWLock_CWriterLock) -> () {
    let address = crate::resolve(0x32fc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSRWLock_CWriterLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ObjectLock@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock_ObjectLock(this: *mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () {
    let address = crate::resolve(0x32fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DXGILogMarkerHelper@@QEAA@XZ
pub unsafe fn DXGILogMarkerHelper_DXGILogMarkerHelper(this: *mut DXGILogMarkerHelper) -> () {
    let address = crate::resolve(0x32fe4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGILogMarkerHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@USAPIETWHelper@?1??PresentBuffer@CDXGISwapChain@@UEAAJIII@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__PresentBuffer_unsigned_int__unsigned_int__unsigned_int_____2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__PresentBuffer_unsigned_int__unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x33048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__PresentBuffer_unsigned_int__unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x33048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x33080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMaximumFrameLatency_unsigned_int_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetDestSize@CDXGISwapChain@@UEAAJII@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetDestSize_unsigned_int__unsigned_int_____2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetDestSize_unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetDestSize_unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMaximumFrameLatency_unsigned_int_____2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMaximumFrameLatency_unsigned_int_____2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMaximumFrameLatency_unsigned_int_____2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetSourceSize@CDXGISwapChain@@UEAAJII@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceSize_unsigned_int__unsigned_int_____2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceSize_unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceSize_unsigned_int__unsigned_int_____2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper) -> i32 {
    let address = crate::resolve(0x330d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapter@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapter_CComPtr_struct_IDXGIAdapter(this: *mut ATL_CComPtr_struct_IDXGIAdapter) -> () {
    let address = crate::resolve(0x33108);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCDXGIAdapter@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CDXGIAdapter_CComPtr_class_CDXGIAdapter(this: *mut ATL_CComPtr_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x33108);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetFrameStatistics@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetFrameStatistics_CETWEvent_IDXGISwapChain_GetFrameStatistics(this: *mut CETWEvent_IDXGISwapChain_GetFrameStatistics) -> () {
    let address = crate::resolve(0x33158);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetFrameStatistics) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCDXGIOutput@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CDXGIOutput_CComPtr_class_CDXGIOutput(this: *mut ATL_CComPtr_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x331d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrEx@VCDXGIOutput@@@@QEAA@XZ
pub unsafe fn CComPtrEx_class_CDXGIOutput_CComPtrEx_class_CDXGIOutput(this: *mut CComPtrEx_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x331d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComPtrEx_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIFactory1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIFactory1_CComPtr_struct_IDXGIFactory1(this: *mut ATL_CComPtr_struct_IDXGIFactory1) -> () {
    let address = crate::resolve(0x33220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIFactory1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoHSDB@@QEAA@XZ
pub unsafe fn AutoHSDB_AutoHSDB(this: *mut AutoHSDB) -> () {
    let address = crate::resolve(0x33270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHSDB) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741653___class_Valid__1073741790___class_Valid__1073741637___class_Valid__2147483611___class_Valid__1073740008___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x332bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741275___class_Valid__1073741823___class_Valid__1073741789___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x33328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741275___class_Valid__1073741789___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3338c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741275___class_Valid__1073741823___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x333e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741275___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x33440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x33490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAD@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x334e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAACH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x33538);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x33584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutputDuplication_AcquireNextFrame(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x335d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertNTStatusToHResult@CDXGIOutputDuplication@@AEAAJJ@Z
pub unsafe fn CDXGIOutputDuplication_ConvertNTStatusToHResult(this: *mut CDXGIOutputDuplication, p0: i32) -> i32 {
    let address = crate::resolve(0x33b8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIOutputDuplication@@QEAAXXZ
pub unsafe fn CDXGIOutputDuplication_FinalRelease(this: *mut CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x33c08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z
pub unsafe fn CDXGIOutputDuplication_GetFrameDirtyRects(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z
pub unsafe fn CDXGIOutputDuplication_GetFrameMoveRects(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z
pub unsafe fn CDXGIOutputDuplication_GetFramePointerShape(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIOutputDuplication_GetParent(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x341f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Initialize@CDXGIOutputDuplication@@QEAAJPEAUIUnknown@@PEAVCDXGIBaseAdapter@@PEAVCDXGIOutput@@AEBUDXGI_OUTDUPL_DESC@@@Z
pub unsafe fn CDXGIOutputDuplication_Initialize(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34248);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CDXGIOutputDuplication_MapDesktopSurface(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ
pub unsafe fn CDXGIOutputDuplication_ReleaseFrame(this: *mut CDXGIOutputDuplication) -> i32 {
    let address = crate::resolve(0x34a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIOutput_ReleaseLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x34db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIOutput_TakeLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x34df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ
pub unsafe fn CDXGIOutputDuplication_UnMapDesktopSurface(this: *mut CDXGIOutputDuplication) -> i32 {
    let address = crate::resolve(0x34e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireMutex@CDXGIMutexInSeparateThread@@QEAAJXZ
pub unsafe fn CDXGIMutexInSeparateThread_AcquireMutex(this: *mut CDXGIMutexInSeparateThread) -> i32 {
    let address = crate::resolve(0x34f58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateMandatoryAcl@@YAJPEAXPEAPEAU_ACL@@@Z
pub unsafe fn CreateMandatoryAcl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DxSecurityAttributesCreate@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z
pub unsafe fn DxSecurityAttributesCreate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x350c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitMutex@CDXGIMutexInSeparateThread@@QEAAJPEBG@Z
pub unsafe fn CDXGIMutexInSeparateThread_InitMutex(this: *mut CDXGIMutexInSeparateThread, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3522c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHandleIntegrityLevel@@YAJPEAX0@Z
pub unsafe fn SetHandleIntegrityLevel(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WorkerThread@CDXGIMutexInSeparateThread@@KAKPEAX@Z
pub unsafe fn CDXGIMutexInSeparateThread_WorkerThread(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x354b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCUMDAdapter@@QEAAPEAXI@Z
pub unsafe fn CUMDAdapter_scalar_deleting_destructor(this: *mut CUMDAdapter, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3550c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUMDAdapter, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E_com_error@@UEAAPEAXI@Z
pub unsafe fn com_error_vector_deleting_destructor(this: *mut com_error, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x35570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G_com_error@@UEAAPEAXI@Z
pub unsafe fn com_error_scalar_deleting_destructor(this: *mut com_error, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x35570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlComPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@@Z
pub unsafe fn ATL_AtlComPtrAssign(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x355a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGIAdapter@@QEAAXXZ
pub unsafe fn CDXGIAdapter_ETWWrite(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0x35628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4_GetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x356d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InlineIsEqualUnknown@ATL@@YAHAEBU_GUID@@@Z
pub unsafe fn ATL_InlineIsEqualUnknown(this: *mut ATL, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35888);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLda@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_IsLda(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0x358c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_MismatchedVendorLda(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0x358e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4_SetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x359c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x359dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput4@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?next@OutputEnumerator@@QEAAPEBGXZ
pub unsafe fn OutputEnumerator_next(this: *mut OutputEnumerator) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x35edc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OutputEnumerator) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$01@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$02@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$03@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$0A@@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$00@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x36270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$01@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x36280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$02@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x36290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$03@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x362b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn EqualDMF_0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x362d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$09@@YAXPEAEPEAM@Z
pub unsafe fn Sample_10(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BI@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_24(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x369d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BM@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_28(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BN@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_29(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FI@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_88(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FJ@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_89(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FH@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_87(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FL@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_91(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x36b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36bc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36c54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36e28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x36ffc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x371f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x372a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x374b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x374b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x376c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x376c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x378b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x378b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37964);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37964);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37a74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37a74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37c94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37d7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x37f84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3818c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3818c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x3818c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38428);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x384c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x384c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x385fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38698);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x387d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x387d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x388c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x388c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x389d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x389d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x389d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x389d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38ae4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x38ae4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$09@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_10(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BI@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_24(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BM@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_28(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BN@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_29(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FF@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_85(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FG@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_86(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FH@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_87(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FI@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_88(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FL@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_91(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FJ@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_89(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3979c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADDF@@@V?$Valid@$0MABOADFM@@@V?$Valid@$0EABOADEM@@@V?$Valid@$0MABOADDJ@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741823___class_Valid__1071775742___class_Valid__1071774923___class_Valid__1071774884___class_Valid_1075708748___class_Valid__1071774919___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x397d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0MABOAAAM@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1071775738___class_Valid__1071775739___class_Valid__1071775732___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x3984c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1071775738___class_Valid__1071775739___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x398a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x398ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIOutputDuplication@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CComObject_class_CDXGIOutputDuplication(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39a8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_FindClosestMatchingMode@@QEAA@PEAXPEBUDXGI_MODE_DESC@@1PEBUIUnknown@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_FindClosestMatchingMode_CETWEvent_IDXGIOutput_FindClosestMatchingMode(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetDisplaySurfaceData@@QEAA@PEAXPEAUIDXGISurface@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplaySurfaceData_CETWEvent_IDXGIOutput_GetDisplaySurfaceData(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetFrameStatistics@@QEAA@PEAXPEBUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetFrameStatistics_CETWEvent_IDXGIOutput_GetFrameStatistics(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetGammaControl@@QEAA@PEAXPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControl_CETWEvent_IDXGIOutput_GetGammaControl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39f04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetGammaControlCapabilities@@QEAA@PEAXPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControlCapabilities_CETWEvent_IDXGIOutput_GetGammaControlCapabilities(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39fec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_SetDisplaySurface@@QEAA@PEAXPEAUIDXGISurface@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_SetDisplaySurface_CETWEvent_IDXGIOutput_SetDisplaySurface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a09c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_SetGammaControl@@QEAA@PEAXPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_SetGammaControl_CETWEvent_IDXGIOutput_SetGammaControl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a14c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_TakeOwnership@@QEAA@PEAXPEBUIUnknown@@H@Z
pub unsafe fn CETWEvent_IDXGIOutput_TakeOwnership_CETWEvent_IDXGIOutput_TakeOwnership(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x3a234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CSourceBitsDIBSection@@QEAA@AEBUDXGI_SURFACE_DESC@@PEAPEAUHDC__@@@Z
pub unsafe fn CSourceBitsDIBSection_CSourceBitsDIBSection(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a2fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CComObject_class_CDXGIOutputDuplication_2(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x3a510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_FindClosestMatchingMode@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_FindClosestMatchingMode_CETWEvent_IDXGIOutput_FindClosestMatchingMode_2(this: *mut CETWEvent_IDXGIOutput_FindClosestMatchingMode) -> () {
    let address = crate::resolve(0x3a5b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_FindClosestMatchingMode) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetDisplaySurfaceData@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplaySurfaceData_CETWEvent_IDXGIOutput_GetDisplaySurfaceData_2(this: *mut CETWEvent_IDXGIOutput_GetDisplaySurfaceData) -> () {
    let address = crate::resolve(0x3a684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetDisplaySurfaceData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetFrameStatistics@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetFrameStatistics_CETWEvent_IDXGIOutput_GetFrameStatistics_2(this: *mut CETWEvent_IDXGIOutput_GetFrameStatistics) -> () {
    let address = crate::resolve(0x3a6ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetFrameStatistics) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetGammaControl@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControl_CETWEvent_IDXGIOutput_GetGammaControl_2(this: *mut CETWEvent_IDXGIOutput_GetGammaControl) -> () {
    let address = crate::resolve(0x3a754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetGammaControl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetGammaControlCapabilities@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControlCapabilities_CETWEvent_IDXGIOutput_GetGammaControlCapabilities_2(this: *mut CETWEvent_IDXGIOutput_GetGammaControlCapabilities) -> () {
    let address = crate::resolve(0x3a7bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetGammaControlCapabilities) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_SetDisplaySurface@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_SetDisplaySurface_CETWEvent_IDXGIOutput_SetDisplaySurface_2(this: *mut CETWEvent_IDXGIOutput_SetDisplaySurface) -> () {
    let address = crate::resolve(0x3a824);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_SetDisplaySurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_SetGammaControl@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_SetGammaControl_CETWEvent_IDXGIOutput_SetGammaControl_2(this: *mut CETWEvent_IDXGIOutput_SetGammaControl) -> () {
    let address = crate::resolve(0x3a88c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_SetGammaControl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_TakeOwnership@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_TakeOwnership_CETWEvent_IDXGIOutput_TakeOwnership_2(this: *mut CETWEvent_IDXGIOutput_TakeOwnership) -> () {
    let address = crate::resolve(0x3a8f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_TakeOwnership) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CSourceBitsExistingDXGISurface@@UEAA@XZ
pub unsafe fn CSourceBitsExistingDXGISurface_CSourceBitsExistingDXGISurface(this: *mut CSourceBitsExistingDXGISurface) -> () {
    let address = crate::resolve(0x3a95c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAACI@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x3aa1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3aae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3aae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBits@@UEAAPEAXI@Z
pub unsafe fn CSourceBits_vector_deleting_destructor(this: *mut CSourceBits, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3ab20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBits@@UEAAPEAXI@Z
pub unsafe fn CSourceBits_scalar_deleting_destructor(this: *mut CSourceBits, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3ab20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBitsDIBSection@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsDIBSection_vector_deleting_destructor(this: *mut CSourceBitsDIBSection, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3ab50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBitsDIBSection@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsDIBSection_scalar_deleting_destructor(this: *mut CSourceBitsDIBSection, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3ab50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBitsExistingDXGISurface@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsExistingDXGISurface_vector_deleting_destructor(this: *mut CSourceBitsExistingDXGISurface, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3abc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBitsExistingDXGISurface@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsExistingDXGISurface_scalar_deleting_destructor(this: *mut CSourceBitsExistingDXGISurface, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3abc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_1_CloserDMF(this: *const CCloserDMF_1, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3ac00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_1, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_2_CloserDMF(this: *const CCloserDMF_2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3ac20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_3_CloserDMF(this: *const CCloserDMF_3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3acb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_4_CloserDMF(this: *const CCloserDMF_4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3ad40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_0_CloserDMF(this: *const CCloserDMF_0, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3adc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_0, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertingRotatingStretchBlt@@YAXPEAVCSourceBits@@PEAUIDXGIResource@@PEBUSUBRESOURCE_BLT_MAP@@PEAUIDXGIFactory@@@Z
pub unsafe fn ConvertingRotatingStretchBlt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ae08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIOutputDuplication@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cb08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyAllDuplicateOutputKernelContexts@CDXGIOutput@@QEAAXXZ
pub unsafe fn CDXGIOutput_DestroyAllDuplicateOutputKernelContexts(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x3cbfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z
pub unsafe fn CDXGIOutput_DuplicateOutput(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cc60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktopWithQDC@CDXGIOutput@@QEAAXAEAUDXGI_MODE_DESC1@@I@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktopWithQDC(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x3cf10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromRemoteDesktop@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGIOutput_FillModeDescFromRemoteDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3d1d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingMode1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d2a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingMode(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CSourceBitsExistingDXGISurface_GetDesc(this: *mut CSourceBitsExistingDXGISurface, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3d510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceData1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceData(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceDataForDIB@CDXGIOutput@@QEAAJPEAVCDXGISurfaceDIBSection@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceDataForDIB(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatistics(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CDXGIOutput_GetGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CDXGIOutput_GetGammaControlCapabilities(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ead0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMonitorRect@CDXGIOutput@@QEAAXPEAUtagRECT@@@Z
pub unsafe fn CDXGIOutput_GetMonitorRect(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ed84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOwnerDevice@CDXGIOutput@@AEAAJPEAPEAUIDXGIDeviceInternal3@@PEAPEAUILockOwner@@@Z
pub unsafe fn CDXGIOutput_GetOwnerDevice(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ee68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCompatibleWithDevice@@YA_NPEAUIUnknown@@PEAUIDXGIDeviceSubObject@@@Z
pub unsafe fn IsCompatibleWithDevice(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3efe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CSourceBitsExistingDXGISurface_Map(this: *mut CSourceBitsExistingDXGISurface, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3f0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z
pub unsafe fn CDXGIOutput_ModifyGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Pack@R8G8B8A8_UINT@@QEAAXIIII@Z
pub unsafe fn R8G8B8A8_UINT_Pack(this: *mut R8G8B8A8_UINT, p0: u32, p1: u32, p2: u32, p3: u32) -> () {
    let address = crate::resolve(0x3f2b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut R8G8B8A8_UINT, u32, u32, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_QueryInterface(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_Release(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 {
    let address = crate::resolve(0x3f360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseOwnership@CDXGIOutput@@UEAAXXZ
pub unsafe fn CDXGIOutput_ReleaseOwnership(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x3f400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResolvingNonConvertingCopy@@YAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1PEBUSUBRESOURCE_BLT_MAP@@@Z
pub unsafe fn ResolvingNonConvertingCopy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3f410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z
pub unsafe fn CDXGIOutput_SetDisplaySurface(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGamma@CDXGIOutput@@IEAAJI@Z
pub unsafe fn CDXGIOutput_SetGamma(this: *mut CDXGIOutput, p0: u32) -> i32 {
    let address = crate::resolve(0x3f720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CDXGIOutput_SetGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHudSupported@CDXGIOutput@@QEBAX_N@Z
pub unsafe fn CDXGIOutput_SetHudSupported(this: *const CDXGIOutput, p0: bool) -> () {
    let address = crate::resolve(0x3f998);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIOutput, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIFactory_SetPrivateData(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory4@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x3fa4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x3fa4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x3fa4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fd30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fd30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z
pub unsafe fn CDXGIOutput_TakeOwnership(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x3fd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ
pub unsafe fn CSourceBitsExistingDXGISurface_Unmap(this: *mut CSourceBitsExistingDXGISurface) -> () {
    let address = crate::resolve(0x3fe00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z
pub unsafe fn CDXGIOutput_WaitForVBlankOrObjects(this: *mut CDXGIOutput, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fe50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?gammaToLinear@@YAMM@Z
pub unsafe fn gammaToLinear(p0: f32) -> f32 {
    let address = crate::resolve(0x40304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?linearToGamma@@YAMM@Z
pub unsafe fn linearToGamma(p0: f32) -> f32 {
    let address = crate::resolve(0x40340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?toFloat32_AsUINT32Bits@float16@@QEBAIXZ
pub unsafe fn float16_toFloat32_AsUINT32Bits(this: *const float16) -> u32 {
    let address = crate::resolve(0x406b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const float16) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SQMProfileEvent@@YAXKK@Z
pub unsafe fn SQMProfileEvent(p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x40b44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_com_error@@QEAA@AEBV0@@Z
pub unsafe fn com_error_com_error_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x41188);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECModule@@UEAAPEAXI@Z
pub unsafe fn CModule_vector_deleting_destructor(this: *mut CModule, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x41270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCModule@@UEAAPEAXI@Z
pub unsafe fn CModule_scalar_deleting_destructor(this: *mut CModule, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x41270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??_V@YAXPEAX@Z
pub unsafe fn operator_delete_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x412f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireExclusiveModeMutex@CModule@@QEAAJXZ
pub unsafe fn CModule_AcquireExclusiveModeMutex(this: *mut CModule) -> i32 {
    let address = crate::resolve(0x412fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z
pub unsafe fn ATL_CAtlModuleT_class_CModule_AddCommonRGSReplacements(this: *mut ATL_CAtlModuleT_class_CModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModuleT_class_CModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlCallTermFunc@ATL@@YAXPEAU_ATL_MODULE70@1@@Z
pub unsafe fn ATL_AtlCallTermFunc(this: *mut ATL, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x413d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CheckDxgiDebugDll@@YAXXZ
pub unsafe fn CheckDxgiDebugDll() -> () {
    let address = crate::resolve(0x4144c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIGetDebugInterface1Impl@@YAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn DXGIGetDebugInterface1Impl(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x415b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIOutputMessage@@YAXP6AXPEBD@ZIKKPEAX0@Z
pub unsafe fn DXGIOutputMessage(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x416b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWRundown@CLazyModule@@QEAAXXZ
pub unsafe fn CLazyModule_ETWRundown(this: *mut CLazyModule) -> () {
    let address = crate::resolve(0x41878);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_ETWWrite(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x41bf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z
pub unsafe fn ATL_CAtlModule_GetGITPtr(this: *mut ATL_CAtlModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSwapChain@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAUHWND__@@@Z
pub unsafe fn CLazyModule_GetSwapChain(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x41e68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveGlobalDCompositionInfo@CLazyModule@@QEAAXPEAUHWND__@@PEAUIUnknown@@_N@Z
pub unsafe fn CLazyModule_RemoveGlobalDCompositionInfo(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x42090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z
pub unsafe fn CModule_SDKLoadLibraryW(this: *mut CModule, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x422f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SafeAddUse@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAHXZ
pub unsafe fn CMTUseCountedObjectRootEx_struct_ILockOwner_SafeAddUse(this: *mut CMTUseCountedObjectRootEx_struct_ILockOwner) -> i32 {
    let address = crate::resolve(0x424c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObjectRootEx_struct_ILockOwner) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ShimCompatValue@@YAHPEBDPEA_K@Z
pub unsafe fn ShimCompatValue(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateGlobalDCompositionInfo@CLazyModule@@QEAAXPEAUHWND__@@PEAUIUnknown@@_N1@Z
pub unsafe fn CLazyModule_UpdateGlobalDCompositionInfo(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x425e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@PEAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CMTUseCountedObject_class_CDXGIIndirectSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4478c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$TComObject@VCD3D12Device@@@@QEAA@PEAXAEBUTConstructorArgs@CD3D12Device@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn TComObject_class_CD3D12Device_TComObject_class_CD3D12Device(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x448c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIFactory_CreateSoftwareAdapter@@QEAA@PEAXPEAUHINSTANCE__@@PEBQEAUIDXGIAdapter@@@Z
pub unsafe fn CETWEvent_IDXGIFactory_CreateSoftwareAdapter_CETWEvent_IDXGIFactory_CreateSoftwareAdapter(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x44948);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIFactory_CreateSwapChain@@QEAA@PEAXPEBUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEBQEAUIDXGISwapChain@@@Z
pub unsafe fn CETWEvent_IDXGIFactory_CreateSwapChain_CETWEvent_IDXGIFactory_CreateSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x44a28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIFactory_GetWindowAssociation@@QEAA@PEAXPEBQEAUHWND__@@@Z
pub unsafe fn CETWEvent_IDXGIFactory_GetWindowAssociation_CETWEvent_IDXGIFactory_GetWindowAssociation(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x44b2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CMTUseCountedObject_class_CDXGIIndirectSwapChain_2(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x44bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$TComObject@VCD3D12Device@@@@UEAA@XZ
pub unsafe fn TComObject_class_CD3D12Device_TComObject_class_CD3D12Device_2(this: *mut TComObject_class_CD3D12Device) -> () {
    let address = crate::resolve(0x44c34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGISurfaceDIBSection@@QEAA@XZ
pub unsafe fn CDXGISurfaceDIBSection_CDXGISurfaceDIBSection(this: *mut CDXGISurfaceDIBSection) -> () {
    let address = crate::resolve(0x44c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISurfaceDIBSection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_CreateSoftwareAdapter@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_CreateSoftwareAdapter_CETWEvent_IDXGIFactory_CreateSoftwareAdapter_2(this: *mut CETWEvent_IDXGIFactory_CreateSoftwareAdapter) -> () {
    let address = crate::resolve(0x44c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_CreateSoftwareAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_CreateSwapChain@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_CreateSwapChain_CETWEvent_IDXGIFactory_CreateSwapChain_2(this: *mut CETWEvent_IDXGIFactory_CreateSwapChain) -> () {
    let address = crate::resolve(0x44cf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_CreateSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_GetWindowAssociation@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_GetWindowAssociation_CETWEvent_IDXGIFactory_GetWindowAssociation_2(this: *mut CETWEvent_IDXGIFactory_GetWindowAssociation) -> () {
    let address = crate::resolve(0x44d60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_GetWindowAssociation) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x44dc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$TComObject@VCD3D12Device@@@@QEAA@XZ
pub unsafe fn TComObject_class_CD3D12Device__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut TComObject_class_CD3D12Device__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x44df4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_vector_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_scalar_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$TComObject@VCD3D12Device@@@@UEAAPEAXI@Z
pub unsafe fn TComObject_class_CD3D12Device_vector_deleting_destructor(this: *mut TComObject_class_CD3D12Device, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$TComObject@VCD3D12Device@@@@UEAAPEAXI@Z
pub unsafe fn TComObject_class_CD3D12Device_scalar_deleting_destructor(this: *mut TComObject_class_CD3D12Device, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_ApplicationPresentationMode(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z
pub unsafe fn CD3D12Device_CheckDirectFlipSupport(this: *mut CD3D12Device, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckOcclusion@CDXGIFactory@@QEAAJPEAUHWND__@@0PEA_N@Z
pub unsafe fn CDXGIFactory_CheckOcclusion(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x450fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z
pub unsafe fn CD3D12Device_CheckPresentDurationSupport(this: *mut CD3D12Device, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x453e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CloseAdapters@CDXGIFactory@@AEAAXAEAU_D3DKMT_ENUMADAPTERS2@@P6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z
pub unsafe fn CDXGIFactory_CloseAdapters(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4544c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z
pub unsafe fn CDXGIFactory_CreateDecodeSwapChainForCompositionSurfaceHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x454c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateIndirectSwapChainImpl@CDXGIFactory@@AEAAJPEAUIDXGIDevice@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z
pub unsafe fn CDXGIFactory_CreateIndirectSwapChainImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4578c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x458cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$TComObject@VCD3D12Device@@@@SAXAEBUTConstructorArgs@CD3D12Device@@PEAX1AEBU_GUID@@PEAPEAX@Z
pub unsafe fn TComObject_class_CD3D12Device_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x459a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSoftwareAdapter@CDXGIFactory@@UEAAJPEAUHINSTANCE__@@PEAPEAUIDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_CreateSoftwareAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChain_2(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDDA(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForCoreWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForHwnd(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x462b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForHwndImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForHwndImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x463e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXPEAV1@@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x46b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ
pub unsafe fn CD3D12Device_DriverSupportsOverlays(this: *mut CD3D12Device) -> i32 {
    let address = crate::resolve(0x46bc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CDXGIFactory_DumpObject(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DumpProducer@CDXGIFactory@@UEAAJXZ
pub unsafe fn CDXGIFactory_DumpProducer(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x47010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_ETWWrite(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x47248);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapterFromHandle@CDXGIFactory@@QEAAJIPEAPEAUIDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_EnumAdapterFromHandle(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_EnumWarpAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x474d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EscapeCB@@YAJPEAXPEBU_D3DDDICB_ESCAPE@@@Z
pub unsafe fn EscapeCB(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x475e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindBasicRender@CDXGIFactory@@AEAAXAEAI@Z
pub unsafe fn CDXGIFactory_FindBasicRender(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CD3D12Device_GetGammaCaps(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z
pub unsafe fn CD3D12Device_GetMultiplaneOverlayCaps(this: *mut CD3D12Device, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z
pub unsafe fn CD3D12Device_GetMultiplaneOverlayGroupCaps(this: *mut CD3D12Device, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_GetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain3@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain3_GetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapPool@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapPool_GetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapPool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIFactory_GetPrivateData(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGISwapChain_GetPrivateData(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGISwapPool_GetPrivateData(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z
pub unsafe fn CDXGIFactory_GetSharedResourceAdapterLuid(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z
pub unsafe fn CDXGIFactory_GetSummaryInfoQueueMessageID(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z
pub unsafe fn CDXGIFactory_GetWindowAssociation(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CDXGISurfaceDIBSection@@QEAAJII@Z
pub unsafe fn CDXGISurfaceDIBSection_Init(this: *mut CDXGISurfaceDIBSection, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x48764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISurfaceDIBSection, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWARP@@YA_NPEAUHINSTANCE__@@@Z
pub unsafe fn IsWARP(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x48868);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowCloaked@@YAHPEAUHWND__@@@Z
pub unsafe fn IsWindowCloaked(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x488d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowTransparent@@YAHPEAUHWND__@@PEAUtagWINDOWINFO@@@Z
pub unsafe fn IsWindowTransparent(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4891c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsXBOX@CD3D12Device@@UEAAHXZ
pub unsafe fn CD3D12Device_IsXBOX(this: *mut CD3D12Device) -> i32 {
    let address = crate::resolve(0x489f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOEnter@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_LOEnter(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x48a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOLeave@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_LOLeave(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x48a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOTryEnter@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_LOTryEnter(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x48a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?OnAltEnter@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_OnAltEnter(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x48ad8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryHybridDiscreteList@@YAHPEAGI@Z
pub unsafe fn QueryHybridDiscreteList(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x494a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryHybridVetoList@@YAHXZ
pub unsafe fn QueryHybridVetoList() -> i32 {
    let address = crate::resolve(0x4953c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_QueryInterface(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_QueryInterface(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_QueryInterface(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$TComObject@VCD3D12Device@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn TComObject_class_CD3D12Device_QueryInterface(this: *mut TComObject_class_CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x495a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_Release(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x495c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$TComObject@VCD3D12Device@@@@UEAAKXZ
pub unsafe fn TComObject_class_CD3D12Device_Release(this: *mut TComObject_class_CD3D12Device) -> u32 {
    let address = crate::resolve(0x496d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveDevice@CD3D12Device@@UEAAXJ@Z
pub unsafe fn CD3D12Device_RemoveDevice(this: *mut CD3D12Device, p0: i32) -> () {
    let address = crate::resolve(0x49730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReparentOutputs@@YAXPEAUSAdapterDesc@@0@Z
pub unsafe fn ReparentOutputs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x49778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x498b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CDXGISwapPool@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGISwapPool_SetPrivateData(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x498b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGISwapChain_SetPrivateData(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x498d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateDataHelper(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x498ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapPool@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapPool_SetPrivateDataHelper(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x498ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapPool, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateDataInterface(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIFactory_SetPrivateDataInterface(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TryCreateWatchdogThread@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_TryCreateWatchdogThread(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x49c5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCReleaseUse(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x49da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0CGDAAF@@@V?$Valid@$0CGDAAI@@@V?$Valid@$0IACGDAAB@@@V?$Valid@$0IACGDAAF@@@V?$Valid@$0IACGDAAH@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_2502661___class_Valid_2502664___class_Valid__2144980991___class_Valid__2144980987___class_Valid__2144980985___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x4a64c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147467263___class_Valid__2147024809___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x4a6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_DXGIContract_class_Valid_0___class_Valid__2147467262___class_Valid__2147467261___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270523___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x4a6e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2005270523___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x4a744);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$AutoHDC@V?$CComPtr@UIDXGISurface1@@@ATL@@@@QEAA@AEBV?$CComPtr@UIDXGISurface1@@@ATL@@@Z
pub unsafe fn AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1_AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a77c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIDXGIResource@@@ATL@@QEAA@AEBV01@@Z
pub unsafe fn ATL_CComPtr_struct_IDXGIResource_CComPtr_struct_IDXGIResource_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a828);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGISwapChain_ResizeTarget@@QEAA@PEAXPEBUDXGI_MODE_DESC@@@Z
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeTarget_CETWEvent_IDXGISwapChain_ResizeTarget(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a848);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CMapHelper@@QEAA@PEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@II@Z
pub unsafe fn CMapHelper_CMapHelper(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> () {
    let address = crate::resolve(0x4a90c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$AutoHDC@V?$CComPtr@UIDXGISurface1@@@ATL@@@@QEAA@XZ
pub unsafe fn AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1_AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1_2(this: *mut AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1) -> () {
    let address = crate::resolve(0x4a9a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHDC_class_ATL__CComPtr_struct_IDXGISurface1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoSecurityDescriptor@@QEAA@XZ
pub unsafe fn AutoSecurityDescriptor_AutoSecurityDescriptor(this: *mut AutoSecurityDescriptor) -> () {
    let address = crate::resolve(0x4aa4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoSecurityDescriptor) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_ResizeTarget@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeTarget_CETWEvent_IDXGISwapChain_ResizeTarget_2(this: *mut CETWEvent_IDXGISwapChain_ResizeTarget) -> () {
    let address = crate::resolve(0x4aa6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_ResizeTarget) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CMapHelper@@QEAA@XZ
pub unsafe fn CMapHelper_CMapHelper_2(this: *mut CMapHelper) -> () {
    let address = crate::resolve(0x4aad4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMapHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$CComPtrEx@VCDXGIOutput@@@@QEAAPEAVCDXGIOutput@@PEAV1@@Z
pub unsafe fn CComPtrEx_class_CDXGIOutput_operator(this: *mut CComPtrEx_class_CDXGIOutput, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ab24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComPtrEx_class_CDXGIOutput, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ab68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetDestSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ab68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetLastPresentCount_unsigned_int_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ab68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetMatrixTransform_struct_DXGI_MATRIX_3X2_F_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ab68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceRect_struct_tagRECT_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ab68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetSourceSize_unsigned_int____class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ab68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__GetTargetRect_struct_tagRECT_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ab68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetMatrixTransform_struct_DXGI_MATRIX_3X2_F_const_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ab68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetSourceRect_struct_tagRECT_const_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAA?AV0@J@Z
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper_operator(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper, p0: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ab68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___struct__public__virtual_long___cdecl_CDXGISwapChain__SetTargetRect_struct_tagRECT_const_______2___SAPIETWHelper, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x4abb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBufferDecode@CDXGISwapChain@@QEAAJPEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChain_AcquireBufferDecode(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4ac28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireNextIndirectBuffer@CDXGISwapChain@@AEAAJXZ
pub unsafe fn CDXGISwapChain_AcquireNextIndirectBuffer(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x4acc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?AddAppCompatHighDPIAwareRegKey@@YAXXZ
pub unsafe fn AddAppCompatHighDPIAwareRegKey() -> () {
    let address = crate::resolve(0x4ade0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?AddUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_AddUseBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4affc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AppPreventedFlip@CDXGISwapChain@@QEBAXXZ
pub unsafe fn CDXGISwapChain_AppPreventedFlip(this: *const CDXGISwapChain) -> () {
    let address = crate::resolve(0x4b0ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Attach@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAXPEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_Attach(this: *mut ATL_CComPtrBase_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b198);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIResource, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?BltRegion@CDXGISwapChain@@QEAAXPEAUIDXGIResource@@0PEBUSUBRESOURCE_BLT_MAP@@PEAUHRGN__@@PEBUtagPOINT@@@Z
pub unsafe fn CDXGISwapChain_BltRegion(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z
pub unsafe fn CDXGISwapChain_CheckMultiplaneOverlaySupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH11@Z
pub unsafe fn CDXGISwapChain_CheckMultiplaneOverlaySupportInternal(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Combine@AutoHRGN@@QEAAHPEAUHRGN__@@H@Z
pub unsafe fn AutoHRGN_Combine(this: *mut AutoHRGN, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x4ba60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertToKMT@CDXGISwapChain@@SAXPEBUDXGI_MULTIPLANE_OVERLAY_ATTRIBUTES@@PEAU_D3DKMT_MULTIPLANE_OVERLAY_ATTRIBUTES2@@@Z
pub unsafe fn CDXGISwapChain_ConvertToKMT(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4baa4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CopyFrontToBack@CDXGISwapChain@@QEAAJXZ
pub unsafe fn CDXGISwapChain_CopyFrontToBack(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x4bc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateFocusProxyWindow@CDXGISwapChain@@QEAAXAEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_CreateFocusProxyWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4bcf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateHybridFSSurfaces@CDXGISwapChain@@AEAAJIIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn CDXGISwapChain_CreateHybridFSSurfaces(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4be90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreatePresentLimitSemaphore@@YAJPEAPEAX@Z
pub unsafe fn CreatePresentLimitSemaphore(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c73c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreatePresentViaGdiTempSurface@CDXGISwapChain@@AEAAXXZ
pub unsafe fn CDXGISwapChain_CreatePresentViaGdiTempSurface(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x4c814);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxyFlipHelper@CDXGISwapChain@@AEAAJPEBUDXGI_SURFACE_DESC@@IIIIIPEAXPEBIPEAPEAUIDXGIResource@@_N@Z
pub unsafe fn CDXGISwapChain_CreateProxyFlipHelper(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: bool) -> i32 {
    let address = crate::resolve(0x4c9ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
}

/// Method | PDB Internal | ABI __cdecl | ?EmulateScalingNone@CDXGISwapChain@@QEAAXAEAU_D3DKMT_PRESENT@@AEAU_D3DKMT_DIRTYREGIONS@@AEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_EmulateScalingNone(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4cce8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EnableRedirection@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_EnableRedirection(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x4cff8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ExplicitSynch@CDXGISwapChain@@IEAAXI@Z
pub unsafe fn CDXGISwapChain_ExplicitSynch(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x4d11c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FLOAT_to_SRGB@@YAMM@Z
pub unsafe fn FLOAT_to_SRGB(p0: f32) -> f32 {
    let address = crate::resolve(0x4d340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipHybridPrimary@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@IPEAU_D3DKMT_PRESENT@@@Z
pub unsafe fn CDXGISwapChain_FlipHybridPrimary(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z
pub unsafe fn CDXGISwapChain_GetBackgroundColor(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetChildDeviceRemovedReason@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetChildDeviceRemovedReason(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4db60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCompositionSurface(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainedOutputHwnd@@YAJPEAUHWND__@@PEAVCDXGIFactory@@PEAUIUnknown@@PEAPEAUIDXGIOutput@@@Z
pub unsafe fn GetContainedOutputHwnd(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dcd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCoreWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4de30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ
pub unsafe fn CDXGISwapChain_GetCurrentBackBufferIndex(this: *mut CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x4dec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCurrentCommandQueue(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4df40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentProxySurface@CDXGISwapChain@@IEAAPEAUIDXGIResource@@XZ
pub unsafe fn CDXGISwapChain_GetCurrentProxySurface(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4dfd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z
pub unsafe fn CDXGISwapChain_GetDestSize(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ
pub unsafe fn CDXGISwapChain_GetFrameLatencyWaitableObject(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4e0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatistics(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z
pub unsafe fn CDXGISwapChain_GetFullscreenDesc(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z
pub unsafe fn CDXGISwapChain_GetHwnd(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIndirectSourceId@CDXGISwapChain@@CAIPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetIndirectSourceId(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4e368);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn CDXGISwapChain_GetMatrixTransform(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z
pub unsafe fn CDXGISwapChain_GetMaximumFrameLatency(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMonitorRect@CDXGISwapChain@@IEBAHPEAUHWND__@@PEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetMonitorRect(this: *const CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e658);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayPriority@CDXGISwapChain@@IEAAXPEA_N0@Z
pub unsafe fn CDXGISwapChain_GetMultiplaneOverlayPriority(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4e800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetParent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGISwapChain_GetRotation(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ea50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetSourceRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4eb40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z
pub unsafe fn CDXGISwapChain_GetSourceSize(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ec10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetTargetRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ed60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ
pub unsafe fn CDXGISwapChain_HasProxyFrontBufferSurface(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x4ee30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InternalUCQueryInterface@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@ATL@@KAEBU_GUID@@PEAPEAX@Z
pub unsafe fn InternalUCQueryInterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ee44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsBltRedirected@CDXGISwapChain@@IEBA_NXZ
pub unsafe fn CDXGISwapChain_IsBltRedirected(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x4ef60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRectInSize@@YA_NPEBUtagRECT@@II@Z
pub unsafe fn IsRectInSize(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> bool {
    let address = crate::resolve(0x4f068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRedirected@CDXGISwapChain@@IEBA_NXZ
pub unsafe fn CDXGISwapChain_IsRedirected(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x4f0c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ
pub unsafe fn CDXGISwapChain_IsTemporaryMonoSupported(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x4f100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTemporaryMonoSupportedImpl@CDXGISwapChain@@QEAAHXZ
pub unsafe fn CDXGISwapChain_IsTemporaryMonoSupportedImpl(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x4f174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareIndirectPresent@CDXGISwapChain@@AEAAJI@Z
pub unsafe fn CDXGISwapChain_PrepareIndirectPresent(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x4f280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Present1@?QIDXGISwapChain3@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z
pub unsafe fn CDXGISwapChain__IDXGISwapChain3_Present1(this: *mut CDXGISwapChain__IDXGISwapChain3, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain__IDXGISwapChain3, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z
pub unsafe fn CDXGISwapChain_PresentBuffer(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x4f540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentMultiplaneOverlay@CDXGISwapChain@@UEAAJIIIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z
pub unsafe fn CDXGISwapChain_PresentMultiplaneOverlay(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentMultiplaneOverlayInternal@CDXGISwapChain@@UEAAJIIIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z
pub unsafe fn CDXGISwapChain_PresentMultiplaneOverlayInternal(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentViaGDI@CDXGISwapChain@@QEAAJPEBUtagRECT@@I0@Z
pub unsafe fn CDXGISwapChain_PresentViaGDI(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPublicUseCountWatcher_QueryInterface(this: *mut CPublicUseCountWatcher, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReCreateSwapchainBufferForProtection@CDXGISwapChain@@IEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_ReCreateSwapchainBufferForProtection(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x501ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecreateWindowedBuffers@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_RecreateWindowedBuffers(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x50470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGIDeviceInternal3@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGIDeviceInternal3_Release(this: *mut ATL_CComPtrBase_struct_IDXGIDeviceInternal3) -> () {
    let address = crate::resolve(0x508f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIDeviceInternal3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGIIndirectSwapChain@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGIIndirectSwapChain_Release(this: *mut ATL_CComPtrBase_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x508f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGILightweightDevice@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGILightweightDevice_Release(this: *mut ATL_CComPtrBase_struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x508f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLastIndirectBuffer@CDXGISwapChain@@AEAAJIPEAX@Z
pub unsafe fn CDXGISwapChain_ReleaseLastIndirectBuffer(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_ReleaseUseBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x50994);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z
pub unsafe fn CDXGISwapChain_ResizeTarget(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RestoreDesktopMode@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_RestoreDesktopMode(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x50f64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioResizeTarget@CDXGISwapChain@@IEAAJPEBUDXGI_MODE_DESC1@@@Z
pub unsafe fn CDXGISwapChain_ScenarioResizeTarget(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50ff8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Set@AutoHRGN@@QEAAAEAV1@PEBUtagRECT@@@Z
pub unsafe fn AutoHRGN_Set(this: *mut AutoHRGN, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x51578);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z
pub unsafe fn CDXGISwapChain_SetBackgroundColor(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBltRedirected@CDXGISwapChain@@IEAAX_N0@Z
pub unsafe fn CDXGISwapChain_SetBltRedirected(this: *mut CDXGISwapChain, p0: bool, p1: bool) -> () {
    let address = crate::resolve(0x5172c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBltRedirected@CDXGISwapChain@@IEAAX_N@Z
pub unsafe fn CDXGISwapChain_SetBltRedirected_2(this: *mut CDXGISwapChain, p0: bool) -> () {
    let address = crate::resolve(0x51778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDecodeBuffer@CDXGISwapChain@@IEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_SetDecodeBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x51980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDestSize@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SetDestSize(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x51a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z
pub unsafe fn CDXGISwapChain_SetHardwareProtection(this: *mut CDXGISwapChain, p0: i32) -> i32 {
    let address = crate::resolve(0x51b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetMaximumFrameLatency(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x51c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetPresentDuration(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x51db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_SetSourceRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSourceSize@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SetSourceSize(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x51f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_SetTargetRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SetupIndirectSwapChain@CDXGISwapChain@@AEAAJHPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_SetupIndirectSwapChain(this: *mut CDXGISwapChain, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52184);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldTerminateOnIndirectStall@CDXGISwapChain@@AEAA_NXZ
pub unsafe fn CDXGISwapChain_ShouldTerminateOnIndirectStall(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x5249c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?StretchBlt@CDXGISwapChain@@AEAAJPEAUHDC__@@0PEBUtagRECT@@IAEBU3@@Z
pub unsafe fn CDXGISwapChain_StretchBlt(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5253c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapBuffers@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SwapBuffers(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x52930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SynchronizeCurrentDisplayProperties@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_SynchronizeCurrentDisplayProperties(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x52c88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TransformDirtyRegions@CDXGISwapChain@@QEAAXAEAU_D3DKMT_DIRTYREGIONS@@PEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_TransformDirtyRegions(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x52ddc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ
pub unsafe fn CPublicUseCountWatcher_UCBreakCyclicReferences(this: *mut CPublicUseCountWatcher) -> () {
    let address = crate::resolve(0x52f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ
pub unsafe fn CPublicUseCountWatcher_UCEstablishCyclicReferences(this: *mut CPublicUseCountWatcher) -> () {
    let address = crate::resolve(0x52fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_UCQueryInterface(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPublicUseCountWatcher_UCQueryInterface(this: *mut CPublicUseCountWatcher, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateEmulatedFrameStatistics@CDXGISwapChain@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGISwapChain_UpdateEmulatedFrameStatistics(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5308c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdatePrintScreenHandling@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_UpdatePrintScreenHandling(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x531b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z
pub unsafe fn DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp_Validate(p0: u32) -> bool {
    let address = crate::resolve(0x532dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegDWORD@@YA_NPEAUHKEY__@@PEBDPEAK@Z
pub unsafe fn RegDWORD(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x545b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@VideoMemoryBudgetModuleData@@QEAAJXZ
pub unsafe fn VideoMemoryBudgetModuleData_Init(this: *mut VideoMemoryBudgetModuleData) -> i32 {
    let address = crate::resolve(0x546ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut VideoMemoryBudgetModuleData) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsStereoEnabledInternal@StereoModuleData@@SA_NXZ
pub unsafe fn StereoModuleData_IsStereoEnabledInternal() -> bool {
    let address = crate::resolve(0x5477c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidWindowMessage@NotificationRecord@NotificationRegistry@@QEBA_NXZ
pub unsafe fn NotificationRegistry_NotificationRecord_IsValidWindowMessage(this: *const NotificationRegistry_NotificationRecord) -> bool {
    let address = crate::resolve(0x547d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry_NotificationRecord) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn CDXGIFactory_RegisterOcclusionStatusWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusWinRTDisplayPropertiesCB(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x548f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIAdapter_RegisterVideoMemoryBudgetChangeNotificationEvent(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterWindowMessageA@NotificationRegistry@@QEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn NotificationRegistry_RegisterWindowMessageA(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54ba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z
pub unsafe fn CDXGIFactory_SetStereoEnabled(this: *mut CDXGIFactory, p0: i32) -> () {
    let address = crate::resolve(0x54bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z
pub unsafe fn CDXGIFactory_UnregisterStereoStatus(this: *mut CDXGIFactory, p0: u32) -> () {
    let address = crate::resolve(0x54d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_UnregisterStereoStatusWinRTDisplayPropertiesCB(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x54d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z
pub unsafe fn CDXGIAdapter_UnregisterVideoMemoryBudgetChangeNotification(this: *mut CDXGIAdapter, p0: u32) -> () {
    let address = crate::resolve(0x54db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CMTUseCountedObject@VCDXGISwapPool@@@@QEAA@PEAXAEBUTConstructorArgs@CDXGISwapPool@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_CMTUseCountedObject_class_CDXGISwapPool(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54f0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGISwapPool@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CDXGISwapPool_CDXGISwapPool(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5504c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CSwapBuffer@@QEAA@PEAVCDXGISwapPool@@PEBUDXGI_SWAP_BUFFER_DESC@@@Z
pub unsafe fn CSwapBuffer_CSwapBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x55314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_CMTUseCountedObject_class_CDXGISwapPool_2(this: *mut CMTUseCountedObject_class_CDXGISwapPool) -> () {
    let address = crate::resolve(0x55384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGISwapPool@@QEAA@XZ
pub unsafe fn CDXGISwapPool_CDXGISwapPool_2(this: *mut CDXGISwapPool) -> () {
    let address = crate::resolve(0x553e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CMTUseCountedObject@VCDXGISwapPool@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CMTUseCountedObject_class_CDXGISwapPool__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x554ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SwapPoolConstructorGuard@@QEAA@XZ
pub unsafe fn SwapPoolConstructorGuard_SwapPoolConstructorGuard(this: *mut SwapPoolConstructorGuard) -> () {
    let address = crate::resolve(0x554cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SwapPoolConstructorGuard) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ValidateCleanup@@QEAA@XZ
pub unsafe fn ValidateCleanup_ValidateCleanup(this: *mut ValidateCleanup) -> () {
    let address = crate::resolve(0x554e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ValidateCleanup) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_vector_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapPool, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x55560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_scalar_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapPool, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x55560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSwapBuffer@@QEAAPEAXI@Z
pub unsafe fn CSwapBuffer_scalar_deleting_destructor(this: *mut CSwapBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x55598);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSwapBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_AddRef(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x55620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_AddRef(this: *mut CMTUseCountedObject_class_CDXGISwapPool) -> u32 {
    let address = crate::resolve(0x55620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CopyFrontBuffer@CDXGISwapPool@@UEAAJPEAUIDXGIResource@@PEAUIDXGISwapBuffer@@@Z
pub unsafe fn CDXGISwapPool_CopyFrontBuffer(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CMTUseCountedObject@VCDXGISwapPool@@@@SAXAEBUTConstructorArgs@CDXGISwapPool@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x55794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapBuffer@CDXGISwapPool@@UEAAJPEAXPEBUDXGI_SWAP_BUFFER_DESC@@PEAPEAUIDXGISwapBuffer@@@Z
pub unsafe fn CDXGISwapPool_CreateSwapBuffer(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_POOL_DESC@@PEAPEAUIDXGISwapPool@@@Z
pub unsafe fn CDXGIFactory_CreateSwapPoolInternal(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CMTUseCountedObject@VCDXGISwapPool@@@@SAXPEAV1@@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x55f64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyFence@CDXGISwapPool@@QEAAXXZ
pub unsafe fn CDXGISwapPool_DestroyFence(this: *mut CDXGISwapPool) -> () {
    let address = crate::resolve(0x55fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapPool_GetParent(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetResourceParent@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapPool_GetResourceParent(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Present@CDXGISwapPool@@UEAAJIPEBQEAUIDXGISwapBuffer@@I0PEBUtagPOINT@@0PEBUtagRECT@@@Z
pub unsafe fn CDXGISwapPool_Present(this: *mut CDXGISwapPool, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x560f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentValidate@CDXGISwapPool@@QEAAXIPEBQEAUIDXGISwapBuffer@@I0PEBUtagPOINT@@0PEBUtagRECT@@@Z
pub unsafe fn CDXGISwapPool_PresentValidate(this: *mut CDXGISwapPool, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x568c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_QueryInterface(this: *mut CMTUseCountedObject_class_CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RectFits@@YA_NAEBUtagRECT@@II@Z
pub unsafe fn RectFits(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> bool {
    let address = crate::resolve(0x56b58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_Release(this: *mut CMTUseCountedObject_class_CDXGISwapPool) -> u32 {
    let address = crate::resolve(0x56b90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CSwapBuffer@@UEAAKXZ
pub unsafe fn CSwapBuffer_Release(this: *mut CSwapBuffer) -> u32 {
    let address = crate::resolve(0x56ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSwapBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CDXGISwapPool@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGISwapPool_SetPrivateDataInterface(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CDXGISwapPool@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapPool_UCQueryInterface(this: *mut CDXGISwapPool, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_UCReleaseUse(this: *mut CMTUseCountedObject_class_CDXGISwapPool) -> u32 {
    let address = crate::resolve(0x56eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CDelegatingUseCountedObject@VCD3D12Resource@@@@QEAA@PEAXAEBUTConstructorArgs@CD3D12Resource@@PEAUID3D12LayeredDevice@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_CDelegatingUseCountedObject_class_CD3D12Resource(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57164);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CUseCountedObject@VCD3D12Resource@@@@QEAA@PEAXAEBUTConstructorArgs@CD3D12Resource@@PEAUID3D12LayeredDevice@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_CUseCountedObject_class_CD3D12Resource(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x571f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CD3D12Device@@QEAA@AEBUTConstructorArgs@0@@Z
pub unsafe fn CD3D12Device_CD3D12Device(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x572d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CD3D12Resource@@QEAA@AEBUTConstructorArgs@0@PEAUID3D12LayeredDevice@@@Z
pub unsafe fn CD3D12Resource_CD3D12Resource(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x575b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CD3DX11ON12_RESOURCE_DESC_FROM11@@QEAA@AEBUD3D11_TEXTURE2D_DESC@@@Z
pub unsafe fn CD3DX11ON12_RESOURCE_DESC_FROM11_CD3DX11ON12_RESOURCE_DESC_FROM11(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x576f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAA@XZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_CDelegatingUseCountedObject_class_CD3D12Resource_2(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> () {
    let address = crate::resolve(0x577d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CUseCountedObject@VCD3D12Resource@@@@UEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_CUseCountedObject_class_CD3D12Resource_2(this: *mut CUseCountedObject_class_CD3D12Resource) -> () {
    let address = crate::resolve(0x57800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CD3D12Device@@QEAA@XZ
pub unsafe fn CD3D12Device_CD3D12Device_2(this: *mut CD3D12Device) -> () {
    let address = crate::resolve(0x57838);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CD3D12Resource@@QEAA@XZ
pub unsafe fn CD3D12Resource_CD3D12Resource_2(this: *mut CD3D12Resource) -> () {
    let address = crate::resolve(0x57a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CUseCountedObject@VCD3D12Resource@@@@QEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CUseCountedObject_class_CD3D12Resource__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x57ae8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CUseCountedObject@VCD3D12Resource@@@@QEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CUseCountedObject_class_CD3D12Resource__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x57b04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ObjectLock@CD3D12Device@@QEAA@XZ
pub unsafe fn CD3D12Device_ObjectLock_ObjectLock(this: *mut CD3D12Device_ObjectLock) -> () {
    let address = crate::resolve(0x57bb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device_ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAPEAXI@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_vector_deleting_destructor(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x57bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAPEAXI@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_scalar_deleting_destructor(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x57bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CUseCountedObject@VCD3D12Resource@@@@UEAAPEAXI@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_vector_deleting_destructor(this: *mut CUseCountedObject_class_CD3D12Resource, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x57c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CUseCountedObject@VCD3D12Resource@@@@UEAAPEAXI@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_scalar_deleting_destructor(this: *mut CUseCountedObject_class_CD3D12Resource, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x57c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Acquire@CD3D12Resource@@QEAAXXZ
pub unsafe fn CD3D12Resource_Acquire(this: *mut CD3D12Resource) -> () {
    let address = crate::resolve(0x57c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_AcquireResource(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_AddRef(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x57ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_AddRef(this: *mut CUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x57d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustPresentLimitSemaphore@CD3D12Device@@AEAAXI@Z
pub unsafe fn CD3D12Device_AdjustPresentLimitSemaphore(this: *mut CD3D12Device, p0: u32) -> () {
    let address = crate::resolve(0x57d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CloseAndSubmitCommandList@CD3D12Device@@AEAAXXZ
pub unsafe fn CD3D12Device_CloseAndSubmitCommandList(this: *mut CD3D12Device) -> () {
    let address = crate::resolve(0x58108);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CommandListSubmitted@CD3D12Device@@AEAAXXZ
pub unsafe fn CD3D12Device_CommandListSubmitted(this: *mut CD3D12Device) -> () {
    let address = crate::resolve(0x58224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUID3D12LayeredDevice@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x583f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUID3D12LayeredDevice@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x584e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z
pub unsafe fn CD3D12Resource_CreateSharedHandle(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x585c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEAPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_CreateSurfaceInternal(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSurfaceInternalExtended@CD3D12Device@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_CreateSurfaceInternalExtended(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x586ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyTrackedFence@CD3D12Device@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@@Z
pub unsafe fn CD3D12Device_DestroyTrackedFence(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x590d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@CD3D12Device@@UEAAHI@Z
pub unsafe fn CD3D12Device_Flush(this: *mut CD3D12Device, p0: u32) -> i32 {
    let address = crate::resolve(0x59330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z
pub unsafe fn CD3D12Device_GetDesc(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x593b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CD3D12Resource_GetDesc(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Resource_GetDevice(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x594e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ
pub unsafe fn CD3D12Device_GetDeviceRemovedReason(this: *mut CD3D12Device) -> i32 {
    let address = crate::resolve(0x59540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ
pub unsafe fn CD3D12Device_GetFlipExSemaphoreHandle(this: *mut CD3D12Device) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x59580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Resource_GetParent(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CD3D12Resource_GetPrivateData(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InitCommandList@CD3D12Device@@AEAAXXZ
pub unsafe fn CD3D12Device_InitCommandList(this: *mut CD3D12Device) -> () {
    let address = crate::resolve(0x5975c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Device_OpenSharedResource1(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x599a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Device_OpenSharedResource(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z
pub unsafe fn CD3D12Device_Present(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentExtended@CD3D12Device@@QEAAJPEBUDXGI_PRESENTSURFACE@@PEBQEAUIDXGIResource@@IPEAU3@PEAXIIPEAHPEAI@Z
pub unsafe fn CD3D12Device_PresentExtended(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59bac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_QueryInterface(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_QueryInterface(this: *mut CUseCountedObject_class_CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_Release(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x5a330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_Release(this: *mut CUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x5a370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseSurfaces@CD3D12Device@@QEAAXPEBQEAUIDXGIResource@@IPEAU2@@Z
pub unsafe fn CD3D12Device_ReleaseSurfaces(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5a450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReturnCreatedResource@CD3D12Device@@AEAAJJPEAUIUnknown@@PEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@_NAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Device_ReturnCreatedResource(this: *mut CD3D12Device, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: bool, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a66c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_SetDisplayMode(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a7a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CD3D12Resource_SetPrivateData(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CD3D12Resource_SetPrivateDataInterface(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a8d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_UCAddUse(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x5a930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CUseCountedObject@VCD3D12Resource@@@@SAXPEAV1@@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5a970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_UCDestroy(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> () {
    let address = crate::resolve(0x5a970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCDestroy(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x5a9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChain_UCDestroy(this: *mut CMTUseCountedObject_class_CDXGISwapChain) -> () {
    let address = crate::resolve(0x5a9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapPool_UCDestroy(this: *mut CMTUseCountedObject_class_CDXGISwapPool) -> () {
    let address = crate::resolve(0x5a9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapPool) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_UCDestroy(this: *mut CUseCountedObject_class_CD3D12Resource) -> () {
    let address = crate::resolve(0x5a9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_UCReleaseUse(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x5a9c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_UCReleaseUse(this: *mut CUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x5aa00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGILightweightDevice@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_CComObject_class_CDXGILightweightDevice(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5aaf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIIndirectSwapChain@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CDXGIIndirectSwapChain_CDXGIIndirectSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5abbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GDI_THUNKS@@QEAA@XZ
pub unsafe fn GDI_THUNKS_GDI_THUNKS() -> () {
    let address = crate::resolve(0x5ac94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_CComObject_class_CDXGILightweightDevice_2(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> () {
    let address = crate::resolve(0x5ae14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x5ae8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIOutputDuplication@@QEAA@XZ
pub unsafe fn CDXGIOutputDuplication_CDXGIOutputDuplication(this: *mut CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x5ae8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ADAPTER_HANDLE@@QEAA@XZ
pub unsafe fn ADAPTER_HANDLE_ADAPTER_HANDLE(this: *mut ADAPTER_HANDLE) -> () {
    let address = crate::resolve(0x5aec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ADAPTER_HANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIIndirectSwapChain@@QEAA@XZ
pub unsafe fn CDXGIIndirectSwapChain_CDXGIIndirectSwapChain_2(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x5af08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGILightweightDevice@@IEAA@XZ
pub unsafe fn CDXGILightweightDevice_CDXGILightweightDevice(this: *mut CDXGILightweightDevice) -> () {
    let address = crate::resolve(0x5afd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DEVICE_HANDLE@@QEAA@XZ
pub unsafe fn DEVICE_HANDLE_DEVICE_HANDLE(this: *mut DEVICE_HANDLE) -> () {
    let address = crate::resolve(0x5b0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEVICE_HANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5b140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5b140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_AcquireBuffer(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CopyTo@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAJPEAPEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_CopyTo(this: *mut ATL_CComPtrBase_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIResource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDXGIIndirectSwapChain@@AEAAXPEBU_SECURITY_ATTRIBUTES@@KPEBGKPEAPEAUIDXGIResource@@PEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_Create(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5b29c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateForAdapter@CDXGILightweightDevice@@SAXPEAUIDXGIAdapter@@PEAPEAUIDXGILightweightDevice@@@Z
pub unsafe fn CDXGILightweightDevice_CreateForAdapter(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5b528);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGILightweightDevice@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b63c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGICreateLightweightDeviceForAdapter@@YAJPEAUIDXGIAdapter@@PEAPEAUIDXGILightweightDevice@@@Z
pub unsafe fn DXGICreateLightweightDeviceForAdapter(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b8d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGIIndirectSwapChain@@QEAAXAEBUTConstructorArgs@1@@Z
pub unsafe fn CDXGIIndirectSwapChain_FinalConstruct(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5b92c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIIndirectSwapChain@@QEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_FinalRelease(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x5ba40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FlushDevice@CDXGIIndirectSwapChain@@AEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_FlushDevice(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x5bb1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ
pub unsafe fn CDXGILightweightDevice_GetDeviceRemovedReason(this: *mut CDXGILightweightDevice) -> i32 {
    let address = crate::resolve(0x5bbc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z
pub unsafe fn CDXGIIndirectSwapChain_GetGlobalMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bc70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z
pub unsafe fn CDXGIIndirectSwapChain_GetMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bc90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMetaDataInternal@CDXGIIndirectSwapChain@@AEAAJIPEAXPEAI_N@Z
pub unsafe fn CDXGIIndirectSwapChain_GetMetaDataInternal(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool) -> i32 {
    let address = crate::resolve(0x5bcac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain_GetDevice(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetDevice(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapPool_GetDevice(this: *mut CDXGISwapPool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapPool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@?QIDXGIIndirectSwapChain@@CDXGIIndirectSwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain__IDXGIIndirectSwapChain_GetParent(this: *mut CDXGIIndirectSwapChain__IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain__IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bde0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bde0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bde0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HResultFromNT@CDXGIIndirectSwapChain@@CAJJ@Z
pub unsafe fn CDXGIIndirectSwapChain_HResultFromNT(p0: i32) -> i32 {
    let address = crate::resolve(0x5bee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitThunks@CDXGIIndirectSwapChain@@AEAAJXZ
pub unsafe fn CDXGIIndirectSwapChain_InitThunks(this: *mut CDXGIIndirectSwapChain) -> i32 {
    let address = crate::resolve(0x5bf50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Open@CDXGIIndirectSwapChain@@AEAAXPEAXKHPEBG0K@Z
pub unsafe fn CDXGIIndirectSwapChain_Open(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32) -> () {
    let address = crate::resolve(0x5c070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_QueryInterface(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_Release(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 {
    let address = crate::resolve(0x5c330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c3d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_ReleaseBuffer(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c4b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetForOutput@CDXGIIndirectSwapChain@@QEAAJPEAUIDXGIOutput@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIIndirectSwapChain_SetForOutput(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c528);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_SetGlobalMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMetaData@CDXGIIndirectSwapChain@@QEAAJIPEAX_N@Z
pub unsafe fn CDXGIIndirectSwapChain_SetMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> i32 {
    let address = crate::resolve(0x5c5e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_UCQueryInterface(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainDDAEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChainDWM1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainDDAEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x5c6ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainEvent_2(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x5c7cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCoreWindowEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCoreWindowEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x5c8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForHwndEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForHwndEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x5c988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnderlyingHwnd@@YAPEAUHWND__@@PEAUIUnknown@@@Z
pub unsafe fn GetUnderlyingHwnd(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ca60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

