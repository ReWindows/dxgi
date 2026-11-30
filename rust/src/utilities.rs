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

    /// Method | PE Export | ABI __cdecl | ?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z
    #[link_name = "?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z"]
    pub fn CD3D12Resource_CreateSubresourceSurface(this: *mut CD3D12Resource, p0: u32, p1: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetContextResolver@CD3D12Device@@UEAAJPEAPEAX@Z
    #[link_name = "?GetContextResolver@CD3D12Device@@UEAAJPEAPEAX@Z"]
    pub fn CD3D12Device_GetContextResolver(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z
    #[link_name = "?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetDDIHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z
    #[link_name = "?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z"]
    pub fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetDDIHandle(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetPrimaryDesc@CD3D12Resource@@UEAAJPEAXPEA_K@Z
    #[link_name = "?GetPrimaryDesc@CD3D12Resource@@UEAAJPEAXPEA_K@Z"]
    pub fn CD3D12Resource_GetPrimaryDesc(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32;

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

    /// Method | PE Export | ABI __cdecl | ?Map@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z
    #[link_name = "?Map@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z"]
    pub fn CD3D12Device_Map(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32;

    /// Method | PE Export | ABI __cdecl | ?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z
    #[link_name = "?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z"]
    pub fn CD3D12Resource_Map(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: u32) -> i32;

    /// Method | PE Export | ABI __cdecl | ?PresentMultiplaneOverlay@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z
    #[link_name = "?PresentMultiplaneOverlay@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z"]
    pub fn CD3D12Device_PresentMultiplaneOverlay(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32;

    /// Method | PE Export | ABI __cdecl | ?QueryScanoutCaps@CD3D12Device@@UEAAJPEAUIDXGIResource@@IIIPEAW4DXGI_INTERNAL_SCANOUT_FLAGS@@@Z
    #[link_name = "?QueryScanoutCaps@CD3D12Device@@UEAAJPEAUIDXGIResource@@IIIPEAW4DXGI_INTERNAL_SCANOUT_FLAGS@@@Z"]
    pub fn CD3D12Device_QueryScanoutCaps(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z
    #[link_name = "?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z"]
    pub fn CD3D12Device_SetDisplayMode(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z
    #[link_name = "?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z"]
    pub fn CD3D12Resource_SetEvictionPriority(this: *mut CD3D12Resource, p0: u32) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?SetFrontBufferRenderingMode@CDXGISwapChain@@UEAAJH@Z
    #[link_name = "?SetFrontBufferRenderingMode@CDXGISwapChain@@UEAAJH@Z"]
    pub fn CDXGISwapChain_SetFrontBufferRenderingMode(this: *mut CDXGISwapChain, p0: i32) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?SetHardwareProtection@CD3D12Device@@UEAAJPEAUIDXGIResource@@H@Z
    #[link_name = "?SetHardwareProtection@CD3D12Device@@UEAAJPEAUIDXGIResource@@H@Z"]
    pub fn CD3D12Device_SetHardwareProtection(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: i32) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?SetSwapChainInternal@CD3D12Resource@@UEAAJPEAUIDXGISwapChainInternal@@@Z
    #[link_name = "?SetSwapChainInternal@CD3D12Resource@@UEAAJPEAUIDXGISwapChainInternal@@@Z"]
    pub fn CD3D12Resource_SetSwapChainInternal(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void) -> i32;

    /// Method | PE Export | ABI __cdecl | ?Unmap@CD3D12Resource@@UEAAJXZ
    #[link_name = "?Unmap@CD3D12Resource@@UEAAJXZ"]
    pub fn CD3D12Resource_Unmap(this: *mut CD3D12Resource) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetCurrentBackBufferIndex@CDXGISwapChainDWMLegacy@@UEAAIXZ
    #[link_name = "?GetCurrentBackBufferIndex@CDXGISwapChainDWMLegacy@@UEAAIXZ"]
    pub fn CDXGISwapChainDWMLegacy_GetCurrentBackBufferIndex(this: *mut CDXGISwapChainDWMLegacy) -> u32;

    /// Accessor | PE Export | ABI __cdecl | ?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ
    #[link_name = "?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ"]
    pub fn CDXGIAdapter_GetRdpAdapter(this: *mut CDXGIAdapter) -> *mut ::core::ffi::c_void;

    /// Accessor | PE Export | ABI __cdecl | ?GetSharedHandleInternal@CD3D12Resource@@UEAAPEAXXZ
    #[link_name = "?GetSharedHandleInternal@CD3D12Resource@@UEAAPEAXXZ"]
    pub fn CD3D12Resource_GetSharedHandleInternal(this: *mut CD3D12Resource) -> *mut ::core::ffi::c_void;

    /// Accessor | PE Export | ABI __cdecl | ?IsDCOutstanding@CD3D12Resource@@UEAAHXZ
    #[link_name = "?IsDCOutstanding@CD3D12Resource@@UEAAHXZ"]
    pub fn CD3D12Resource_IsDCOutstanding(this: *mut CD3D12Resource) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?IsMaximumFrameLatencyReached@CD3D12Device@@UEAAHI@Z
    #[link_name = "?IsMaximumFrameLatencyReached@CD3D12Device@@UEAAHI@Z"]
    pub fn CD3D12Device_IsMaximumFrameLatencyReached(this: *mut CD3D12Device, p0: u32) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"]
    pub fn CDelegatingUseCountedObject_class_CD3D12Resource_LUCCompleteLayerConstruction(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJXZ"]
    pub fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_LUCCompleteLayerConstruction(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ"]
    pub fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_LUCCompleteLayerConstruction(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJXZ"]
    pub fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_LUCCompleteLayerConstruction(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJXZ"]
    pub fn CUseCountedObject_class_CD3D12Fence_LUCCompleteLayerConstruction(this: *mut CUseCountedObject_class_CD3D12Fence) -> i32;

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

    /// Method | PE Export | ABI __cdecl | ?SupportsOverlays@CDXGIHMDEmulatedOutput@@UEAAHXZ
    #[link_name = "?SupportsOverlays@CDXGIHMDEmulatedOutput@@UEAAHXZ"]
    pub fn CDXGIHMDEmulatedOutput_SupportsOverlays(this: *mut CDXGIHMDEmulatedOutput) -> i32;

    /// CFunc | PE Export | ABI __cdecl | ?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z
    #[link_name = "?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z"]
    pub fn DXGIDumpJournal(p0: *mut ::core::ffi::c_void) -> ();

    /// CFunc | PE Export | ABI __cdecl | ?UpdateHMDEmulationStatus@@YAJ_N@Z
    #[link_name = "?UpdateHMDEmulationStatus@@YAJ_N@Z"]
    pub fn UpdateHMDEmulationStatus(p0: bool) -> i32;

}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGISwapChainApplicationClass@@QEAAXAEBUTConstructorArgs@CDXGISwapChain@@@Z
pub unsafe fn CDXGISwapChainApplicationClass_FinalConstruct(this: *mut CDXGISwapChainApplicationClass, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1388);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainApplicationClass, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x13f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x13f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x13f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x1454);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@QEAA@PEAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_CMTUseCountedObject_class_CDXGISwapChainApplicationClass(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x147c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_QueryInterface(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Present@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_Present(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x15e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z
pub unsafe fn DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp_Validate(p0: u32) -> bool {
    let address = crate::resolve(0x1750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipPresentToDWM@CDXGISwapChain@@IEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IIAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@@Z
pub unsafe fn CDXGISwapChain_FlipPresentToDWM(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipPresentCore@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAJXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_FlipPresentCore(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> i32 {
    let address = crate::resolve(0x2320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipPresentHandleTransform@CDXGISwapChain@@IEAAXAEAU_D3DKMT_FLIPMODEL_PRESENTHISTORYTOKEN@@@Z
pub unsafe fn CDXGISwapChain_FlipPresentHandleTransform(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x261c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddUse@?$unique_usecntptr@UIDXGIFenceInternal@@@@AEAAXPEAUIDXGIFenceInternal@@@Z
pub unsafe fn unique_usecntptr_struct_IDXGIFenceInternal_AddUse(this: *mut unique_usecntptr_struct_IDXGIFenceInternal, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2708);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_usecntptr_struct_IDXGIFenceInternal, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_Release(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> u32 {
    let address = crate::resolve(0x3240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ
pub unsafe fn CDXGISwapChain_GetFrameLatencyWaitableObject(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChain_AcquireBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x3410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_AddRef(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> u32 {
    let address = crate::resolve(0x3500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_AddRef(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> u32 {
    let address = crate::resolve(0x3500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x35d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?HRESULTFromNTSTATUS@@YAJJ@Z
pub unsafe fn HRESULTFromNTSTATUS(p0: i32) -> i32 {
    let address = crate::resolve(0x3614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsMedia(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktopWithKernel@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktopWithKernel(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z
pub unsafe fn CDXGISwapChain_CheckDirectFlipSupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsWindowedStereoEnabled(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x39c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@StereoModuleData@@QEAAXPEA_N0@Z
pub unsafe fn StereoModuleData_Init(this: *mut StereoModuleData, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?EvalAvailability@StereoModuleData@@QEAAXXZ
pub unsafe fn StereoModuleData_EvalAvailability(this: *mut StereoModuleData) -> () {
    let address = crate::resolve(0x3b2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetMaximumFrameLatency(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x3ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LogSetMaximumFrameLatency@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@II@Z
pub unsafe fn CDXGITelemetryHelper_LogSetMaximumFrameLatency(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0x4058);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterHardwareContentProtectionTeardownStatusEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIAdapter_RegisterHardwareContentProtectionTeardownStatusEvent(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x43b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForCompositionSurfaceHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCompositionSurfaceHandleEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCompositionSurfaceHandleEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x4648);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?ValidateSwapChainSource@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUSWAP_CHAIN_CREATION_SOURCE@@@Z
pub unsafe fn CDXGIFactory_ValidateSwapChainSource(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4744);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z
pub unsafe fn CDXGISwapChain_CheckPresentDurationSupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn CDXGISwapChain_SetMatrixTransform(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?isfinitematrix@@YA_NAEBUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn isfinitematrix(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x49ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSourceSize@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SetSourceSize(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z
pub unsafe fn CDXGISwapChain_GetMaximumFrameLatency(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDirectFlipSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAUIDXGIResource@@PEAH@Z
pub unsafe fn CDXGISwapChainDWMLegacy_CheckDirectFlipSupport(this: *mut CDXGISwapChainDWMLegacy, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SupportsOverlays@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_SupportsOverlays(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x4d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDeviceFlipExSemaphoreHandle@CDXGISwapChain@@QEAAPEAXXZ
pub unsafe fn CDXGISwapChain_GetDeviceFlipExSemaphoreHandle(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4dcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreatePresentLimitSemaphore@@YAJPEAPEAX@Z
pub unsafe fn CreatePresentLimitSemaphore(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckFlipRedirected@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_CheckFlipRedirected(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x4ed8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckHardwareCompositionSupport@CDXGIOutput@@UEAAJPEAI@Z
pub unsafe fn CDXGIOutput_CheckHardwareCompositionSupport(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DuplicateHandleSameAccess@@YAJPEAXPEAPEAX@Z
pub unsafe fn DuplicateHandleSameAccess(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ
pub unsafe fn CDXGIBaseAdapter_GetPrimaryVidPnSourceId(this: *mut CDXGIBaseAdapter) -> u32 {
    let address = crate::resolve(0x5370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetStereoCaps@CDXGIOutput@@UEAAJPEAK@Z
pub unsafe fn CDXGIOutput_GetStereoCaps(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsHwndBinding@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsHwndBinding(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x5610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AutomaticUnsychronizedFlips@CDXGISwapChain@@IEBA_NXZ
pub unsafe fn CDXGISwapChain_AutomaticUnsychronizedFlips(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x56a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainValidate@CDXGIFactory@@IEAAXPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@_NPEAPEAX@Z
pub unsafe fn CDXGIFactory_CreateSwapChainValidate(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0HybridInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_HybridInfo_HybridInfo() -> () {
    let address = crate::resolve(0x5b08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGISwapChain@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CDXGISwapChain_CDXGISwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5cf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDestructionNotifier@@QEAA@XZ
pub unsafe fn CDestructionNotifier_CDestructionNotifier() -> () {
    let address = crate::resolve(0x6544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterSwapChainInGlobalModule@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_RegisterSwapChainInGlobalModule(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x65c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@UID3D12LifetimeTracker@@@ATL@@IEAA@PEAUID3D12LifetimeTracker@@@Z
pub unsafe fn ATL_CComPtrBase_struct_ID3D12LifetimeTracker_CComPtrBase_struct_ID3D12LifetimeTracker(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x678c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@UIDXGILightweightDevice@@@ATL@@IEAA@PEAUIDXGILightweightDevice@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGILightweightDevice_CComPtrBase_struct_IDXGILightweightDevice(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x678c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@UIDXGIResource@@@ATL@@IEAA@PEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_CComPtrBase_struct_IDXGIResource(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x678c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@VCDXGIAdapter@@@ATL@@IEAA@PEAVCDXGIAdapter@@@Z
pub unsafe fn ATL_CComPtrBase_class_CDXGIAdapter_CComPtrBase_class_CDXGIAdapter(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x678c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtrBase@VCDXGIOutput@@@ATL@@IEAA@PEAVCDXGIOutput@@@Z
pub unsafe fn ATL_CComPtrBase_class_CDXGIOutput_CComPtrBase_class_CDXGIOutput(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x678c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MaximizedWindowedModeFullscreenEnabled@@YA_NAEBUSAdapterDesc@@PEAVCDXGIFactory@@PEBU_LUID@@@Z
pub unsafe fn MaximizedWindowedModeFullscreenEnabled(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x67c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?MaximizedWindowedModeFullscreenEnabled@CModule@@QEBA_NAEBUSAdapterDesc@@_N@Z
pub unsafe fn CModule_MaximizedWindowedModeFullscreenEnabled(this: *const CModule, p0: *mut ::core::ffi::c_void, p1: bool) -> bool {
    let address = crate::resolve(0x6814);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CModule, *mut ::core::ffi::c_void, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MaximizedWindowedModeFullscreenEnabledForGameDVR@CModule@@QEBA_NAEBUSAdapterDesc@@_N@Z
pub unsafe fn CModule_MaximizedWindowedModeFullscreenEnabledForGameDVR(this: *const CModule, p0: *mut ::core::ffi::c_void, p1: bool) -> bool {
    let address = crate::resolve(0x6848);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CModule, *mut ::core::ffi::c_void, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMaximizedWindowedSwapEffectTransitionEnabled@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsMaximizedWindowedSwapEffectTransitionEnabled(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x690c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryInterfaceTest@@YA_NPEAUIUnknown@@AEBU_GUID@@@Z
pub unsafe fn QueryInterfaceTest(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x6b18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4_SetPrivateDataHelper(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x6b6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterOcclusionStatus@CDXGIFactory@@UEAAXK@Z
pub unsafe fn CDXGIFactory_UnregisterOcclusionStatus(this: *mut CDXGIFactory, p0: u32) -> () {
    let address = crate::resolve(0x6dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterOcclusionStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIFactory_RegisterOcclusionStatusEvent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x6ee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterEvent@NotificationRegistry@@QEAAJPEAX_NPEAK@Z
pub unsafe fn NotificationRegistry_RegisterEvent(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: bool, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertNotificationRecord@NotificationRegistry@@AEAAJPEAUNotificationRecord@1@_NAEAK@Z
pub unsafe fn NotificationRegistry_InsertNotificationRecord(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: bool, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Dupe@NotificationRecord@NotificationRegistry@@QEAA_NXZ
pub unsafe fn NotificationRegistry_NotificationRecord_Dupe(this: *mut NotificationRegistry_NotificationRecord) -> bool {
    let address = crate::resolve(0x7134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry_NotificationRecord) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsStereoEnabled@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsStereoEnabled(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x7510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?NotifyAll@NotificationRegistry@@QEBAXXZ
pub unsafe fn NotificationRegistry_NotifyAll(this: *const NotificationRegistry) -> () {
    let address = crate::resolve(0x7634);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Notify@NotificationRecord@NotificationRegistry@@QEBA_NXZ
pub unsafe fn NotificationRegistry_NotificationRecord_Notify(this: *const NotificationRegistry_NotificationRecord) -> bool {
    let address = crate::resolve(0x766c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry_NotificationRecord) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAA@AEAVCComCriticalSection@1@_N@Z
pub unsafe fn ATL_CComCritSecLock_class_ATL__CComCriticalSection_CComCritSecLock_class_ATL__CComCriticalSection(p0: *mut ::core::ffi::c_void, p1: bool) -> () {
    let address = crate::resolve(0x76b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConfigValueFromBuffer@@YAIPEBXK@Z
pub unsafe fn GetConfigValueFromBuffer(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x771c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetStereoConfigDefaultValue@@YAIXZ
pub unsafe fn GetStereoConfigDefaultValue() -> u32 {
    let address = crate::resolve(0x7738);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?Init@OcclusionModuleData@@QEAAXXZ
pub unsafe fn OcclusionModuleData_Init(this: *mut OcclusionModuleData) -> () {
    let address = crate::resolve(0x7fec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OcclusionModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unregister@NotificationRegistry@@QEAAJK@Z
pub unsafe fn NotificationRegistry_Unregister(this: *mut NotificationRegistry, p0: u32) -> i32 {
    let address = crate::resolve(0x8054);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_CLazyModule(this: *mut CLazyModule) -> () {
    let address = crate::resolve(0x8100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl@@YAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_SetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x848c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPrivateData@@QEAA@XZ
pub unsafe fn CPrivateData_CPrivateData(this: *mut CPrivateData) -> () {
    let address = crate::resolve(0x8644);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPrivateData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CPrivateData@@QEAA@AEBV0@@Z
pub unsafe fn CPrivateData_CPrivateData_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x8a48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Set@CPrivateData@@IEAAXPEBXII@Z
pub unsafe fn CPrivateData_Set(this: *mut CPrivateData, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0x8a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPrivateData, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?4UIDXGIFactory1@@@?$CComPtr@UIUnknown@@@ATL@@QEAAPEAUIUnknown@@AEBV?$CComPtr@UIDXGIFactory1@@@1@@Z
pub unsafe fn ATL_CComPtr_struct_IUnknown_operator__struct_IDXGIFactory1(this: *mut ATL_CComPtr_struct_IUnknown, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x8cc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUnknown, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlComQIPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@AEBU_GUID@@@Z
pub unsafe fn ATL_AtlComQIPtrAssign(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x8d24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl2@@YAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl2(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?attach@UniqueHMODULE@@QEAAXPEAUHINSTANCE__@@@Z
pub unsafe fn UniqueHMODULE_attach(this: *mut UniqueHMODULE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x8e54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut UniqueHMODULE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_MakeWindowAssociation@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_MakeWindowAssociation_CETWEvent_IDXGIFactory_MakeWindowAssociation(this: *mut CETWEvent_IDXGIFactory_MakeWindowAssociation) -> () {
    let address = crate::resolve(0x8e88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_MakeWindowAssociation) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWindowAssociation@CDXGIFactory@@UEAAJPEAUHWND__@@I@Z
pub unsafe fn CDXGIFactory_MakeWindowAssociation(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x8ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMultiSession0@@YAHXZ
pub unsafe fn IsMultiSession0() -> i32 {
    let address = crate::resolve(0x9050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ??$BinaryCompatValue@$0BP@@@YA_NAEAY0BP@$$CBD_N1@Z
pub unsafe fn BinaryCompatValue_31(p0: *mut ::core::ffi::c_void, p1: bool, p2: bool) -> bool {
    let address = crate::resolve(0x908c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, bool) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenAppRegKey@@YAPEAUHKEY__@@PEBD@Z
pub unsafe fn OpenAppRegKey(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x90c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindAppRegKey@@YA_NPEBDPEADPEA_KPEA_N0I@Z
pub unsafe fn FindAppRegKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32) -> bool {
    let address = crate::resolve(0x9180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetModuleInfo@@YA_NPEADPEA_K1@Z
pub unsafe fn GetModuleInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x929c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z
pub unsafe fn CModule_RecordJournalImpl(this: *mut CModule, p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x9420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_CLazyModule_2() -> () {
    let address = crate::resolve(0x95d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoesProcessHaveAnyAdapterBlockList@@YAHXZ
pub unsafe fn DoesProcessHaveAnyAdapterBlockList() -> i32 {
    let address = crate::resolve(0x9790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDWORDWatch@CRegistryWatcher@@QEAAJPEAUHKEY__@@PEBD1_NP6AX2KPEAX@Z3@Z
pub unsafe fn CRegistryWatcher_SetDWORDWatch(this: *mut CRegistryWatcher, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRegistryWatcher, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Cleanup@CRegistryWatcher@@AEAAXXZ
pub unsafe fn CRegistryWatcher_Cleanup(this: *mut CRegistryWatcher) -> () {
    let address = crate::resolve(0x997c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRegistryWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIFactory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIFactory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x99c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIFactory@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIFactory, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x99c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x99f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIFactory@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CComObject_class_CDXGIFactory(this: *mut ATL_CComObject_class_CDXGIFactory) -> () {
    let address = crate::resolve(0x9a34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareInfoForTelemetry@EnumAdapterByGpuPreferenceInfo@@QEAAJXZ
pub unsafe fn EnumAdapterByGpuPreferenceInfo_PrepareInfoForTelemetry(this: *mut EnumAdapterByGpuPreferenceInfo) -> i32 {
    let address = crate::resolve(0x9b1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut EnumAdapterByGpuPreferenceInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsEnabled@?$CTelemetryThrottler@$01@@QEAA_NI@Z
pub unsafe fn CTelemetryThrottler_2_IsEnabled(this: *mut CTelemetryThrottler_2, p0: u32) -> bool {
    let address = crate::resolve(0x9be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTelemetryThrottler_2, u32) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ClearAdapters@CDXGIFactory@@AEAAXP6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z
pub unsafe fn CDXGIFactory_ClearAdapters(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_FinalRelease(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x9da8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIFactory@@QEAA@XZ
pub unsafe fn CDXGIFactory_CDXGIFactory(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0xa030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7_CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7) -> () {
    let address = crate::resolve(0xa260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGKernelEnumeration@@QEAA@XZ
pub unsafe fn CDXGKernelEnumeration_CDXGKernelEnumeration() -> () {
    let address = crate::resolve(0xa314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlWinModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlWinModule_CAtlWinModule() -> () {
    let address = crate::resolve(0xa354);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlComModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlComModule_CAtlComModule() -> () {
    let address = crate::resolve(0xa3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CAtlBaseModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlBaseModule_CAtlBaseModule() -> () {
    let address = crate::resolve(0xa444);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z
pub unsafe fn CDXGIOutput_GetDesc(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalGetAdapterDesc@CDXGIBaseAdapter@@QEAAAEBUSAdapterDesc@@XZ
pub unsafe fn CDXGIBaseAdapter_InternalGetAdapterDesc(this: *mut CDXGIBaseAdapter) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xa530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xa560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xa560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIOutput@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CComObject_class_CDXGIOutput(this: *mut ATL_CComObject_class_CDXGIOutput) -> () {
    let address = crate::resolve(0xa5b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIOutput@@QEAAXXZ
pub unsafe fn CDXGIOutput_FinalRelease(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0xa6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveOutput@CDXGIAdapter@@QEAAXPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_RemoveOutput(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xa700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryActualImpl1@@YAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CreateDXGIFactoryActualImpl1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsModernApp@@YAHXZ
pub unsafe fn IsModernApp() -> i32 {
    let address = crate::resolve(0xa860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?CompatValueImpl@@YAHPEBDPEA_K_N@Z
pub unsafe fn CompatValueImpl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> i32 {
    let address = crate::resolve(0xa8ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIOutput@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIOutput@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_CComObject_class_CDXGIOutput_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xa9b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIOutput@@QEAA@XZ
pub unsafe fn CDXGIOutput_CDXGIOutput() -> () {
    let address = crate::resolve(0xaa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsProcessDWM@@YAHXZ
pub unsafe fn IsProcessDWM() -> i32 {
    let address = crate::resolve(0xab50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateDXGIFactoryImpl@@YAJIPEAPEAUIDXGIFactory1@@@Z
pub unsafe fn CreateDXGIFactoryImpl(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xac0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIFactory@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CComObject_class_CDXGIFactory_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xad28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIFactory@@QEAA@XZ
pub unsafe fn CDXGIFactory_CDXGIFactory_2() -> () {
    let address = crate::resolve(0xae10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIFactory@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CComCriticalSection@ATL@@QEAAJXZ
pub unsafe fn ATL_CComCriticalSection_Init(this: *mut ATL_CComCriticalSection) -> i32 {
    let address = crate::resolve(0xb0d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComCriticalSection) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGIFactory@@QEAAJXZ
pub unsafe fn CDXGIFactory_FinalConstruct(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0xb100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Initialize@CDXGIFactory@@QEAAJI@Z
pub unsafe fn CDXGIFactory_Initialize(this: *mut CDXGIFactory, p0: u32) -> i32 {
    let address = crate::resolve(0xb4f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ
pub unsafe fn CModule_QueryMaximizedWindowedFullscreen(this: *mut CModule) -> () {
    let address = crate::resolve(0xb710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAppCompatString@@YAHPEA_KPEAD_N@Z
pub unsafe fn GetAppCompatString(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> i32 {
    let address = crate::resolve(0xbb10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SampleAdapters@CDXGIFactory@@QEAAJXZ
pub unsafe fn CDXGIFactory_SampleAdapters(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0xbcdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIAdapter@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xbe90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIAdapter@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xbe90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z
pub unsafe fn CDXGIFactory_EnumAdapters1(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xc050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapterImpl@CDXGIFactory@@QEAAJIPEAPEAUIDXGIAdapter1@@_N@Z
pub unsafe fn CDXGIFactory_EnumAdapterImpl(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> i32 {
    let address = crate::resolve(0xc060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenAdapter@CDXGIAdapter@@IEAAXXZ
pub unsafe fn CDXGIAdapter_OpenAdapter(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0xc4a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LoadThunks@CDXGIBaseAdapter@@IEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_LoadThunks(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0xc550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIAdapter@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xca80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4) -> () {
    let address = crate::resolve(0xcd08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIAdapter@@QEAAXXZ
pub unsafe fn CDXGIAdapter_FinalRelease(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0xcdec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIBaseAdapter@@QEAAXXZ
pub unsafe fn CDXGIBaseAdapter_FinalRelease(this: *mut CDXGIBaseAdapter) -> () {
    let address = crate::resolve(0xcee4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Destroy@CDestructionNotifier@@QEAAXXZ
pub unsafe fn CDestructionNotifier_Destroy(this: *mut CDestructionNotifier) -> () {
    let address = crate::resolve(0xcfd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4SAdapterDesc@@QEAAAEAU0@$$QEAU0@@Z
pub unsafe fn SAdapterDesc_operator(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xd260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@$$QEAU0@@Z
pub unsafe fn SAdapterDesc_SAdapterDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xd494);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SampleAdaptersWorker@CDXGIFactory@@AEAAJP6AJPEBU_D3DKMT_CLOSEADAPTER@@@ZP6AJPEBU_D3DKMT_ENUMADAPTERS2@@@ZP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZPEAPEAX@Z
pub unsafe fn CDXGIFactory_SampleAdaptersWorker(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xda00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CModule@@QEAA@XZ
pub unsafe fn CModule_CModule() -> () {
    let address = crate::resolve(0xdfe4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatistics(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xe260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsDWM(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xe7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@AEBU0@@Z
pub unsafe fn SAdapterDesc_SAdapterDesc_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SAdapterDesc@@QEAA@PEAU_D3DKMT_ADAPTERINFO@@AEBUUserPreferredAdapterId@@_NP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZKK@Z
pub unsafe fn SAdapterDesc_SAdapterDesc_3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> () {
    let address = crate::resolve(0xede0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SOutputDesc@@QEAA@PEAU_DISPLAYCONFIG_GET_DISPLAY_INFO@@_N1@Z
pub unsafe fn SOutputDesc_SOutputDesc(p0: *mut ::core::ffi::c_void, p1: bool, p2: bool) -> () {
    let address = crate::resolve(0xf2c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FillInDesc@SAdapterDesc@@AEAAXAEBU_DISPLAYCONFIG_GET_DISPLAY_INFO@@AEBU_D3DKMT_ADAPTERINFO@@P6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@Z@Z
pub unsafe fn SAdapterDesc_FillInDesc(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xf530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?NTStatusToHResult@@YAJJ@Z
pub unsafe fn NTStatusToHResult(p0: i32) -> i32 {
    let address = crate::resolve(0xfa20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputsImpl@CDXGIAdapter@@IEAAJIIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputsImpl(this: *mut CDXGIAdapter, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xff14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?NumOutputs@CDXGIAdapter@@QEAAII@Z
pub unsafe fn CDXGIAdapter_NumOutputs(this: *mut CDXGIAdapter, p0: u32) -> u32 {
    let address = crate::resolve(0x10120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSoftware@SAdapterDesc@@QEBA_NXZ
pub unsafe fn SAdapterDesc_IsSoftware(this: *const SAdapterDesc) -> bool {
    let address = crate::resolve(0x101e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const SAdapterDesc) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterAndSourceInfo@@YAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z
pub unsafe fn GetAdapterAndSourceInfo(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustEnumForHybrid@?$CAdjustEnumForHybrid@UCDXGIFactoryWrapper@@@@QEAAXXZ
pub unsafe fn CAdjustEnumForHybrid_struct_CDXGIFactoryWrapper_AdjustEnumForHybrid(this: *mut CAdjustEnumForHybrid_struct_CDXGIFactoryWrapper) -> () {
    let address = crate::resolve(0x102c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CAdjustEnumForHybrid_struct_CDXGIFactoryWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeRef@CDXGIOutput@@QEAAXAEBUSOutputDesc@@PEAVCDXGIAdapter@@@Z
pub unsafe fn CDXGIOutput_TakeRef(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputs@CDXGIAdapter@@UEAAJIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputs(this: *mut CDXGIAdapter, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckInterfaceSupport@CDXGIAdapter@@UEAAJAEBU_GUID@@PEAT_LARGE_INTEGER@@@Z
pub unsafe fn CDXGIAdapter_CheckInterfaceSupport(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x115b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z
pub unsafe fn InlineIsEqualGUID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIAdapter_CheckInterfaceSupport@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIAdapter_CheckInterfaceSupport_CETWEvent_IDXGIAdapter_CheckInterfaceSupport(this: *mut CETWEvent_IDXGIAdapter_CheckInterfaceSupport) -> () {
    let address = crate::resolve(0x117b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIAdapter_CheckInterfaceSupport) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ExecuteObjectMain@CAtlComModule@ATL@@QEAAX_N@Z
pub unsafe fn ATL_CAtlComModule_ExecuteObjectMain(this: *mut ATL_CAtlComModule, p0: bool) -> () {
    let address = crate::resolve(0x1198c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlComModule, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIAdapter_EnumOutputs2(this: *mut CDXGIAdapter, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x119d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDriverUpdateInProgress@CDXGIBaseAdapter@@QEAAJAEA_N@Z
pub unsafe fn CDXGIBaseAdapter_IsDriverUpdateInProgress(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11c4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z
pub unsafe fn CDXGIAdapter_CloseKernelHandle(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCapsInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@PEAHPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z
pub unsafe fn CDXGIOutput_GetMultiplaneOverlayCapsInternal(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIMutexInSeparateThread@@QEAA@XZ
pub unsafe fn CDXGIMutexInSeparateThread_CDXGIMutexInSeparateThread(this: *mut CDXGIMutexInSeparateThread) -> () {
    let address = crate::resolve(0x12554);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyMutex@CDXGIMutexInSeparateThread@@QEAAXXZ
pub unsafe fn CDXGIMutexInSeparateThread_DestroyMutex(this: *mut CDXGIMutexInSeparateThread) -> () {
    let address = crate::resolve(0x1258c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAXXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_CleanupThread(this: *mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> () {
    let address = crate::resolve(0x125b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CModule@@UEAA@XZ
pub unsafe fn CModule_CModule_2(this: *mut CModule) -> () {
    let address = crate::resolve(0x12604);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DllMainInt@CModule@@QEAAHPEAUHINSTANCE__@@KPEAX@Z
pub unsafe fn CModule_DllMainInt(this: *mut CModule, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x126a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Register@CTelemetryHelper@@UEAAJXZ
pub unsafe fn CTelemetryHelper_Register(this: *mut CTelemetryHelper) -> i32 {
    let address = crate::resolve(0x12ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTelemetryHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_StagingConfig_QueryFeatureState@@YAHPEAUwil_details_StagingConfig@@PEAUwil_FeatureState@@IH@Z
pub unsafe fn wil_details_StagingConfig_QueryFeatureState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: i32) -> i32 {
    let address = crate::resolve(0x137f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_RtlStagingConfig_QueryFeatureState@@YAHPEAUwil_FeatureState@@IHPEAH@Z
pub unsafe fn wil_RtlStagingConfig_QueryFeatureState(p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x139fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_RtlRegisterFeatureConfigurationChangeNotification@@YAJP6AXPEAX@Z0PEA_KPEAPEAX@Z
pub unsafe fn wil_details_RtlRegisterFeatureConfigurationChangeNotification(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13b64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_NtQueryWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBU__WIL__WNF_TYPE_ID@@PEBXPEAKPEAX3@Z
pub unsafe fn wil_details_NtQueryWnfStateData(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13d54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ
pub unsafe fn wil_details_GetNtDllModuleHandle() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x13e34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_aa194dc0bf891154933407eb98fb868a>@@CAXPEAX@Z
pub unsafe fn lambda_aa194dc0bf891154933407eb98fb868a_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x14dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CAXPEAX@Z
pub unsafe fn lambda_152aa9d2a3a0648fa2fa7fcef514b376_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x14de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DriverSupportsKernelOverlayCaps@CDXGIOutput@@QEAA_NXZ
pub unsafe fn CDXGIOutput_DriverSupportsKernelOverlayCaps(this: *mut CDXGIOutput) -> bool {
    let address = crate::resolve(0x150fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMPOAllowed@CDXGIOutput@@QEAA_NXZ
pub unsafe fn CDXGIOutput_IsMPOAllowed(this: *mut CDXGIOutput) -> bool {
    let address = crate::resolve(0x151a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DeInit@AdapterEnumModuleData@@QEAAXXZ
pub unsafe fn AdapterEnumModuleData_DeInit(this: *mut AdapterEnumModuleData) -> () {
    let address = crate::resolve(0x1528c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AdapterEnumModuleData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z
pub unsafe fn CDXGIOutput_GetMultiplaneOverlayCaps(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHudSupported@CDXGIOutput@@QEBAX_N@Z
pub unsafe fn CDXGIOutput_SetHudSupported(this: *const CDXGIOutput, p0: bool) -> () {
    let address = crate::resolve(0x15adc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIOutput, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRemoteXddmOutput@CDXGIOutput@@QEAA_NXZ
pub unsafe fn CDXGIOutput_IsRemoteXddmOutput(this: *mut CDXGIOutput) -> bool {
    let address = crate::resolve(0x15b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyFullscreenProxy@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyFullscreenProxy(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x15c5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyWindowedProxy@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyWindowedProxy(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x15c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxiesAndActivateFlip@CDXGISwapChain@@IEAAXPEBI_N1@Z
pub unsafe fn CDXGISwapChain_CreateProxiesAndActivateFlip(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool, p2: bool) -> () {
    let address = crate::resolve(0x15cdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIndirectDisplay@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsIndirectDisplay(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x16010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowedInternal@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsWindowedInternal(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x1605c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMaximizedWindowedFullscreenEnabled@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsMaximizedWindowedFullscreenEnabled(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x16088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateBuffers@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBIPEBQEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_CreateBuffers(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x160bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChain_PresentDWM(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: u32) -> i32 {
    let address = crate::resolve(0x167d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentImpl@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_PresentImpl(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentImplCore@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@AEAUPresentResultActions@1@@Z
pub unsafe fn CDXGISwapChain_PresentImplCore(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16b00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ??$IsFlipModel@$0A@@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsFlipModel_0(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x19980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ValidatePresent@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@PEAUIDXGIResource@@AEA_N@Z
pub unsafe fn CDXGISwapChain_ValidatePresent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x199c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?ComposePartialPresentation@CDXGISwapChain@@QEAAJAEAU_D3DKMT_DIRTYREGIONS@@KAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@@Z
pub unsafe fn CDXGISwapChain_ComposePartialPresentation(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GameConfigStore@@QEAA@XZ
pub unsafe fn GameConfigStore_GameConfigStore() -> () {
    let address = crate::resolve(0x19e4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIThrowFailure@@YAXJ@Z
pub unsafe fn DXGIThrowFailure(p0: i32) -> () {
    let address = crate::resolve(0x19f04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IHKAAAE@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid_142213124___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x19f1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSurfaceInternalExtended@CDXGISwapChain@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@_N@Z
pub unsafe fn CDXGISwapChain_CreateSurfaceInternalExtended(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: u32, p6: u32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: bool) -> i32 {
    let address = crate::resolve(0x19f3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentFullscreenFlip@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@0IIPEAU_D3DKMT_PRESENT@@@Z
pub unsafe fn CDXGISwapChain_PresentFullscreenFlip(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?BindToDwm@CDXGISwapChain@@IEAAJXZ
pub unsafe fn CDXGISwapChain_BindToDwm(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x1a1a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UseProxyFlipCore@CDXGISwapChain@@AEAA_NPEBVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn CDXGISwapChain_UseProxyFlipCore(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1a8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D11Device@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11Device_CComPtr_struct_ID3D11Device(this: *mut ATL_CComPtr_struct_ID3D11Device) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D11Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D11On12ResourceInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11On12ResourceInternal_CComPtr_struct_ID3D11On12ResourceInternal(this: *mut ATL_CComPtr_struct_ID3D11On12ResourceInternal) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D11On12ResourceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandAllocator@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandAllocator_CComPtr_struct_ID3D12CommandAllocator(this: *mut ATL_CComPtr_struct_ID3D12CommandAllocator) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandAllocator) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandQueuePresent_RS5@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueuePresent_RS5_CComPtr_struct_ID3D12CommandQueuePresent_RS5(this: *mut ATL_CComPtr_struct_ID3D12CommandQueuePresent_RS5) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandQueuePresent_RS5) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12DebugDeviceInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12DebugDeviceInternal_CComPtr_struct_ID3D12DebugDeviceInternal(this: *mut ATL_CComPtr_struct_ID3D12DebugDeviceInternal) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12DebugDeviceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Device5@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Device5_CComPtr_struct_ID3D12Device5(this: *mut ATL_CComPtr_struct_ID3D12Device5) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Device5) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Device@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Device_CComPtr_struct_ID3D12Device(this: *mut ATL_CComPtr_struct_ID3D12Device) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12DeviceChild@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12DeviceChild_CComPtr_struct_ID3D12DeviceChild(this: *mut ATL_CComPtr_struct_ID3D12DeviceChild) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12DeviceChild) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12DeviceDriverDetails_RS5@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12DeviceDriverDetails_RS5_CComPtr_struct_ID3D12DeviceDriverDetails_RS5(this: *mut ATL_CComPtr_struct_ID3D12DeviceDriverDetails_RS5) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12DeviceDriverDetails_RS5) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Fence@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Fence_CComPtr_struct_ID3D12Fence(this: *mut ATL_CComPtr_struct_ID3D12Fence) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Fence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12LifetimeTracker@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12LifetimeTracker_CComPtr_struct_ID3D12LifetimeTracker(this: *mut ATL_CComPtr_struct_ID3D12LifetimeTracker) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12LifetimeTracker) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Object@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Object_CComPtr_struct_ID3D12Object(this: *mut ATL_CComPtr_struct_ID3D12Object) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Object) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12Resource@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12Resource_CComPtr_struct_ID3D12Resource(this: *mut ATL_CComPtr_struct_ID3D12Resource) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapter1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapter1_CComPtr_struct_IDXGIAdapter1(this: *mut ATL_CComPtr_struct_IDXGIAdapter1) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapter1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapter@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapter_CComPtr_struct_IDXGIAdapter(this: *mut ATL_CComPtr_struct_IDXGIAdapter) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIAdapterInternal2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIAdapterInternal2_CComPtr_struct_IDXGIAdapterInternal2(this: *mut ATL_CComPtr_struct_IDXGIAdapterInternal2) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIAdapterInternal2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDevice2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDevice2_CComPtr_struct_IDXGIDevice2(this: *mut ATL_CComPtr_struct_IDXGIDevice2) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDevice2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDevice_CComPtr_struct_IDXGIDevice(this: *mut ATL_CComPtr_struct_IDXGIDevice) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIDeviceInternal3@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIDeviceInternal3_CComPtr_struct_IDXGIDeviceInternal3(this: *mut ATL_CComPtr_struct_IDXGIDeviceInternal3) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIDeviceInternal3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIFactory1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIFactory1_CComPtr_struct_IDXGIFactory1(this: *mut ATL_CComPtr_struct_IDXGIFactory1) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIFactory1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIFactory@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIFactory_CComPtr_struct_IDXGIFactory(this: *mut ATL_CComPtr_struct_IDXGIFactory) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIFenceInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIFenceInternal_CComPtr_struct_IDXGIFenceInternal(this: *mut ATL_CComPtr_struct_IDXGIFenceInternal) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIFenceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIIndirectSwapChain@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIIndirectSwapChain_CComPtr_struct_IDXGIIndirectSwapChain(this: *mut ATL_CComPtr_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIKeyedMutex@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIKeyedMutex_CComPtr_struct_IDXGIKeyedMutex(this: *mut ATL_CComPtr_struct_IDXGIKeyedMutex) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIKeyedMutex) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGILightweightDevice@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGILightweightDevice_CComPtr_struct_IDXGILightweightDevice(this: *mut ATL_CComPtr_struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIObject@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIObject_CComPtr_struct_IDXGIObject(this: *mut ATL_CComPtr_struct_IDXGIObject) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIObject) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIOutput@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIOutput_CComPtr_struct_IDXGIOutput(this: *mut ATL_CComPtr_struct_IDXGIOutput) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIOutputDuplication@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIOutputDuplication_CComPtr_struct_IDXGIOutputDuplication(this: *mut ATL_CComPtr_struct_IDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResource1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResource1_CComPtr_struct_IDXGIResource1(this: *mut ATL_CComPtr_struct_IDXGIResource1) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResource1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResourceInternal2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResourceInternal2_CComPtr_struct_IDXGIResourceInternal2(this: *mut ATL_CComPtr_struct_IDXGIResourceInternal2) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResourceInternal2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResourceInternal@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResourceInternal_CComPtr_struct_IDXGIResourceInternal(this: *mut ATL_CComPtr_struct_IDXGIResourceInternal) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResourceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISurface@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISurface_CComPtr_struct_IDXGISurface(this: *mut ATL_CComPtr_struct_IDXGISurface) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISwapChain@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISwapChain_CComPtr_struct_IDXGISwapChain(this: *mut ATL_CComPtr_struct_IDXGISwapChain) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGISwapChainDWM1@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGISwapChainDWM1_CComPtr_struct_IDXGISwapChainDWM1(this: *mut ATL_CComPtr_struct_IDXGISwapChainDWM1) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGISwapChainDWM1) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIEmulatedFullScreenManager@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IEmulatedFullScreenManager_CComPtr_struct_IEmulatedFullScreenManager(this: *mut ATL_CComPtr_struct_IEmulatedFullScreenManager) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IEmulatedFullScreenManager) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UILockOwner@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ILockOwner_CComPtr_struct_ILockOwner(this: *mut ATL_CComPtr_struct_ILockOwner) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ILockOwner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUnknown@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUnknown_CComPtr_struct_IUnknown(this: *mut ATL_CComPtr_struct_IUnknown) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUnknown) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUseCounted2@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted2_CComPtr_struct_IUseCounted2(this: *mut ATL_CComPtr_struct_IUseCounted2) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUseCounted2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIUseCounted@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IUseCounted_CComPtr_struct_IUseCounted(this: *mut ATL_CComPtr_struct_IUseCounted) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IUseCounted) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCD3D12Device@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CD3D12Device_CComPtr_class_CD3D12Device(this: *mut ATL_CComPtr_class_CD3D12Device) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CD3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCDXGIAdapter@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CDXGIAdapter_CComPtr_class_CDXGIAdapter(this: *mut ATL_CComPtr_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCDXGIFactory@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CDXGIFactory_CComPtr_class_CDXGIFactory(this: *mut ATL_CComPtr_class_CDXGIFactory) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VCDXGIOutput@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CDXGIOutput_CComPtr_class_CDXGIOutput(this: *mut ATL_CComPtr_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@VIWarpPrivateAPI@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_IWarpPrivateAPI_CComPtr_class_IWarpPrivateAPI(this: *mut ATL_CComPtr_class_IWarpPrivateAPI) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_IWarpPrivateAPI) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtrEx@VCDXGIOutput@@@@QEAA@XZ
pub unsafe fn CComPtrEx_class_CDXGIOutput_CComPtrEx_class_CDXGIOutput(this: *mut CComPtrEx_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x1a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComPtrEx_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InitDirectFlip@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_InitDirectFlip(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x1a9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHybridCrossAdapterFlip@CDXGISwapChain@@AEAAJ_NAEBU_LUID@@@Z
pub unsafe fn CDXGISwapChain_SetHybridCrossAdapterFlip(this: *mut CDXGISwapChain, p0: bool, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1abc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateAdditionalBackBuffer@CDXGISwapChain@@IEAAXPEBI@Z
pub unsafe fn CDXGISwapChain_CreateAdditionalBackBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ac20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertSwapChain@CLazyModule@@QEAAJPEAVCDXGISwapChain@@@Z
pub unsafe fn CLazyModule_InsertSwapChain(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ad30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitializeSwapChainDeviceState@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_InitializeSwapChainDeviceState(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x1ae00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RetrieveKMTHandle@@YAIPEAUIUnknown@@@Z
pub unsafe fn RetrieveKMTHandle(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x1aeac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertSwapChain@CDXGIFactory@@QEAAXPEAVCDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_InsertSwapChain(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1af50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitializeSwapChainState@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z
pub unsafe fn CDXGISwapChain_InitializeSwapChainState(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1afd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIBaseAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC@@@Z
pub unsafe fn CDXGIBaseAdapter_GetDesc(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_CreateSwapChainImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b8d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?New@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@SAPEAV1@PEAVCDXGISwapChain@@PEAVCDXGIFactory@@P6AX10@Z@Z
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_New(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1bbe4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetBuffer(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1bc70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsYUVSwapChain@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsYUVSwapChain(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x1bdd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BlitOcclusionWarn@CLazyModule@@QEAAXPEAVCDXGIFactory@@@Z
pub unsafe fn CLazyModule_BlitOcclusionWarn(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1bdf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z
pub unsafe fn CDXGISwapChain_GetLastPresentCount(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1be80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlInternalQueryInterface@ATL@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@1@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_AtlInternalQueryInterface(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1bf30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSyncRefreshCountWaitTarget@CDXGIOutput@@UEAAJI@Z
pub unsafe fn CDXGIOutput_SetSyncRefreshCountWaitTarget(this: *mut CDXGIOutput, p0: u32) -> i32 {
    let address = crate::resolve(0x1c090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_AddRef(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x1c340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_Release(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x1c3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBackBufferImplicitRotationCount@CDXGISwapChain@@UEAAIXZ
pub unsafe fn CDXGISwapChain_GetBackBufferImplicitRotationCount(this: *mut CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x1c400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentDWM@CDXGISwapChainDWMLegacy@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z
pub unsafe fn CDXGISwapChainDWMLegacy_PresentDWM(this: *mut CDXGISwapChainDWMLegacy, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: u32) -> i32 {
    let address = crate::resolve(0x1c480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, u32, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?WaitForVBlank@CDXGIOutput@@UEAAJXZ
pub unsafe fn CDXGIOutput_WaitForVBlank(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x1c500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@CLockedFactoryChild@@UEAAXXZ
pub unsafe fn CLockedFactoryChild_TakeLock(this: *mut CLockedFactoryChild) -> () {
    let address = crate::resolve(0x1c5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedFactoryChild) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_TakeLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x1c5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIOutput_TakeLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x1c5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeLock@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_TakeLock(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x1c5e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_ReleaseLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () {
    let address = crate::resolve(0x1c600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWM@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetFrameStatisticsDWM(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1c620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLastPresentCount@CDXGISwapChainDWMLegacy@@UEAAJPEAI@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetLastPresentCount(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCurrent@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_IsCurrent(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x1d7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBackBufferImplicitRotationCount@CDXGISwapChainDWMLegacy@@UEAAIXZ
pub unsafe fn CDXGISwapChainDWMLegacy_GetBackBufferImplicitRotationCount(this: *mut CDXGISwapChainDWMLegacy) -> u32 {
    let address = crate::resolve(0x1d880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc3@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC3@@@Z
pub unsafe fn CDXGIAdapter_GetDesc3(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_ReleaseLock(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x1db50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1db70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatistics@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetFrameStatistics(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1dc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z
pub unsafe fn CDXGIOutput_GetDesc1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1dc50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDescImpl@CDXGIOutput@@AEAAJAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC1@@@Z
pub unsafe fn CDXGIOutput_GetDescImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1dccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDescImplFromGDI@CDXGIOutput@@AEAAXAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC1@@@Z
pub unsafe fn CDXGIOutput_GetDescImplFromGDI(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ddec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_QueryInterface(this: *mut ATL_CComObject_class_CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_Release(this: *mut ATL_CComObject_class_CDXGIAdapter) -> u32 {
    let address = crate::resolve(0x1e150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC1@@@Z
pub unsafe fn CDXGIAdapter_GetDesc1(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e1e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_IsWARP(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0x1e4b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z
pub unsafe fn CDXGIOutput_GetDesc_2(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e9d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_Release(this: *mut ATL_CComObject_class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x1eae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@CLockedFactoryChild@@UEAAXXZ
pub unsafe fn CLockedFactoryChild_ReleaseLock(this: *mut CLockedFactoryChild) -> () {
    let address = crate::resolve(0x1f110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedFactoryChild) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRemoteDevice@@YAHXZ
pub unsafe fn IsRemoteDevice() -> i32 {
    let address = crate::resolve(0x1f12c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?EnsureRemoteCachedResultIsUptodate@@YAXXZ
pub unsafe fn EnsureRemoteCachedResultIsUptodate() -> () {
    let address = crate::resolve(0x1f160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_Release(this: *mut ATL_CComObject_class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x1f2a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetKernelCachedGpuPreference@@YAJAEAU_D3DKMT_HYBRID_LIST@@AEAW4GENERAL_GPU_PREFERENCE@@P6AXJPEBD2H@Z@Z
pub unsafe fn SetKernelCachedGpuPreference(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f324);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetKernelCachedGpuPreference@@YAJAEAU_D3DKMT_HYBRID_LIST@@AEAW4GENERAL_GPU_PREFERENCE@@P6AXJPEBD2H@Z@Z
pub unsafe fn GetKernelCachedGpuPreference(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSoftwareAdapter@CDXGIFactory@@UEAAJPEAUHINSTANCE__@@PEAPEAUIDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_CreateSoftwareAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_CreateSoftwareAdapter@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_CreateSoftwareAdapter_CETWEvent_IDXGIFactory_CreateSoftwareAdapter(this: *mut CETWEvent_IDXGIFactory_CreateSoftwareAdapter) -> () {
    let address = crate::resolve(0x1f628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_CreateSoftwareAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRef@@YA_NPEAUHINSTANCE__@@@Z
pub unsafe fn IsRef(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1f660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindBasicRender@CDXGIFactory@@AEAAXAEAI@Z
pub unsafe fn CDXGIFactory_FindBasicRender(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1f6d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWARPOrRef@@YA_NPEAUHINSTANCE__@@@Z
pub unsafe fn IsWARPOrRef(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1f730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIFactory_QueryInterface(this: *mut ATL_CComObject_class_CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumAdapters@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter@@@Z
pub unsafe fn CDXGIFactory_EnumAdapters(this: *mut CDXGIFactory, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_EnumAdapters@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_EnumAdapters_CETWEvent_IDXGIFactory_EnumAdapters(this: *mut CETWEvent_IDXGIFactory_EnumAdapters) -> () {
    let address = crate::resolve(0x1f9d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_EnumAdapters) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z
pub unsafe fn CDXGIAdapter_GetDesc2(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fa10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenKernelHandle@CDXGIAdapter@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGIAdapter_OpenKernelHandle(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fb80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIBaseAdapter_GetParent(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fc20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlWinModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlWinModule_CAtlWinModule_2(this: *mut ATL_CAtlWinModule) -> () {
    let address = crate::resolve(0x1fcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlWinModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveAll@?$CSimpleArray@GV?$CSimpleArrayEqualHelper@G@ATL@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short_RemoveAll(this: *mut ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short) -> () {
    let address = crate::resolve(0x1fd2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@UEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z
pub unsafe fn CDXGKernelEnumeration_DisplayConfigGetDeviceInfo(this: *mut CDXGKernelEnumeration, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGKernelEnumeration, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGITelemetryHelper@@QEAA@XZ
pub unsafe fn CDXGITelemetryHelper_CDXGITelemetryHelper() -> () {
    let address = crate::resolve(0x1fdd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryDxgGameConfigStoreGPropHonorFSEWinCompat@@YA_NPEAUIGameConfigStore@ExecutionModel@@_N@Z
pub unsafe fn QueryDxgGameConfigStoreGPropHonorFSEWinCompat(p0: *mut ::core::ffi::c_void, p1: bool) -> bool {
    let address = crate::resolve(0x1fe80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutput_QueryInterface(this: *mut ATL_CComObject_class_CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GameConfigStore@@QEAA@XZ
pub unsafe fn GameConfigStore_GameConfigStore_2(this: *mut GameConfigStore) -> () {
    let address = crate::resolve(0x20000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GameConfigStore) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UID3D12CommandAllocator@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandAllocator_CComPtr_struct_ID3D12CommandAllocator_2() -> () {
    let address = crate::resolve(0x20080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueue_CComPtr_struct_ID3D12CommandQueue() -> () {
    let address = crate::resolve(0x20080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UID3D12DeviceChild@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12DeviceChild_CComPtr_struct_ID3D12DeviceChild_2() -> () {
    let address = crate::resolve(0x20080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIDXGIKeyedMutex@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIKeyedMutex_CComPtr_struct_IDXGIKeyedMutex_2() -> () {
    let address = crate::resolve(0x20080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComPtr@UIDXGIResource@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResource_CComPtr_struct_IDXGIResource() -> () {
    let address = crate::resolve(0x20080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$unique_usecntptr@UIDXGIResource@@@@QEAA@XZ
pub unsafe fn unique_usecntptr_struct_IDXGIResource_unique_usecntptr_struct_IDXGIResource() -> () {
    let address = crate::resolve(0x20080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SafeHANDLE@@QEAA@XZ
pub unsafe fn SafeHANDLE_SafeHANDLE() -> () {
    let address = crate::resolve(0x20080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlComModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlComModule_CAtlComModule_2(this: *mut ATL_CAtlComModule) -> () {
    let address = crate::resolve(0x200e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlComModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z
pub unsafe fn CDXGISwapChain_GetDesc(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetDesc@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetDesc_CETWEvent_IDXGISwapChain_GetDesc(this: *mut CETWEvent_IDXGISwapChain_GetDesc) -> () {
    let address = crate::resolve(0x202d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetDesc) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x20310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetMultiplaneOverlayCaps(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z
pub unsafe fn CDXGISwapChain_GetMultiplaneOverlayCaps(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Unlock@ObjectLock@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAXXZ
pub unsafe fn CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock_Unlock(this: *mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () {
    let address = crate::resolve(0x20390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CAtlBaseModule@ATL@@QEAA@XZ
pub unsafe fn ATL_CAtlBaseModule_CAtlBaseModule_2(this: *mut ATL_CAtlBaseModule) -> () {
    let address = crate::resolve(0x203c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlBaseModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseDatabase@SdbHelper@@QEAAXXZ
pub unsafe fn SdbHelper_ReleaseDatabase(this: *mut SdbHelper) -> () {
    let address = crate::resolve(0x20408);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SdbHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Close@SafeHANDLE@@QEAAXXZ
pub unsafe fn SafeHANDLE_Close(this: *mut SafeHANDLE) -> () {
    let address = crate::resolve(0x2042c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeHANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1UniqueHMODULE@@QEAA@XZ
pub unsafe fn UniqueHMODULE_UniqueHMODULE(this: *mut UniqueHMODULE) -> () {
    let address = crate::resolve(0x2048c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut UniqueHMODULE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InitializeSwapChainBuffers@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z
pub unsafe fn CDXGISwapChain_InitializeSwapChainBuffers(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2061c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetBlitParameters@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_ResetBlitParameters(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x206b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?reset@?$unique_usecntptr@UIDXGIFenceInternal@@@@QEAAXPEAUIDXGIFenceInternal@@@Z
pub unsafe fn unique_usecntptr_struct_IDXGIFenceInternal_reset(this: *mut unique_usecntptr_struct_IDXGIFenceInternal, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2072c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_usecntptr_struct_IDXGIFenceInternal, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1WindowClass@@QEAA@XZ
pub unsafe fn WindowClass_WindowClass(this: *mut WindowClass) -> () {
    let address = crate::resolve(0x20774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut WindowClass) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InitializeSwapChainCompositionState@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_InitializeSwapChainCompositionState(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x2079c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCompositionBinding@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsCompositionBinding(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x207d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlComPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@@Z
pub unsafe fn ATL_AtlComPtrAssign(this: *mut ATL, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MaximizedWindowedSwapEffectTransition@CModule@@QEBA_NAEBUSAdapterDesc@@_N@Z
pub unsafe fn CModule_MaximizedWindowedSwapEffectTransition(this: *const CModule, p0: *mut ::core::ffi::c_void, p1: bool) -> bool {
    let address = crate::resolve(0x20864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CModule, *mut ::core::ffi::c_void, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_UCAddUse(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x20910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LogSwapChainCreationEvent@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_LogSwapChainCreationEvent(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x20934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIOutput_GetParent(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InitializeSwapChainWindowState@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_InitializeSwapChainWindowState(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x209c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObjectRootEx@VCComMultiThreadModelNoCS@ATL@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComObjectRootEx_class_ATL__CComMultiThreadModelNoCS_CComObjectRootEx_class_ATL__CComMultiThreadModelNoCS(this: *mut ATL_CComObjectRootEx_class_ATL__CComMultiThreadModelNoCS) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObjectRootEx_class_ATL__CComMultiThreadModelNoCS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CUseCountedObjectRootEx@UILockOwner@@@@QEAA@XZ
pub unsafe fn CUseCountedObjectRootEx_struct_ILockOwner_CUseCountedObjectRootEx_struct_ILockOwner(this: *mut CUseCountedObjectRootEx_struct_ILockOwner) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObjectRootEx_struct_ILockOwner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIEnumeratedMode@@QEAA@XZ
pub unsafe fn CDXGIEnumeratedMode_CDXGIEnumeratedMode(this: *mut CDXGIEnumeratedMode) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIEnumeratedMode) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIModeDesc@@QEAA@XZ
pub unsafe fn CDXGIModeDesc_CDXGIModeDesc(this: *mut CDXGIModeDesc) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIModeDesc) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SGuid@@QEAA@XZ
pub unsafe fn SGuid_SGuid(this: *mut SGuid) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SGuid) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DeviceCompletedHWNDFullscreenTransition@CD3D12Device@@UEAAXXZ
pub unsafe fn CD3D12Device_DeviceCompletedHWNDFullscreenTransition(this: *mut CD3D12Device) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_LUCBeginLayerDestruction(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LUCBeginLayerDestruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_LUCBeginLayerDestruction(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_LUCBeginLayerDestruction(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_LUCBeginLayerDestruction(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ
pub unsafe fn CUseCountedObject_class_CD3D12Fence_LUCBeginLayerDestruction(this: *mut CUseCountedObject_class_CD3D12Fence) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_LUCBeginLayerDestruction(this: *mut CUseCountedObject_class_CD3D12Resource) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_ReleaseResource(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTransitionalPrimaryResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_SetTransitionalPrimaryResource(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CD3D12Fence@@UEAAXXZ
pub unsafe fn CD3D12Fence_UCBreakCyclicReferences(this: *mut CD3D12Fence) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Fence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CD3D12Resource@@UEAAXXZ
pub unsafe fn CD3D12Resource_UCBreakCyclicReferences(this: *mut CD3D12Resource) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ
pub unsafe fn CPublicUseCountWatcher_UCDestroy(this: *mut CPublicUseCountWatcher) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CD3D12Fence@@UEAAXXZ
pub unsafe fn CD3D12Fence_UCEstablishCyclicReferences(this: *mut CD3D12Fence) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Fence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CD3D12Resource@@UEAAXXZ
pub unsafe fn CD3D12Resource_UCEstablishCyclicReferences(this: *mut CD3D12Resource) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unmap@CD3D12Device@@UEAAXPEAUIDXGIResource@@I@Z
pub unsafe fn CD3D12Device_Unmap(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Unmap@CSourceBitsDIBSection@@UEAAXXZ
pub unsafe fn CSourceBitsDIBSection_Unmap(this: *mut CSourceBitsDIBSection) -> () {
    let address = crate::resolve(0x20a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoUnbindFromDWM@@QEAA@XZ
pub unsafe fn AutoUnbindFromDWM_AutoUnbindFromDWM(this: *mut AutoUnbindFromDWM) -> () {
    let address = crate::resolve(0x20a3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoUnbindFromDWM) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z
pub unsafe fn CDXGIOutputDuplication_GetDesc(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIAdapter_AddRef(this: *mut ATL_CComObject_class_CDXGIAdapter) -> u32 {
    let address = crate::resolve(0x20ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIAdapter) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIFactory_AddRef(this: *mut ATL_CComObject_class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x20ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_AddRef(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> u32 {
    let address = crate::resolve(0x20ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_AddRef(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 {
    let address = crate::resolve(0x20ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutput_AddRef(this: *mut ATL_CComObject_class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x20ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_AddRef(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 {
    let address = crate::resolve(0x20ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z
pub unsafe fn CDXGIBaseAdapter_GetAdapterCapabilities(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetDevice(this: *mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetDevice(this: *mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z
pub unsafe fn CDXGIBaseAdapter_RetireUsage(this: *mut CDXGIBaseAdapter, p0: u32) -> () {
    let address = crate::resolve(0x20b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z
pub unsafe fn CDXGIBaseAdapter_SetAdapterCapabilities(this: *mut CDXGIBaseAdapter, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20b90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@CDXGIOutput@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIOutput_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CSourceBits@@UEAA@XZ
pub unsafe fn CSourceBits_CSourceBits(this: *mut CSourceBits) -> () {
    let address = crate::resolve(0x20c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_AddRef(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x20c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_AddRef(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x20c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CSourceBitsDIBSection_GetDesc(this: *mut CSourceBitsDIBSection, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHMonitor@CDXGIHMDEmulatedOutput@@UEAAPEAUHMONITOR__@@XZ
pub unsafe fn CDXGIHMDEmulatedOutput_GetHMonitor(this: *mut CDXGIHMDEmulatedOutput) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIHMDEmulatedOutput) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CSourceBitsDIBSection_Map(this: *mut CSourceBitsDIBSection, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLockCount@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_GetLockCount(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x20d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Lock@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_Lock(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x20d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_ShouldExitThread(this: *mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> bool {
    let address = crate::resolve(0x20d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unlock@CAtlModule@ATL@@UEAAJXZ
pub unsafe fn ATL_CAtlModule_Unlock(this: *mut ATL_CAtlModule) -> i32 {
    let address = crate::resolve(0x20d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CLockOwner@@UEAAKXZ
pub unsafe fn CLockOwner_AddRef(this: *mut CLockOwner) -> u32 {
    let address = crate::resolve(0x20d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockOwner) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBXPEAPEAU2@@Z
pub unsafe fn CDXGIFactory_CreateSwapPoolInternal(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetControllingUnknown@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAPEAUIUnknown@@XZ
pub unsafe fn CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_GetControllingUnknown(this: *mut CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetControllingUnknown@CDXGISwapChainApplicationClass@@UEAAPEAUIUnknown@@XZ
pub unsafe fn CDXGISwapChainApplicationClass_GetControllingUnknown(this: *mut CDXGISwapChainApplicationClass) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainApplicationClass) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCreationFlags@CDXGIFactory@@UEAAIXZ
pub unsafe fn CDXGIFactory_GetCreationFlags(this: *mut CDXGIFactory) -> u32 {
    let address = crate::resolve(0x20dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ
pub unsafe fn CDXGISwapChain_GetDFlipOutput(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetParent(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_GetParent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIFactory_GetVidPnSourceId(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x20e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_UCAddUse(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> u32 {
    let address = crate::resolve(0x20e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCAddUse(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x20e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_UCAddUse(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> u32 {
    let address = crate::resolve(0x20e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?_GetEntries@CDXGISwapChain@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ
pub unsafe fn CDXGISwapChain_GetEntries() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ??_FAutoHRGN@@QEAAXXZ
pub unsafe fn AutoHRGN_default_constructor_closure(this: *mut AutoHRGN) -> () {
    let address = crate::resolve(0x20e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$TComObject@VCD3D12Device@@@@UEAAKXZ
pub unsafe fn TComObject_class_CD3D12Device_AddRef(this: *mut TComObject_class_CD3D12Device) -> u32 {
    let address = crate::resolve(0x20ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z
pub unsafe fn CD3D12Device_CheckMultiplaneOverlaySupport(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z
pub unsafe fn CD3D12Device_GetHardwareProtectionCaps(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetPrivateFrameDuration(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x20f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHandle@CDXGIIndirectSwapChain@@UEAAPEAXXZ
pub unsafe fn CDXGIIndirectSwapChain_GetHandle(this: *mut CDXGIIndirectSwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ
pub unsafe fn CDXGILightweightDevice_GetKernelContextHandle(this: *mut CDXGILightweightDevice) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z
pub unsafe fn CD3D12Device_CheckPresentDurationSupport(this: *mut CD3D12Device, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEvictionPriority@CD3D12Resource@@UEAAJPEAI@Z
pub unsafe fn CD3D12Resource_GetEvictionPriority(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUsage@CD3D12Resource@@UEAAJPEAI@Z
pub unsafe fn CD3D12Resource_GetUsage(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z
pub unsafe fn CD3D12Resource_GetSharedHandle(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Fence_UCAddUse(this: *mut CUseCountedObject_class_CD3D12Fence) -> u32 {
    let address = crate::resolve(0x20fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_UCAddUse(this: *mut CUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x20fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z
pub unsafe fn CD3D12Resource_GetDDIHandle(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_vector_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x21010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_scalar_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x21010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> () {
    let address = crate::resolve(0x21044);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_FinalRelease(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x21168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWindowAssociation@CDXGISwapChain@@QEAAXI@Z
pub unsafe fn CDXGISwapChain_MakeWindowAssociation(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x213e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseOwnershipImpl@CDXGIOutput@@QEAAX_N@Z
pub unsafe fn CDXGIOutput_ReleaseOwnershipImpl(this: *mut CDXGIOutput, p0: bool) -> () {
    let address = crate::resolve(0x21428);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_ReleaseOwnership@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_ReleaseOwnership_CETWEvent_IDXGIOutput_ReleaseOwnership(this: *mut CETWEvent_IDXGIOutput_ReleaseOwnership) -> () {
    let address = crate::resolve(0x21594);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_ReleaseOwnership) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyFocusProxyWindow@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyFocusProxyWindow(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x215a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SendStatusTelemetry@CDXGISwapChain@@IEBAX_N@Z
pub unsafe fn CDXGISwapChain_SendStatusTelemetry(this: *const CDXGISwapChain, p0: bool) -> () {
    let address = crate::resolve(0x21644);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1HybridInfo@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_HybridInfo_HybridInfo_2(this: *mut CDXGISwapChain_HybridInfo) -> () {
    let address = crate::resolve(0x216f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_HybridInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CrossAdapterFence@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CrossAdapterFence_CrossAdapterFence(this: *mut CDXGISwapChain_CrossAdapterFence) -> () {
    let address = crate::resolve(0x21858);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CrossAdapterFence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDestructionNotifier@@QEAA@XZ
pub unsafe fn CDestructionNotifier_CDestructionNotifier_2(this: *mut CDestructionNotifier) -> () {
    let address = crate::resolve(0x218ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CDXGISwapChain_2(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x21988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$unique_usecntptr@UIDXGIResource@@@@QEAA@XZ
pub unsafe fn unique_usecntptr_struct_IDXGIResource_unique_usecntptr_struct_IDXGIResource_2(this: *mut unique_usecntptr_struct_IDXGIResource) -> () {
    let address = crate::resolve(0x21ba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_usecntptr_struct_IDXGIResource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy_Release(this: *mut ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy) -> u32 {
    let address = crate::resolve(0x21bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@QEAAPEAXI@Z
pub unsafe fn ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy_scalar_deleting_destructor(this: *mut ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x21c04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UIDXGIResource@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_IDXGIResource_CComPtr_struct_IDXGIResource_2(this: *mut ATL_CComPtr_struct_IDXGIResource) -> () {
    let address = crate::resolve(0x21c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_IDXGIResource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDwmVidPnOwnership@CDXGISwapChain@@UEAAJPEAH@Z
pub unsafe fn CDXGISwapChain_CheckDwmVidPnOwnership(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z
pub unsafe fn CDXGIOutput_WaitForVBlankOrObjects(this: *mut CDXGIOutput, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoHRGN@@QEAA@XZ
pub unsafe fn AutoHRGN_AutoHRGN(this: *mut AutoHRGN) -> () {
    let address = crate::resolve(0x21e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapChainDeath@CDXGIFactory@@SAXPEAV1@PEAVCDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_SwapChainDeath(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x21e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D12CommandQueue_CComPtr_struct_ID3D12CommandQueue_2(this: *mut ATL_CComPtr_struct_ID3D12CommandQueue) -> () {
    let address = crate::resolve(0x21f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D12CommandQueue) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDwmVidPnOwnership@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z
pub unsafe fn CDXGISwapChainDWMLegacy_CheckDwmVidPnOwnership(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ
pub unsafe fn CPublicUseCountWatcher_UCReleaseUse(this: *mut CPublicUseCountWatcher) -> u32 {
    let address = crate::resolve(0x21f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_UCReleaseUse(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> u32 {
    let address = crate::resolve(0x21fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_Release(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 {
    let address = crate::resolve(0x21ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_Release(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 {
    let address = crate::resolve(0x21ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@SAXPEAV1@@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x22040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@SAXPEAV1@@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x22040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_UCBreakCyclicReferences(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x22070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ
pub unsafe fn CDXGISwapChain_UCBreakCyclicReferences(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x22070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x22090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@QEAA@PEAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x22114);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_QueryInterface(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x22260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x22278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@QEAAXAEBUTConstructorArgs@CDXGISwapChain@@@Z
pub unsafe fn CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_FinalConstruct(this: *mut CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x222ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ApplySwapChainCreationStateFullScreen@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z
pub unsafe fn CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_ApplySwapChainCreationStateFullScreen(this: *mut CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x22370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x22418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270494___class_Valid_142213128___class_Valid__2005270491___class_Valid__2005270524___class_Valid__2005270526___class_Valid__2147024882___class_Valid__2147467259___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2147024809___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_SetFullscreenState@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_SetFullscreenState_CETWEvent_IDXGISwapChain_SetFullscreenState(this: *mut CETWEvent_IDXGISwapChain_SetFullscreenState) -> () {
    let address = crate::resolve(0x2243c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_SetFullscreenState) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_SetFullscreenState(this: *mut CDXGISwapChain, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x22480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADEC@@@V?$Valid@$0MABOADDJ@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741790___class_Valid__1071774972___class_Valid__1071774910___class_Valid__1071774919___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x229f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRemoteDeviceUsingXddmOutputs@@YAHXZ
pub unsafe fn IsRemoteDeviceUsingXddmOutputs() -> i32 {
    let address = crate::resolve(0x22a1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDisplaySurfaceInternal@CDXGIOutput@@QEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutput_SetDisplaySurfaceInternal(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x22a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?New@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@SAPEAV1@PEAXPEAVCDXGIOutput@@P6AX10@Z@Z
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_New(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x22c8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x23158);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024882___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_Valid__2005270491___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_ResizeBuffers@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeBuffers_CETWEvent_IDXGISwapChain_ResizeBuffers(this: *mut CETWEvent_IDXGISwapChain_ResizeBuffers) -> () {
    let address = crate::resolve(0x2317c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_ResizeBuffers) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioResizeBuffers@CDXGISwapChain@@IEAAJIPEBIPEBQEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_ScenarioResizeBuffers(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x23224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyBackBuffers@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyBackBuffers(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x23330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyOwnedBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_DestroyOwnedBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x23408);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnbindFromDwm@CDXGISwapChain@@QEAAX_N@Z
pub unsafe fn CDXGISwapChain_UnbindFromDwm(this: *mut CDXGISwapChain, p0: bool) -> () {
    let address = crate::resolve(0x23464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioEnterOrLeaveFullscreen@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@_N@Z
pub unsafe fn CDXGISwapChain_ScenarioEnterOrLeaveFullscreen(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x234c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMaximizedWindowedUpgradesEnabled@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsMaximizedWindowedUpgradesEnabled(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x239a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPrepWin32Sentinel@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_CPrepWin32Sentinel(this: *mut CDXGISwapChain_CPrepWin32Sentinel) -> () {
    let address = crate::resolve(0x239c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeWindow@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@J@Z
pub unsafe fn CDXGISwapChain_ResizeWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x23a14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCreateFullscreenSentinel@CDXGISwapChain@@QEAA@XZ
pub unsafe fn CDXGISwapChain_CCreateFullscreenSentinel_CCreateFullscreenSentinel(this: *mut CDXGISwapChain_CCreateFullscreenSentinel) -> () {
    let address = crate::resolve(0x23a84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CCreateFullscreenSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateFullscreenObjects@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIPEBI@Z
pub unsafe fn CDXGISwapChain_CreateFullscreenObjects(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x23ab4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsFullscreenDDAAllowed@CDXGISwapChain@@IEAA_NXZ
pub unsafe fn CDXGISwapChain_IsFullscreenDDAAllowed(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x23e68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyPrimarySurface@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_DestroyPrimarySurface(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x23ecc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDriverCompatiblePrimary@CDXGISwapChain@@IEAAPEAUIDXGIResource@@PEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@PEBI@Z
pub unsafe fn CDXGISwapChain_CreateDriverCompatiblePrimary(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x23f1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrimarySurfacePrivateData@@YAXPEAUIDXGIResource@@IAEBVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn SetPrimarySurfacePrivateData(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x24204);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildBackBufferPrimaryDescs@CDXGISwapChain@@KAXPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBUDXGI_MODE_DESC1@@IAEAVCDDI_PRIMARY_DESC@@3@Z
pub unsafe fn CDXGISwapChain_BuildBackBufferPrimaryDescs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2426c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseHybridFSSurfaces@CDXGISwapChain@@AEAAXXZ
pub unsafe fn CDXGISwapChain_ReleaseHybridFSSurfaces(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x24474);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CrossAdapterFence@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_CrossAdapterFence_Release(this: *mut CDXGISwapChain_CrossAdapterFence) -> () {
    let address = crate::resolve(0x24518);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CrossAdapterFence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CPrepWin32Sentinel@CDXGISwapChain@@QEAA@PEAV1@PEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_N@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_CPrepWin32Sentinel_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: bool) -> () {
    let address = crate::resolve(0x24554);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepWin32AndReturnAddRefedOutput@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_NPEAPEAV3@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_PrepWin32AndReturnAddRefedOutput(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: bool, p6: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x245ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepUser@CPrepWin32Sentinel@CDXGISwapChain@@AEAAJAEBUDXGI_OUTPUT_DESC@@PEBVCDXGIModeDesc@@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_PrepUser(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeDwm@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeDwm(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIModeDesc@@QEAA@AEBUDXGI_MODE_DESC1@@@Z
pub unsafe fn CDXGIModeDesc_CDXGIModeDesc_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x248f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ApplyHighDPIAwareShim@@YA_NPEAUHMONITOR__@@@Z
pub unsafe fn ApplyHighDPIAwareShim(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x24950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitializeSwapChainCreationStateFullScreen@CDXGISwapChain@@QEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z
pub unsafe fn CDXGISwapChain_InitializeSwapChainCreationStateFullScreen(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24ac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetFullscreenState(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x24c6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenStateNonInvasive@CDXGISwapChain@@QEAAXPEAH@Z
pub unsafe fn CDXGISwapChain_GetFullscreenStateNonInvasive(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x24c8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDWMImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDWMImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24cb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChain(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?DescToDesc1@CDXGISwapChain@@SAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z
pub unsafe fn CDXGISwapChain_DescToDesc1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x25150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComCreator@V?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@@ATL@@SAJPEAXAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComCreator_class_ATL__CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x251c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2529c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_Release(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> u32 {
    let address = crate::resolve(0x25320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy_QueryInterface(this: *mut ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InlineIsEqualUnknown@ATL@@YAHAEBU_GUID@@@Z
pub unsafe fn ATL_InlineIsEqualUnknown(this: *mut ATL, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25994);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterAdaptersChangedEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIFactory_RegisterAdaptersChangedEvent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x259c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@AdapterEnumModuleData@@QEAAJXZ
pub unsafe fn AdapterEnumModuleData_Init(this: *mut AdapterEnumModuleData) -> i32 {
    let address = crate::resolve(0x25a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AdapterEnumModuleData) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?flip_compatible@CDDI_PRIMARY_DESC@@QEBA_NAEBV1@@Z
pub unsafe fn CDDI_PRIMARY_DESC_flip_compatible(this: *const CDDI_PRIMARY_DESC, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x25bb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDDI_PRIMARY_DESC, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??8@YA_NAEBUDXGI_DDI_MODE_DESC@@0@Z
pub unsafe fn operator(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x25bf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComContainedObject_class_CDXGISwapChainDWMLegacy_AddRef(this: *mut ATL_CComContainedObject_class_CDXGISwapChainDWMLegacy) -> u32 {
    let address = crate::resolve(0x25c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComContainedObject_class_CDXGISwapChainDWMLegacy) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComContainedObject_class_CDXGISwapChainDWMLegacy_Release(this: *mut ATL_CComContainedObject_class_CDXGISwapChainDWMLegacy) -> u32 {
    let address = crate::resolve(0x25c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComContainedObject_class_CDXGISwapChainDWMLegacy) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_IsIndependentFlipSupported(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x25ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ForgetThisPrimary@CDXGIOutput@@SAXPEAV1@PEAX@Z
pub unsafe fn CDXGIOutput_ForgetThisPrimary(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x25d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGIOutput_GetVBlankEvent(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetResourceParent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComContainedObject_class_CDXGISwapChainDWMLegacy_QueryInterface(this: *mut ATL_CComContainedObject_class_CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComContainedObject_class_CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBuffer@CDXGISwapChainDWMLegacy@@UEAAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetBuffer(this: *mut CDXGISwapChainDWMLegacy, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHMonitor@CDXGIOutput@@UEAAPEAUHMONITOR__@@XZ
pub unsafe fn CDXGIOutput_GetHMonitor(this: *mut CDXGIOutput) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x25ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy_AddRef(this: *mut ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy) -> u32 {
    let address = crate::resolve(0x25f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z
pub unsafe fn CDXGISwapChain_GetHardwareProtection(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetHardwareProtection(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetDesc(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SdbHelper@@QEAA@XZ
pub unsafe fn SdbHelper_SdbHelper() -> () {
    let address = crate::resolve(0x26030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGKernelEnumeration@@QEAA@XZ
pub unsafe fn CDXGKernelEnumeration_CDXGKernelEnumeration_2(this: *mut CDXGKernelEnumeration) -> () {
    let address = crate::resolve(0x2608c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGKernelEnumeration) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1exception@@UEAA@XZ
pub unsafe fn exception_exception(this: *mut exception) -> () {
    let address = crate::resolve(0x26adc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut exception) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0exception@@QEAA@AEBV0@@Z
pub unsafe fn exception_exception_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x26ae8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x26b10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x26b10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?what@exception@@UEBAPEBDXZ
pub unsafe fn exception_what(this: *const exception) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x26be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const exception) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0exception@@QEAA@AEBQEBD@Z
pub unsafe fn exception_exception_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x26c79);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_RecordCachedUsage@@YAXIPEAUwil_details_FeatureReportingCache@@P6AXIIIPEBD@Z@Z
pub unsafe fn wil_details_RecordCachedUsage(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x28ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RecordHRESULTAlways@@YAXJPEBD0H@Z
pub unsafe fn RecordHRESULTAlways(p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x290a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RecordJournal@@YAXIPEBD_N@Z
pub unsafe fn RecordJournal(p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x290a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SafeDecrementReference@CComMultiThreadModelNoCS@ATL@@SAKPEAJ@Z
pub unsafe fn ATL_CComMultiThreadModelNoCS_SafeDecrementReference(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x29408);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z
pub unsafe fn Microsoft_WRL_Details_SafeUnknownDecrementReference(this: *mut Microsoft_WRL_Details, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x29408);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z
pub unsafe fn Microsoft_WRL_Details_SafeUnknownIncrementReference(this: *mut Microsoft_WRL_Details, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x29434);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ??$IsSequential@$0A@@CDXGISwapChain@@QEBA_NXZ
pub unsafe fn CDXGISwapChain_IsSequential_0(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x2949c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IHKAAAG@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024882___class_Valid__2005270523___class_Valid_142213126___class_Valid_142213127___class_Valid__2005270518___class_Valid_142213121___class_Valid_142213130___class_Valid_142213167___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x294bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsGetDescCacheDirty@CDXGIOutput@@SA_NKKAEAUDXGI_OUTPUT_DESC1@@@Z
pub unsafe fn CDXGIOutput_IsGetDescCacheDirty(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x29cac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckOcclusion@CDXGIFactory@@SAJPEAUHWND__@@0PEA_N1@Z
pub unsafe fn CDXGIFactory_CheckOcclusion(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2a20c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsPowerSettingsForcingPowerSavingGpuPreference@CDXGIFactory@@SA_NXZ
pub unsafe fn CDXGIFactory_IsPowerSettingsForcingPowerSavingGpuPreference() -> bool {
    let address = crate::resolve(0x2a71c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?CheckIsMSIXPackageImpl@@YAJPEBGPEAH@Z
pub unsafe fn CheckIsMSIXPackageImpl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2af18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentExeFullPath@@YAJ_NPEAPEBGPEA_N@Z
pub unsafe fn GetCurrentExeFullPath(p0: bool, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2af44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParentExeFullPath@@YAJ_NPEAPEBG@Z
pub unsafe fn GetParentExeFullPath(p0: bool, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b3ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QueryHybridDiscreteList@@YAJPEAGIP6AJPEAXPEBU_D3DDDICB_ESCAPE@@@ZP6AXJPEBD4H@ZP6AJJPEBG@ZAEAH@Z
pub unsafe fn QueryHybridDiscreteList(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b8f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CAXPEAX@Z
pub unsafe fn lambda_1ad7ecfab602a777ecf020873216a663_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x42f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_fee8cea507d2413a58be13acfb66740a>@@CAXPEAX@Z
pub unsafe fn lambda_fee8cea507d2413a58be13acfb66740a_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x42fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_UCDestroy(this: *mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> () {
    let address = crate::resolve(0x43ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCDestroy(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x43ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_UCDestroy(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> () {
    let address = crate::resolve(0x43ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ
pub unsafe fn CUseCountedObject_class_CD3D12Fence_UCDestroy(this: *mut CUseCountedObject_class_CD3D12Fence) -> () {
    let address = crate::resolve(0x43ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_UCDestroy(this: *mut CUseCountedObject_class_CD3D12Resource) -> () {
    let address = crate::resolve(0x43ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIActivationFactory@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IActivationFactory_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IActivationFactory) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IActivationFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIClosable@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__Foundation__IClosable_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__IClosable) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__IClosable) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICompositionBrush@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionBrush_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionBrush) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionBrush) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICompositionSurface@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurface_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurface) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurface) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICompositionSurfaceBrush@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICompositionTarget@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionTarget_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionTarget) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionTarget) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICompositionTargetHostPartner@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICompositor@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositor_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositor) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositor) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICompositorController@Core@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Core__ICompositorController_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Core__ICompositorController) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Core__ICompositorController) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICompositorControllerStaticsPrivate@Private@Core@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerStaticsPrivate_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerStaticsPrivate) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerStaticsPrivate) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICompositorDesktopInterop@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICompositorInterop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositorInterop_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositorInterop) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositorInterop) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIContainerVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IContainerVisual_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IContainerVisual) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IContainerVisual) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICoreWindow@Core@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Core__ICoreWindow_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Core__ICoreWindow) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Core__ICoreWindow) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIDCompositionDesktopDevicePartner3@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionDesktopDevicePartner3_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionDesktopDevicePartner3) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionDesktopDevicePartner3) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionDevice_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionDevice) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionDevice) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIDCompositionTarget@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionTarget_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionTarget) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionTarget) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionVisual_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionVisual) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionVisual) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIDCompositionVisualPartner@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionVisualPartner_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionVisualPartner) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionVisualPartner) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIDesktopWindowTarget@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIInspectable@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IInspectable_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IInspectable) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IInspectable) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IMarshal_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IMarshal) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IMarshal) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIRestrictedErrorInfo@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IRestrictedErrorInfo_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IRestrictedErrorInfo) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IRestrictedErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UISpriteVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ISpriteVisual_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ISpriteVisual) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ISpriteVisual) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IUnknown_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IUnknown) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IUnknown) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIVisual2@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual2_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual2) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIVisualCollection@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisualCollection_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisualCollection) -> u32 {
    let address = crate::resolve(0x44288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisualCollection) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_RtlStagingConfig_RecordFeatureUsage@@YAJIIH@Z
pub unsafe fn wil_RtlStagingConfig_RecordFeatureUsage(p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x46118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_StagingConfig_RecordFeatureUsage@@YAJIIH@Z
pub unsafe fn wil_StagingConfig_RecordFeatureUsage(p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x46188);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_NtUpdateWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBXKPEBU__WIL__WNF_TYPE_ID@@1KK@Z
pub unsafe fn wil_details_NtUpdateWnfStateData(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x46238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_StagingConfigFeature_HasUniqueState@@YAHPEBUwil_details_StagingConfigFeature@@@Z
pub unsafe fn wil_details_StagingConfigFeature_HasUniqueState(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x462d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_StagingConfig_FireNotification@@YAJPEAUwil_details_StagingConfig@@IGH@Z
pub unsafe fn wil_details_StagingConfig_FireNotification(p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: i32) -> i32 {
    let address = crate::resolve(0x46314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u16, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@V?$Valid@$0MABOADED@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741653___class_Valid__1073741790___class_Valid__1073741637___class_Valid__2147483611___class_Valid__1073740008___class_Valid__1071774909___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x466ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741275___class_Valid__1073741823___class_Valid__1073741789___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x4671c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741275___class_Valid__1073741789___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x46778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741275___class_Valid__1073741823___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x467d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741275___class_Valid__1073741637___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x46824);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIOutputDuplication@@QEAA@XZ
pub unsafe fn CDXGIOutputDuplication_CDXGIOutputDuplication() -> () {
    let address = crate::resolve(0x46870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObjectRootExDxgi@VCComMultiThreadModelDxgi@@@@QEAA@XZ
pub unsafe fn CComObjectRootExDxgi_class_CComMultiThreadModelDxgi_CComObjectRootExDxgi_class_CComMultiThreadModelDxgi(this: *mut CComObjectRootExDxgi_class_CComMultiThreadModelDxgi) -> () {
    let address = crate::resolve(0x469c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComObjectRootExDxgi_class_CComMultiThreadModelDxgi) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@QEAA@XZ
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x469ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CThreadLock@@QEAA@XZ
pub unsafe fn CThreadLock_CThreadLock(this: *mut CThreadLock) -> () {
    let address = crate::resolve(0x46ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CThreadLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1LockOwnerLock@@QEAA@XZ
pub unsafe fn LockOwnerLock_LockOwnerLock(this: *mut LockOwnerLock) -> () {
    let address = crate::resolve(0x46b0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LockOwnerLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SafeHANDLE@@QEAA@XZ
pub unsafe fn SafeHANDLE_SafeHANDLE_2(this: *mut SafeHANDLE) -> () {
    let address = crate::resolve(0x46b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeHANDLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x46b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAD@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x46b9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270525___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAACH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x46bec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2005270490___class_Valid__2005270489___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x46c34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270490___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutputDuplication_AcquireNextFrame(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertNTStatusToHResult@CDXGIOutputDuplication@@AEAAJJ@Z
pub unsafe fn CDXGIOutputDuplication_ConvertNTStatusToHResult(this: *mut CDXGIOutputDuplication, p0: i32) -> i32 {
    let address = crate::resolve(0x474a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Error@_com_error@@QEBAJXZ
pub unsafe fn com_error_Error(this: *const com_error) -> i32 {
    let address = crate::resolve(0x47544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const com_error) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIOutputDuplication@@QEAAXXZ
pub unsafe fn CDXGIOutputDuplication_FinalRelease(this: *mut CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x47550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z
pub unsafe fn CDXGIOutputDuplication_GetFrameDirtyRects(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x476f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z
pub unsafe fn CDXGIOutputDuplication_GetFrameMoveRects(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z
pub unsafe fn CDXGIOutputDuplication_GetFramePointerShape(this: *mut CDXGIOutputDuplication, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x478c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIOutputDuplication_GetParent(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Initialize@CDXGIOutputDuplication@@QEAAJPEAUIUnknown@@PEAVCDXGIBaseAdapter@@PEAVCDXGIOutput@@AEBUDXGI_OUTDUPL_DESC@@IPEBW4DXGI_FORMAT@@I@Z
pub unsafe fn CDXGIOutputDuplication_Initialize(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: u32) -> i32 {
    let address = crate::resolve(0x47a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsEqualObject@?$CComPtrBase@UIDXGISurface@@@ATL@@QEAA_NPEAUIUnknown@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGISurface_IsEqualObject(this: *mut ATL_CComPtrBase_struct_IDXGISurface, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x482a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGISurface, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CDXGIOutputDuplication_MapDesktopSurface(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ
pub unsafe fn CDXGIOutputDuplication_ReleaseFrame(this: *mut CDXGIOutputDuplication) -> i32 {
    let address = crate::resolve(0x484b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIOutput_ReleaseLock(this: *mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () {
    let address = crate::resolve(0x486b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedIndirectFactoryChild_class_CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ
pub unsafe fn CDXGIOutputDuplication_UnMapDesktopSurface(this: *mut CDXGIOutputDuplication) -> i32 {
    let address = crate::resolve(0x486d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WarpBeginSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@@Z
pub unsafe fn CDXGIOutputDuplication_WarpBeginSystemMemoryCreation(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WarpEndSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@J@Z
pub unsafe fn CDXGIOutputDuplication_WarpEndSystemMemoryCreation(this: *mut CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x487a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DxSecurityAttributesCreate@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z
pub unsafe fn DxSecurityAttributesCreate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48a8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DxSecurityAttributesRelease@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z
pub unsafe fn DxSecurityAttributesRelease(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48c4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitMutex@CDXGIMutexInSeparateThread@@QEAAJPEBG@Z
pub unsafe fn CDXGIMutexInSeparateThread_InitMutex(this: *mut CDXGIMutexInSeparateThread, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48cfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIMutexInSeparateThread, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAJXZ
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_InitThread(this: *mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> i32 {
    let address = crate::resolve(0x48e18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHandleIntegrityLevel@@YAJPEAX0@Z
pub unsafe fn SetHandleIntegrityLevel(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@KAKPEAX@Z
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_WorkerThread(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x491c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_CComObject_class_CDXGIHMDEmulatedOutput(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x49300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_CComObject_class_CDXGIHMDEmulatedOutput_2(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> () {
    let address = crate::resolve(0x49384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIHMDEmulatedOutput@@QEAA@XZ
pub unsafe fn CDXGIHMDEmulatedOutput_CDXGIHMDEmulatedOutput(this: *mut CDXGIHMDEmulatedOutput) -> () {
    let address = crate::resolve(0x4949c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIHMDEmulatedOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIOutput@@QEAA@XZ
pub unsafe fn CDXGIOutput_CDXGIOutput_2(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x4949c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLockedDLLGlobals@@QEAA@XZ
pub unsafe fn CLockedDLLGlobals_CLockedDLLGlobals(this: *mut CLockedDLLGlobals) -> () {
    let address = crate::resolve(0x4953c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockedDLLGlobals) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1_com_error@@UEAA@XZ
pub unsafe fn com_error_com_error(this: *mut com_error) -> () {
    let address = crate::resolve(0x4956c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x495c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x495c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E_com_error@@UEAAPEAXI@Z
pub unsafe fn com_error_vector_deleting_destructor(this: *mut com_error, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x49600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G_com_error@@UEAAPEAXI@Z
pub unsafe fn com_error_scalar_deleting_destructor(this: *mut com_error, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x49600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut com_error, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGIAdapter@@QEAAXXZ
pub unsafe fn CDXGIAdapter_ETWWrite(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0x496e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_GetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x497d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsD3D10Level9@@YA_NPEAUHINSTANCE__@@@Z
pub unsafe fn IsD3D10Level9(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x498c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDesktopAccessible@CDXGIAdapter@@QEBAHI@Z
pub unsafe fn CDXGIAdapter_IsDesktopAccessible(this: *const CDXGIAdapter, p0: u32) -> i32 {
    let address = crate::resolve(0x498f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIAdapter, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLda@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_IsLda(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0x49960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ
pub unsafe fn CDXGIBaseAdapter_MismatchedVendorLda(this: *mut CDXGIBaseAdapter) -> bool {
    let address = crate::resolve(0x49980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_QueryInterface(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x499a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z
pub unsafe fn CDestructionNotifier_RegisterDestructionCallback(this: *mut CDestructionNotifier, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x499c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIHMDEmulatedOutput_Release(this: *mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> u32 {
    let address = crate::resolve(0x49a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIHMDEmulatedOutput) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Retrieve@CPrivateData@@QEBAXPEAX@Z
pub unsafe fn CPrivateData_Retrieve(this: *const CPrivateData, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x49af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CPrivateData, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetOrdinalAndTakeRef@CDXGIAdapter@@QEAAXIPEAVCDXGIFactory@@PEAUHINSTANCE__@@@Z
pub unsafe fn CDXGIAdapter_SetOrdinalAndTakeRef(this: *mut CDXGIAdapter, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x49b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_SetPrivateData(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x49dec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a0d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z
pub unsafe fn CDestructionNotifier_UnregisterDestructionCallback(this: *mut CDestructionNotifier, p0: u32) -> i32 {
    let address = crate::resolve(0x4a160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDestructionNotifier, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?next@OutputEnumerator@@QEAAPEBGXZ
pub unsafe fn OutputEnumerator_next(this: *mut OutputEnumerator) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4a614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OutputEnumerator) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$00@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ab40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$01@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ab50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$02@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ab60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$03@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ab80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$CopyDMF@$0A@@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z
pub unsafe fn CopyDMF_0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4aba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$00@@YA_NAEBUCDXGIEnumeratedMode@@0@Z
pub unsafe fn EqualDMF_1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4abc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$01@@YA_NAEBUCDXGIEnumeratedMode@@0@Z
pub unsafe fn EqualDMF_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4abe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$02@@YA_NAEBUCDXGIEnumeratedMode@@0@Z
pub unsafe fn EqualDMF_3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4ac00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$03@@YA_NAEBUCDXGIEnumeratedMode@@0@Z
pub unsafe fn EqualDMF_4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4ac20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$EqualDMF@$0A@@@YA_NAEBUCDXGIEnumeratedMode@@0@Z
pub unsafe fn EqualDMF_0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4ac50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$09@@YAXPEAEPEAM@Z
pub unsafe fn Sample_10(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BI@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_24(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b2a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BM@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_28(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0BN@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_29(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FH@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_87(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FL@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_91(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FI@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_88(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$Sample@$0FJ@@@YAXPEAEPEAM@Z
pub unsafe fn Sample_89(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4b410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b498);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b524);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b5b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b5b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b64c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$09$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_10__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b89c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b928);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b9dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4b9dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4ba90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bb44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bbf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bbf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bbf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BI@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_24__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bcac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bdec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bdec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bf54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4bf54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BM@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_28__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0BN@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_29__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c538);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c538);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c64c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c64c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FH@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_87__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c874);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FL@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_91__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c874);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4c988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4ca68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4cb6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4cb6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4cc70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4cd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4ce78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4ce78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4ce78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FI@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_88__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4cf7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$09@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__10(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4d080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__24(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4d10c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BM@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__28(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4d1a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0BN@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__29(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4d1a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FF@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__85(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4d234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FG@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__86(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4d2c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FH@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__87(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4d35c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FI@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__88(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4d35c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FL@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__91(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4d35c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$StretchScanline@$0FJ@$0FJ@@@YAXPEAEII0II@Z
pub unsafe fn StretchScanline_89__89(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32) -> () {
    let address = crate::resolve(0x4d3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$00@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_1(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4d490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$01@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_2(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4d4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$02@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_3(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4d4b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$03@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_4(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4d4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$UnspecifiedDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@@Z
pub unsafe fn UnspecifiedDMF_0(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4d4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$09@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_10(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d4e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BI@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_24(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BM@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_28(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0BN@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_29(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FF@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_85(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FG@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_86(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FH@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_87(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FI@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_88(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FL@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_91(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$WritePixel@$0FJ@@@YAXPEAEPEBM@Z
pub unsafe fn WritePixel_89(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x4e9f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADDF@@@V?$Valid@$0MABOADFM@@@V?$Valid@$0EABOADEM@@@V?$Valid@$0MABOADDJ@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1073741801___class_Valid__1073741823___class_Valid__1071775742___class_Valid__1071774923___class_Valid__1071774884___class_Valid_1075708748___class_Valid__1071774919___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x4ea2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0MABOAAAM@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_Valid__1071775738___class_Valid__1071775739___class_Valid__1071775732___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x4eaa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1073741130___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x4eaec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADDD@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADEB@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__1073741811___class_Valid__1071774972___class_Valid__1071774925___class_Valid__1073741130___class_Valid__1071775742___class_Valid__1071774911___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x4eb28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGIOutputDuplication@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CComObject_class_CDXGIOutputDuplication(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ecf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CClosestMMHelper@@QEAA@AEBUDXGI_MODE_DESC1@@AEBVCDXGIModeDesc@@@Z
pub unsafe fn CClosestMMHelper_CClosestMMHelper(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ed68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIModeDesc@@QEAA@AEBU_devicemodeW@@@Z
pub unsafe fn CDXGIModeDesc_CDXGIModeDesc_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ee60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_FindClosestMatchingMode@@QEAA@PEAXPEBUDXGI_MODE_DESC@@1PEBUIUnknown@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_FindClosestMatchingMode_CETWEvent_IDXGIOutput_FindClosestMatchingMode(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ef24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetDisplaySurfaceData@@QEAA@PEAXPEAUIDXGISurface@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplaySurfaceData_CETWEvent_IDXGIOutput_GetDisplaySurfaceData(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4f140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetFrameStatistics@@QEAA@PEAXPEBUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetFrameStatistics_CETWEvent_IDXGIOutput_GetFrameStatistics(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4f1f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetGammaControl@@QEAA@PEAXPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControl_CETWEvent_IDXGIOutput_GetGammaControl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4f2c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_GetGammaControlCapabilities@@QEAA@PEAXPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControlCapabilities_CETWEvent_IDXGIOutput_GetGammaControlCapabilities(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4f3b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_SetDisplaySurface@@QEAA@PEAXPEAUIDXGISurface@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_SetDisplaySurface_CETWEvent_IDXGIOutput_SetDisplaySurface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4f46c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_SetGammaControl@@QEAA@PEAXPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CETWEvent_IDXGIOutput_SetGammaControl_CETWEvent_IDXGIOutput_SetGammaControl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4f524);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIOutput_TakeOwnership@@QEAA@PEAXPEBUIUnknown@@H@Z
pub unsafe fn CETWEvent_IDXGIOutput_TakeOwnership_CETWEvent_IDXGIOutput_TakeOwnership(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x4f614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CSourceBitsDIBSection@@QEAA@AEBUDXGI_SURFACE_DESC@@PEAPEAUHDC__@@@Z
pub unsafe fn CSourceBitsDIBSection_CSourceBitsDIBSection(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4f6e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CComObject_class_CDXGIOutputDuplication_2(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x4f908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIOutputDuplication@@QEAA@XZ
pub unsafe fn CDXGIOutputDuplication_CDXGIOutputDuplication_2(this: *mut CDXGIOutputDuplication) -> () {
    let address = crate::resolve(0x4f97c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutputDuplication) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_FindClosestMatchingMode@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_FindClosestMatchingMode_CETWEvent_IDXGIOutput_FindClosestMatchingMode_2(this: *mut CETWEvent_IDXGIOutput_FindClosestMatchingMode) -> () {
    let address = crate::resolve(0x4fa7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_FindClosestMatchingMode) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetDisplaySurfaceData@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplaySurfaceData_CETWEvent_IDXGIOutput_GetDisplaySurfaceData_2(this: *mut CETWEvent_IDXGIOutput_GetDisplaySurfaceData) -> () {
    let address = crate::resolve(0x4fb54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetDisplaySurfaceData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetFrameStatistics@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetFrameStatistics_CETWEvent_IDXGIOutput_GetFrameStatistics_2(this: *mut CETWEvent_IDXGIOutput_GetFrameStatistics) -> () {
    let address = crate::resolve(0x4fbc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetFrameStatistics) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetGammaControl@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControl_CETWEvent_IDXGIOutput_GetGammaControl_2(this: *mut CETWEvent_IDXGIOutput_GetGammaControl) -> () {
    let address = crate::resolve(0x4fc2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetGammaControl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetGammaControlCapabilities@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetGammaControlCapabilities_CETWEvent_IDXGIOutput_GetGammaControlCapabilities_2(this: *mut CETWEvent_IDXGIOutput_GetGammaControlCapabilities) -> () {
    let address = crate::resolve(0x4fc98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetGammaControlCapabilities) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_SetDisplaySurface@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_SetDisplaySurface_CETWEvent_IDXGIOutput_SetDisplaySurface_2(this: *mut CETWEvent_IDXGIOutput_SetDisplaySurface) -> () {
    let address = crate::resolve(0x4fd04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_SetDisplaySurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_SetGammaControl@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_SetGammaControl_CETWEvent_IDXGIOutput_SetGammaControl_2(this: *mut CETWEvent_IDXGIOutput_SetGammaControl) -> () {
    let address = crate::resolve(0x4fd70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_SetGammaControl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_TakeOwnership@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_TakeOwnership_CETWEvent_IDXGIOutput_TakeOwnership_2(this: *mut CETWEvent_IDXGIOutput_TakeOwnership) -> () {
    let address = crate::resolve(0x4fddc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_TakeOwnership) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DXGILogMarkerHelper@@QEAA@XZ
pub unsafe fn DXGILogMarkerHelper_DXGILogMarkerHelper(this: *mut DXGILogMarkerHelper) -> () {
    let address = crate::resolve(0x4fe48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGILogMarkerHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??8CDXGIModeDesc@@QEBA_NAEBV0@@Z
pub unsafe fn CDXGIModeDesc_operator(this: *const CDXGIModeDesc, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x4fe98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIModeDesc, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAACI@@@V?$Valid@$0IIHKAADC@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_Valid__2005270478___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_Valid__2005270478___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x4fefc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_Valid__2147024891___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270488___class_Valid__2005270478___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ff90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ff90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBits@@UEAAPEAXI@Z
pub unsafe fn CSourceBits_vector_deleting_destructor(this: *mut CSourceBits, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ffd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBits@@UEAAPEAXI@Z
pub unsafe fn CSourceBits_scalar_deleting_destructor(this: *mut CSourceBits, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ffd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBits, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBitsDIBSection@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsDIBSection_vector_deleting_destructor(this: *mut CSourceBitsDIBSection, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x50000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBitsDIBSection@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsDIBSection_scalar_deleting_destructor(this: *mut CSourceBitsDIBSection, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x50000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsDIBSection, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECSourceBitsExistingDXGISurface@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsExistingDXGISurface_vector_deleting_destructor(this: *mut CSourceBitsExistingDXGISurface, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x50080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCSourceBitsExistingDXGISurface@@UEAAPEAXI@Z
pub unsafe fn CSourceBitsExistingDXGISurface_scalar_deleting_destructor(this: *mut CSourceBitsExistingDXGISurface, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x50080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckExclusiveOwnership@CDXGIOutput@@QEAAJXZ
pub unsafe fn CDXGIOutput_CheckExclusiveOwnership(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x5010c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPowerState@CDXGIOutput@@QEAAJXZ
pub unsafe fn CDXGIOutput_CheckPowerState(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x50224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_1_CloserDMF(this: *const CCloserDMF_1, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x502f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_1, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_2_CloserDMF(this: *const CCloserDMF_2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x50310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_3_CloserDMF(this: *const CCloserDMF_3, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x50390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_3, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_4_CloserDMF(this: *const CCloserDMF_4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x50420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z
pub unsafe fn CCloserDMF_0_CloserDMF(this: *const CCloserDMF_0, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x504a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CCloserDMF_0, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertingRotatingStretchBlt@@YAXPEAVCSourceBits@@PEAUIDXGIResource@@PEBUSUBRESOURCE_BLT_MAP@@PEAUIDXGIFactory@@@Z
pub unsafe fn ConvertingRotatingStretchBlt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x504bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGIOutputDuplication@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyAllDuplicateOutputKernelContexts@CDXGIOutput@@QEAAXXZ
pub unsafe fn CDXGIOutput_DestroyAllDuplicateOutputKernelContexts(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x52150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z
pub unsafe fn CDXGIOutput_DuplicateOutput1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x521c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z
pub unsafe fn CDXGIOutput_DuplicateOutput(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x521f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DuplicateOutputInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@_NPEAPEAUIDXGIOutputDuplication@@@Z
pub unsafe fn CDXGIOutput_DuplicateOutputInternal(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: bool, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5222c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktop@CDXGIOutput@@QEAAXAEAVCDXGIModeDesc@@K@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x52554);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromDesktopWithQDC@CDXGIOutput@@QEAAXAEAUDXGI_MODE_DESC1@@I@Z
pub unsafe fn CDXGIOutput_FillModeDescFromDesktopWithQDC(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x5264c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FillModeDescFromRemoteDesktop@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGIOutput_FillModeDescFromRemoteDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x52828);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingMode1@CDXGIHMDEmulatedOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIHMDEmulatedOutput_FindClosestMatchingMode1(this: *mut CDXGIHMDEmulatedOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x528f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIHMDEmulatedOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingMode1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingMode(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeFromDesktop(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeImpl@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@K@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x52cd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?FindClosestMatchingModeValidate@CDXGIOutput@@QEAAXPEBXPEAX@Z
pub unsafe fn CDXGIOutput_FindClosestMatchingModeValidate(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x534a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z
pub unsafe fn CDXGIHMDEmulatedOutput_GetDesc1(this: *mut CDXGIHMDEmulatedOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIHMDEmulatedOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z
pub unsafe fn CDXGIHMDEmulatedOutput_GetDesc(this: *mut CDXGIHMDEmulatedOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIHMDEmulatedOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CSourceBitsExistingDXGISurface_GetDesc(this: *mut CSourceBitsExistingDXGISurface, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x535c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceData1(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceData(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDisplaySurfaceDataForDIB@CDXGIOutput@@QEAAJPEAVCDXGISurfaceDIBSection@@@Z
pub unsafe fn CDXGIOutput_GetDisplaySurfaceDataForDIB(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x541bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatistics(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsDWM(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsDWMImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsDWMImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54708);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGIOutput_GetFrameStatisticsImpl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x547dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CDXGIOutput_GetGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x548f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CDXGIOutput_GetGammaControlCapabilities(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMonitorRect@CDXGIOutput@@QEAAXPEAUtagRECT@@@Z
pub unsafe fn CDXGIOutput_GetMonitorRect(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x551ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOwnerDevice@CDXGIOutput@@AEAAJPEAPEAUIDXGIDeviceInternal3@@PEAPEAUILockOwner@@@Z
pub unsafe fn CDXGIOutput_GetOwnerDevice(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x552cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x553a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x553a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_GetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x553a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?HasDDAClient@CDXGIOutput@@UEAAHXZ
pub unsafe fn CDXGIOutput_HasDDAClient(this: *mut CDXGIOutput) -> i32 {
    let address = crate::resolve(0x554a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsCompatibleWithDevice@@YA_NPEAUIUnknown@@PEAUIDXGIDeviceSubObject@@@Z
pub unsafe fn IsCompatibleWithDevice(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x5551c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z
pub unsafe fn CSourceBitsExistingDXGISurface_Map(this: *mut CSourceBitsExistingDXGISurface, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x555e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z
pub unsafe fn CDXGIOutput_ModifyGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?OverwriteRef@CDXGIOutput@@QEAAXPEAVCDXGIAdapter@@@Z
pub unsafe fn CDXGIOutput_OverwriteRef(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x557a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_QueryInterface(this: *mut ATL_CComObject_class_CDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_QueryInterface(this: *mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x558b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_QueryInterface(this: *mut CDXGIIUnknownNotifier_void__class_CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x558b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIUnknownNotifier_void__class_CDXGIOutput, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGIOutputDuplication_Release(this: *mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 {
    let address = crate::resolve(0x558d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGIOutputDuplication) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseOwnership@CDXGIOutput@@UEAAXXZ
pub unsafe fn CDXGIOutput_ReleaseOwnership(this: *mut CDXGIOutput) -> () {
    let address = crate::resolve(0x55950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResolvingNonConvertingCopy@@YAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1PEBUSUBRESOURCE_BLT_MAP@@@Z
pub unsafe fn ResolvingNonConvertingCopy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x55960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z
pub unsafe fn CDXGIOutput_SetDisplaySurface(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGamma@CDXGIOutput@@IEAAJI@Z
pub unsafe fn CDXGIOutput_SetGamma(this: *mut CDXGIOutput, p0: u32) -> i32 {
    let address = crate::resolve(0x55c38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z
pub unsafe fn CDXGIOutput_SetGammaControl(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateData(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIFactory_SetPrivateData(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x55e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x55e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateDataHelper(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x55e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetStretchSupported@CDXGIOutput@@QEBAX_N@Z
pub unsafe fn CDXGIOutput_SetStretchSupported(this: *const CDXGIOutput, p0: bool) -> () {
    let address = crate::resolve(0x56150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGIOutput, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z
pub unsafe fn CDXGIOutput_TakeOwnership(this: *mut CDXGIOutput, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x561e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIOutput, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ
pub unsafe fn CSourceBitsExistingDXGISurface_Unmap(this: *mut CSourceBitsExistingDXGISurface) -> () {
    let address = crate::resolve(0x562d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSourceBitsExistingDXGISurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ValidModeDesc@@YA_NPEAUDXGI_MODE_DESC1@@PEAUIDXGIDeviceInternal3@@PEBDPEAUIDXGIFactory@@@Z
pub unsafe fn ValidModeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x56308);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?gammaToLinear@@YAMM@Z
pub unsafe fn gammaToLinear(p0: f32) -> f32 {
    let address = crate::resolve(0x5664c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?linearToGamma@@YAMM@Z
pub unsafe fn linearToGamma(p0: f32) -> f32 {
    let address = crate::resolve(0x56688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?toFloat32_AsUINT32Bits@float16@@QEBAIXZ
pub unsafe fn float16_toFloat32_AsUINT32Bits(this: *const float16) -> u32 {
    let address = crate::resolve(0x5684c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const float16) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DCompositionInfo@CLazyModule@@QEAA@$$QEAU01@@Z
pub unsafe fn CLazyModule_DCompositionInfo_DCompositionInfo(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x572c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DCompositionInfo@CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_DCompositionInfo_DCompositionInfo_2() -> () {
    let address = crate::resolve(0x57410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DCompositionSprite@CLazyModule@@QEAA@$$QEAU01@@Z
pub unsafe fn CLazyModule_DCompositionSprite_DCompositionSprite(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DCompositionSprite@CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_DCompositionSprite_DCompositionSprite_2() -> () {
    let address = crate::resolve(0x574d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SPerNodeData@SPerQueueTypeData@CD3D12Device@@QEAA@XZ
pub unsafe fn CD3D12Device_SPerQueueTypeData_SPerNodeData_SPerNodeData() -> () {
    let address = crate::resolve(0x574d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0FtmBase@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_FtmBase_FtmBase() -> () {
    let address = crate::resolve(0x574e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_ComPtr_struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable(this: *mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable) -> () {
    let address = crate::resolve(0x575e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGIDeviceInternal3@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGIDeviceInternal3_Release(this: *mut ATL_CComPtrBase_struct_IDXGIDeviceInternal3) -> () {
    let address = crate::resolve(0x575e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIDeviceInternal3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGIIndirectSwapChain@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGIIndirectSwapChain_Release(this: *mut ATL_CComPtrBase_struct_IDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x575e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComPtrBase@UIDXGILightweightDevice@@@ATL@@QEAAXXZ
pub unsafe fn ATL_CComPtrBase_struct_IDXGILightweightDevice_Release(this: *mut ATL_CComPtrBase_struct_IDXGILightweightDevice) -> () {
    let address = crate::resolve(0x575e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIActivationFactory@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IActivationFactory_ComPtr_struct_IActivationFactory(this: *mut Microsoft_WRL_ComPtr_struct_IActivationFactory) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IActivationFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIClosable@Foundation@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__Foundation__IClosable_ComPtr_struct_Windows__Foundation__IClosable(this: *mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__IClosable) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__Foundation__IClosable) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UICompositionBrush@Composition@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionBrush_ComPtr_struct_Windows__UI__Composition__ICompositionBrush(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionBrush) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionBrush) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UICompositionSurface@Composition@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurface_ComPtr_struct_Windows__UI__Composition__ICompositionSurface(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurface) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurface) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UICompositionSurfaceBrush@Composition@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush_ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UICompositionTargetHostPartner@Composition@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner_ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UICompositorControllerStaticsPrivate@Private@Core@Composition@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerStaticsPrivate_ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerStaticsPrivate(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerStaticsPrivate) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerStaticsPrivate) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UICompositorDesktopInterop@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop_ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UICoreWindow@Core@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Core__ICoreWindow_ComPtr_struct_Windows__UI__Core__ICoreWindow(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Core__ICoreWindow) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Core__ICoreWindow) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIDCompositionDesktopDevicePartner3@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionDesktopDevicePartner3_ComPtr_struct_IDCompositionDesktopDevicePartner3(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionDesktopDevicePartner3) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionDesktopDevicePartner3) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionDevice_ComPtr_struct_IDCompositionDevice(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionDevice) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIDCompositionTarget@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionTarget_ComPtr_struct_IDCompositionTarget(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionTarget) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionTarget) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionVisual_ComPtr_struct_IDCompositionVisual(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionVisual) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionVisual) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIDCompositionVisualPartner@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionVisualPartner_ComPtr_struct_IDCompositionVisualPartner(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionVisualPartner) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionVisualPartner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIDesktopWindowTarget@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget_ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIInspectable@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IInspectable_ComPtr_struct_IInspectable(this: *mut Microsoft_WRL_ComPtr_struct_IInspectable) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IInspectable) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIVisual2@Composition@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual2_ComPtr_struct_Windows__UI__Composition__IVisual2(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual2) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIVisual@Composition@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual_ComPtr_struct_Windows__UI__Composition__IVisual(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisual) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIVisualCollection@Composition@UI@Windows@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisualCollection_ComPtr_struct_Windows__UI__Composition__IVisualCollection(this: *mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisualCollection) -> () {
    let address = crate::resolve(0x57610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_Windows__UI__Composition__IVisualCollection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCriticalSection@@QEAA@XZ
pub unsafe fn CCriticalSection_CCriticalSection(this: *mut CCriticalSection) -> () {
    let address = crate::resolve(0x57764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CCriticalSection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CWriterLock@CSRWLock@@QEAA@XZ
pub unsafe fn CSRWLock_CWriterLock_CWriterLock(this: *mut CSRWLock_CWriterLock) -> () {
    let address = crate::resolve(0x577f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CSRWLock_CWriterLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DCompositionInfo@CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_DCompositionInfo_DCompositionInfo_3(this: *mut CLazyModule_DCompositionInfo) -> () {
    let address = crate::resolve(0x57814);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule_DCompositionInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DCompositionSprite@CLazyModule@@QEAA@XZ
pub unsafe fn CLazyModule_DCompositionSprite_DCompositionSprite_3(this: *mut CLazyModule_DCompositionSprite) -> () {
    let address = crate::resolve(0x578b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule_DCompositionSprite) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ObjectLock@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock_ObjectLock(this: *mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () {
    let address = crate::resolve(0x578d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObjectRootEx_struct_ILockOwner__ObjectLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@QEAAAEAV012@AEBV012@@Z
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionDevice_operator(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionDevice, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x57914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionDevice, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAAAEAV012@AEBV012@@Z
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionVisual_operator(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionVisual, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x57914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionVisual, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$RuntimeClass@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@WRL@Microsoft@@UEAAPEAXI@Z
pub unsafe fn Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase_vector_deleting_destructor(this: *mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x579c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$RuntimeClass@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@WRL@Microsoft@@UEAAPEAXI@Z
pub unsafe fn Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase_scalar_deleting_destructor(this: *mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x579c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_RuntimeClass_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECModule@@UEAAPEAXI@Z
pub unsafe fn CModule_vector_deleting_destructor(this: *mut CModule, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x57a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCModule@@UEAAPEAXI@Z
pub unsafe fn CModule_scalar_deleting_destructor(this: *mut CModule, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x57a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireExclusiveModeMutex@CModule@@QEAAJXZ
pub unsafe fn CModule_AcquireExclusiveModeMutex(this: *mut CModule) -> i32 {
    let address = crate::resolve(0x57a98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z
pub unsafe fn ATL_CAtlModuleT_class_CModule_AddCommonRGSReplacements(this: *mut ATL_CAtlModuleT_class_CModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModuleT_class_CModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase_AddRef(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase) -> u32 {
    let address = crate::resolve(0x57b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlCallTermFunc@ATL@@YAXPEAU_ATL_MODULE70@1@@Z
pub unsafe fn ATL_AtlCallTermFunc(this: *mut ATL, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57b8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Attach@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAXPEAUIDXGIResource@@@Z
pub unsafe fn ATL_CComPtrBase_struct_IDXGIResource_Attach(this: *mut ATL_CComPtrBase_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57c04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtrBase_struct_IDXGIResource, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Attach@?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@QEAAXPEAUIDCompositionDevice@@@Z
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionDevice_Attach(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionDevice, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57c04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionDevice, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Attach@?$ComPtr@UIDCompositionTarget@@@WRL@Microsoft@@QEAAXPEAUIDCompositionTarget@@@Z
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionTarget_Attach(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionTarget, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57c04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionTarget, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Attach@?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAAXPEAUIDCompositionVisual@@@Z
pub unsafe fn Microsoft_WRL_ComPtr_struct_IDCompositionVisual_Attach(this: *mut Microsoft_WRL_ComPtr_struct_IDCompositionVisual, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57c04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IDCompositionVisual, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CanCastTo@FtmBase@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn Microsoft_WRL_FtmBase_CanCastTo(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CheckDxgiDebugDll@@YAXXZ
pub unsafe fn CheckDxgiDebugDll() -> () {
    let address = crate::resolve(0x57c94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?ConfigureRelativeSize@DCompositionInfo@CLazyModule@@CAJPEAUIVisual@Composition@UI@Windows@@@Z
pub unsafe fn CLazyModule_DCompositionInfo_ConfigureRelativeSize(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateReference@HStringReference@Wrappers@WRL@Microsoft@@AEAAXPEBGII@Z
pub unsafe fn Microsoft_WRL_Wrappers_HStringReference_CreateReference(this: *mut Microsoft_WRL_Wrappers_HStringReference, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0x57e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Wrappers_HStringReference, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?D3DKMTCacheHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z
pub unsafe fn CDXGKernelEnumeration_D3DKMTCacheHybridQueryValue(this: *mut CDXGKernelEnumeration, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGKernelEnumeration, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?D3DKMTEscape@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_ESCAPE@@@Z
pub unsafe fn CDXGKernelEnumeration_D3DKMTEscape(this: *mut CDXGKernelEnumeration, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGKernelEnumeration, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?D3DKMTGetCachedHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z
pub unsafe fn CDXGKernelEnumeration_D3DKMTGetCachedHybridQueryValue(this: *mut CDXGKernelEnumeration, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGKernelEnumeration, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?D3DKMTQueryAdapterInfo@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z
pub unsafe fn CDXGKernelEnumeration_D3DKMTQueryAdapterInfo(this: *mut CDXGKernelEnumeration, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGKernelEnumeration, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIGetDebugInterface1Impl@@YAJIAEBU_GUID@@PEAPEAX@Z
pub unsafe fn DXGIGetDebugInterface1Impl(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DXGIOutputMessage@@YAXP6AXPEBD@ZIKKPEAX0@Z
pub unsafe fn DXGIOutputMessage(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x580f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroySprite@DCompositionInfo@CLazyModule@@AEAAX_N@Z
pub unsafe fn CLazyModule_DCompositionInfo_DestroySprite(this: *mut CLazyModule_DCompositionInfo, p0: bool) -> () {
    let address = crate::resolve(0x581fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule_DCompositionInfo, bool) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z
pub unsafe fn Microsoft_WRL_FtmBase_DisconnectObject(this: *mut Microsoft_WRL_FtmBase, p0: u32) -> i32 {
    let address = crate::resolve(0x582b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWRundown@CLazyModule@@QEAAXXZ
pub unsafe fn CLazyModule_ETWRundown(this: *mut CLazyModule) -> () {
    let address = crate::resolve(0x582d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_ETWWrite(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x58638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureSprite@DCompositionInfo@CLazyModule@@AEAAJ_N@Z
pub unsafe fn CLazyModule_DCompositionInfo_EnsureSprite(this: *mut CLazyModule_DCompositionInfo, p0: bool) -> i32 {
    let address = crate::resolve(0x58844);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule_DCompositionInfo, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureStackSnapshot@?$DelegateTraits@$0?0@WRL@Microsoft@@SAXJ@Z
pub unsafe fn Microsoft_WRL_DelegateTraits__1_EnsureStackSnapshot(p0: i32) -> () {
    let address = crate::resolve(0x589e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z
pub unsafe fn ATL_CAtlModule_GetGITPtr(this: *mut ATL_CAtlModule, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CAtlModule, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
pub unsafe fn Microsoft_WRL_FtmBase_GetMarshalSizeMax(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSwapChain@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAUHWND__@@@Z
pub unsafe fn CLazyModule_GetSwapChain(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSwapChainByCompositionSurface@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAX@Z
pub unsafe fn CLazyModule_GetSwapChainByCompositionSurface(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z
pub unsafe fn Microsoft_WRL_FtmBase_GetUnmarshalClass(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58bc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalAddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase_InternalAddRef(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase) -> u32 {
    let address = crate::resolve(0x58c4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWinComp@CLazyModule@@QEAA_NPEAUIUnknown@@@Z
pub unsafe fn CLazyModule_IsWinComp(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x58ea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
pub unsafe fn Microsoft_WRL_FtmBase_MarshalInterface(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let address = crate::resolve(0x58ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase_QueryInterface(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RecordHRESULT@@YAJJPEBD@Z
pub unsafe fn RecordHRESULT(p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58fd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RecordHRESULTAlwaysLongWideMessage@@YAJJPEBG@Z
pub unsafe fn RecordHRESULTAlwaysLongWideMessage(p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ
pub unsafe fn Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase_Release(this: *mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase) -> u32 {
    let address = crate::resolve(0x590e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Details_RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_Microsoft__WRL__Implements_struct_Microsoft__WRL__RuntimeClassFlags_2___struct_Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_____class_Microsoft__WRL__FtmBase) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z
pub unsafe fn Microsoft_WRL_FtmBase_ReleaseMarshalData(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveAllComposition@DCompositionInfo@CLazyModule@@QEAAXXZ
pub unsafe fn CLazyModule_DCompositionInfo_RemoveAllComposition(this: *mut CLazyModule_DCompositionInfo) -> () {
    let address = crate::resolve(0x59164);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule_DCompositionInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveComposition@DCompositionInfo@CLazyModule@@QEAAJ_NPEA_N@Z
pub unsafe fn CLazyModule_DCompositionInfo_RemoveComposition(this: *mut CLazyModule_DCompositionInfo, p0: bool, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule_DCompositionInfo, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveGlobalDCompositionInfo@CLazyModule@@QEAAXPEAUHWND__@@PEAUIUnknown@@_N@Z
pub unsafe fn CLazyModule_RemoveGlobalDCompositionInfo(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x592ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReportJournal@CModule@@QEAAXXZ
pub unsafe fn CModule_ReportJournal(this: *mut CModule) -> () {
    let address = crate::resolve(0x5947c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z
pub unsafe fn CModule_SDKLoadLibraryW(this: *mut CModule, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5950c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CModule, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SafeAddUse@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAHXZ
pub unsafe fn CMTUseCountedObjectRootEx_struct_ILockOwner_SafeAddUse(this: *mut CMTUseCountedObjectRootEx_struct_ILockOwner) -> i32 {
    let address = crate::resolve(0x596e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObjectRootEx_struct_ILockOwner) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSwapChain@DCompositionInfo@CLazyModule@@AEAAJ_NPEAUIUnknown@@@Z
pub unsafe fn CLazyModule_DCompositionInfo_SetSwapChain(this: *mut CLazyModule_DCompositionInfo, p0: bool, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x598c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule_DCompositionInfo, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn Microsoft_WRL_FtmBase_UnmarshalInterface(this: *mut Microsoft_WRL_FtmBase, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_FtmBase, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateComposition@DCompositionInfo@CLazyModule@@QEAAJ_NPEAUIUnknown@@PEAUHWND__@@1@Z
pub unsafe fn CLazyModule_DCompositionInfo_UpdateComposition(this: *mut CLazyModule_DCompositionInfo, p0: bool, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule_DCompositionInfo, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateGlobalDCompositionInfo@CLazyModule@@QEAAXPEAUHWND__@@PEAUIUnknown@@_N1@Z
pub unsafe fn CLazyModule_UpdateGlobalDCompositionInfo(this: *mut CLazyModule, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5a0f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLazyModule, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@PEAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CMTUseCountedObject_class_CDXGIIndirectSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5cc00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIFactory_CreateSwapChain@@QEAA@PEAXPEBUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEBQEAUIDXGISwapChain@@@Z
pub unsafe fn CETWEvent_IDXGIFactory_CreateSwapChain_CETWEvent_IDXGIFactory_CreateSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5cd44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGIFactory_GetWindowAssociation@@QEAA@PEAXPEBQEAUHWND__@@@Z
pub unsafe fn CETWEvent_IDXGIFactory_GetWindowAssociation_CETWEvent_IDXGIFactory_GetWindowAssociation(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5ce4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_com_error@@QEAA@AEBV0@@Z
pub unsafe fn com_error_com_error_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5cf14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@QEAA@XZ
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4(this: *mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4) -> () {
    let address = crate::resolve(0x5cf5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@QEAA@XZ
pub unsafe fn CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy(this: *mut CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> () {
    let address = crate::resolve(0x5cf68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain4@@@@QEAA@XZ
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4_CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4) -> () {
    let address = crate::resolve(0x5cfa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_CMTUseCountedObject_class_CDXGIIndirectSwapChain_2(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x5cfd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_CMTUseCountedObject_class_CDXGISwapChainApplicationClass_2(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> () {
    let address = crate::resolve(0x5d038);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$unique_usecntptr@UIDXGIFenceInternal@@@@QEAA@XZ
pub unsafe fn unique_usecntptr_struct_IDXGIFenceInternal_unique_usecntptr_struct_IDXGIFenceInternal(this: *mut unique_usecntptr_struct_IDXGIFenceInternal) -> () {
    let address = crate::resolve(0x5d168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_usecntptr_struct_IDXGIFenceInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1AutoHSDB@@QEAA@XZ
pub unsafe fn AutoHSDB_AutoHSDB(this: *mut AutoHSDB) -> () {
    let address = crate::resolve(0x5d230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHSDB) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIAdapter@@QEAA@XZ
pub unsafe fn CDXGIAdapter_CDXGIAdapter(this: *mut CDXGIAdapter) -> () {
    let address = crate::resolve(0x5d264);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIBaseAdapter@@QEAA@XZ
pub unsafe fn CDXGIBaseAdapter_CDXGIBaseAdapter(this: *mut CDXGIBaseAdapter) -> () {
    let address = crate::resolve(0x5d338);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIBaseAdapter) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGISurfaceDIBSection@@QEAA@XZ
pub unsafe fn CDXGISurfaceDIBSection_CDXGISurfaceDIBSection(this: *mut CDXGISurfaceDIBSection) -> () {
    let address = crate::resolve(0x5d3c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISurfaceDIBSection) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGISwapChainApplicationClass@@QEAA@XZ
pub unsafe fn CDXGISwapChainApplicationClass_CDXGISwapChainApplicationClass(this: *mut CDXGISwapChainApplicationClass) -> () {
    let address = crate::resolve(0x5d418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainApplicationClass) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_CreateSwapChain@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_CreateSwapChain_CETWEvent_IDXGIFactory_CreateSwapChain_2(this: *mut CETWEvent_IDXGIFactory_CreateSwapChain) -> () {
    let address = crate::resolve(0x5d424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_CreateSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIFactory_GetWindowAssociation@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIFactory_GetWindowAssociation_CETWEvent_IDXGIFactory_GetWindowAssociation_2(this: *mut CETWEvent_IDXGIFactory_GetWindowAssociation) -> () {
    let address = crate::resolve(0x5d490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIFactory_GetWindowAssociation) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@QEAA@XZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x5d4fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1NotificationRecord@NotificationRegistry@@QEAA@XZ
pub unsafe fn NotificationRegistry_NotificationRecord_NotificationRecord(this: *mut NotificationRegistry_NotificationRecord) -> () {
    let address = crate::resolve(0x5d534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry_NotificationRecord) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1NotificationRegistry@@QEAA@XZ
pub unsafe fn NotificationRegistry_NotificationRegistry(this: *mut NotificationRegistry) -> () {
    let address = crate::resolve(0x5d544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1OcclusionFactoryData@@QEAA@XZ
pub unsafe fn OcclusionFactoryData_OcclusionFactoryData(this: *mut OcclusionFactoryData) -> () {
    let address = crate::resolve(0x5d544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OcclusionFactoryData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1StereoFactoryData@@QEAA@XZ
pub unsafe fn StereoFactoryData_StereoFactoryData(this: *mut StereoFactoryData) -> () {
    let address = crate::resolve(0x5d544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut StereoFactoryData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SAdapterDesc@@QEAA@XZ
pub unsafe fn SAdapterDesc_SAdapterDesc_4(this: *mut SAdapterDesc) -> () {
    let address = crate::resolve(0x5d568);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4SAdapterDesc@@QEAAAEAU0@AEBU0@@Z
pub unsafe fn SAdapterDesc_operator_2(this: *mut SAdapterDesc, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d81c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SAdapterDesc, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??R?$unique_usecntptr_deleter@UIDXGIFenceInternal@@@@QEBAXPEAUIDXGIFenceInternal@@@Z
pub unsafe fn unique_usecntptr_deleter_struct_IDXGIFenceInternal_operator(this: *const unique_usecntptr_deleter_struct_IDXGIFenceInternal, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5da98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const unique_usecntptr_deleter_struct_IDXGIFenceInternal, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??R?$unique_usecntptr_deleter@UIDXGIResource@@@@QEBAXPEAUIDXGIResource@@@Z
pub unsafe fn unique_usecntptr_deleter_struct_IDXGIResource_operator(this: *const unique_usecntptr_deleter_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5da98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const unique_usecntptr_deleter_struct_IDXGIResource, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_vector_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5db10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_scalar_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5db10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_vector_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5db50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAPEAXI@Z
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_scalar_deleting_destructor(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5db50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_AddRef(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x5db90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_ApplicationPresentationMode(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dbe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?ApplicationPresentationModeImpl@CDXGIFactory@@QEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_ApplicationPresentationModeImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5dca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CloseAdapters@CDXGIFactory@@AEAAXAEAU_D3DKMT_ENUMADAPTERS2@@P6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z
pub unsafe fn CDXGIFactory_CloseAdapters(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5de5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z
pub unsafe fn CDXGIFactory_CreateDecodeSwapChainForCompositionSurfaceHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ded0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateExclusiveWindowlessSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateExclusiveWindowlessSwapChain(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateIndirectSwapChainImpl@CDXGIFactory@@AEAAJPEAUIDXGIDevice@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z
pub unsafe fn CDXGIFactory_CreateIndirectSwapChainImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e2bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateOutputFromHandle@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAXPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGIFactory_CreateOutputFromHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e44c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChain_2(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDDA(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDDAFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAXPEAPEAUIDXGISwapChainDWM1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDDAFromHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ea10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDWM(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5eaa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainDWMFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAXPEAPEAUIDXGISwapChainDWM@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainDWMFromHandle(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ebe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForComposition@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForComposition(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ec80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForCoreWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ee10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForHwnd(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5efe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSwapChainForHwndImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z
pub unsafe fn CDXGIFactory_CreateSwapChainForHwndImpl(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5f14c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXPEAV1@@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5f400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CDXGIFactory_DumpObject(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5f430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DumpProducer@CDXGIFactory@@UEAAJXZ
pub unsafe fn CDXGIFactory_DumpProducer(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x5f790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ETWWrite@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_ETWWrite(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x5f998);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIFactory_EnumWarpAdapter(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5fe90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EscapeCB@@YAJPEAXPEBU_D3DDDICB_ESCAPE@@@Z
pub unsafe fn EscapeCB(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ffa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain_GetDevice(this: *mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@?QIDXGIIndirectSwapChain@@CDXGIIndirectSwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain__IDXGIIndirectSwapChain_GetParent(this: *mut CDXGIIndirectSwapChain__IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain__IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_GetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4_GetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGIFactory_GetPrivateData(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGISwapChain_GetPrivateData(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z
pub unsafe fn CDXGIFactory_GetSharedResourceAdapterLuid(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z
pub unsafe fn CDXGIFactory_GetSummaryInfoQueueMessageID(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x60f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z
pub unsafe fn CDXGIFactory_GetWindowAssociation(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CDXGISurfaceDIBSection@@QEAAJII@Z
pub unsafe fn CDXGISurfaceDIBSection_Init(this: *mut CDXGISurfaceDIBSection, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x61048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISurfaceDIBSection, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowCloaked@@YAHPEAUHWND__@@@Z
pub unsafe fn IsWindowCloaked(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x61164);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsWindowTransparent@@YAHPEAUHWND__@@PEAUtagWINDOWINFO@@@Z
pub unsafe fn IsWindowTransparent(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x611b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LOEnter@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_LOEnter(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x61290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOEnter@CLockOwner@@UEAAXXZ
pub unsafe fn CLockOwner_LOEnter(this: *mut CLockOwner) -> () {
    let address = crate::resolve(0x612b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockOwner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOLeave@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_LOLeave(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x612d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOLeave@CLockOwner@@UEAAXXZ
pub unsafe fn CLockOwner_LOLeave(this: *mut CLockOwner) -> () {
    let address = crate::resolve(0x612f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockOwner) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOTryEnter@CDXGIFactory@@UEAAHXZ
pub unsafe fn CDXGIFactory_LOTryEnter(this: *mut CDXGIFactory) -> i32 {
    let address = crate::resolve(0x61310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LOTryEnter@CLockOwner@@UEAAHXZ
pub unsafe fn CLockOwner_LOTryEnter(this: *mut CLockOwner) -> i32 {
    let address = crate::resolve(0x61330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockOwner) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?OnAltEnter@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_OnAltEnter(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x61348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_QueryInterface(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x61bc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CLockOwner@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CLockOwner_QueryInterface(this: *mut CLockOwner, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x61be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockOwner, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegistryAppOnHMDChangedCallback@CDXGIFactory@@SAX_NKPEAX@Z
pub unsafe fn CDXGIFactory_RegistryAppOnHMDChangedCallback(p0: bool, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x61c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(bool, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_Release(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x61c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CLockOwner@@UEAAKXZ
pub unsafe fn CLockOwner_Release(this: *mut CLockOwner) -> u32 {
    let address = crate::resolve(0x61d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CLockOwner) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFrontBufferRenderingMode@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJH@Z
pub unsafe fn CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy_SetFrontBufferRenderingMode(this: *mut CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, p0: i32) -> i32 {
    let address = crate::resolve(0x61dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateData(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x61e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGISwapChain_SetPrivateData(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x61e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@IEAAJAEBU_GUID@@IPEBXI@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateDataHelper(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x61eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4_SetPrivateDataInterface(this: *mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x62190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain_SetPrivateDataInterface(this: *mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x621c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGIFactory_SetPrivateDataInterface(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x621f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_SetPrivateDataInterface(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x62220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TryCreateWatchdogThread@CDXGIFactory@@QEAAXXZ
pub unsafe fn CDXGIFactory_TryCreateWatchdogThread(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x62250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_UCReleaseUse(this: *mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 {
    let address = crate::resolve(0x62390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGIIndirectSwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ
pub unsafe fn CMTUseCountedObject_class_CDXGISwapChainApplicationClass_UCReleaseUse(this: *mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> u32 {
    let address = crate::resolve(0x623c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CMTUseCountedObject_class_CDXGISwapChainApplicationClass) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147467263___class_Valid__2147024809___class_Valid__2005270523___class_Valid__2005270527___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x62dc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2147024809___class_DXGIContract_class_Valid_0___class_Valid__2147467262___class_Valid__2147467261___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270523___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x62e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z
pub unsafe fn dxgi_check_class_DXGIContract_class_Valid_0___class_Valid__2005270523___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp(p0: u32) -> u32 {
    let address = crate::resolve(0x62e64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGISwapChain_GetContainingOutput@@QEAA@PEAXPEBQEAUIDXGIOutput@@@Z
pub unsafe fn CETWEvent_IDXGISwapChain_GetContainingOutput_CETWEvent_IDXGISwapChain_GetContainingOutput(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x62e98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CETWEvent_IDXGISwapChain_ResizeTarget@@QEAA@PEAXPEBUDXGI_MODE_DESC@@@Z
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeTarget_CETWEvent_IDXGISwapChain_ResizeTarget(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x62f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetContainingOutput@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetContainingOutput_CETWEvent_IDXGISwapChain_GetContainingOutput_2(this: *mut CETWEvent_IDXGISwapChain_GetContainingOutput) -> () {
    let address = crate::resolve(0x63064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetContainingOutput) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_GetFrameStatistics@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_GetFrameStatistics_CETWEvent_IDXGISwapChain_GetFrameStatistics(this: *mut CETWEvent_IDXGISwapChain_GetFrameStatistics) -> () {
    let address = crate::resolve(0x630d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_GetFrameStatistics) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGISwapChain_ResizeTarget@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGISwapChain_ResizeTarget_CETWEvent_IDXGISwapChain_ResizeTarget_2(this: *mut CETWEvent_IDXGISwapChain_ResizeTarget) -> () {
    let address = crate::resolve(0x6313c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGISwapChain_ResizeTarget) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??4?$CComPtrEx@VCDXGIOutput@@@@QEAAPEAVCDXGIOutput@@PEAV1@@Z
pub unsafe fn CComPtrEx_class_CDXGIOutput_operator(this: *mut CComPtrEx_class_CDXGIOutput, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x631a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CComPtrEx_class_CDXGIOutput, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213125___class_Valid_142213121___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213125___class_Valid_142213121___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x632b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213125___class_Valid_142213121___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAAEAAC@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x632ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147467262___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x6335c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2147024809___class_Valid_142213121___class_Valid_142213129___class_Valid_142213125___class_Valid_142213127___class_Valid__2005270523___class_Valid__2005270486___class_Valid__2147024882___class_Valid__2005532292___class_Valid__2005270524___class_Valid__2005270494___class_Valid__2005270518___class_Valid_142213130___class_Valid_142213167___class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x63390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid_142213128___class_Valid__2005270523___class_Valid__2005532292___class_Valid__2005204990___class_Valid__2005270494___class_Valid__2005530518___class_Valid__2005530502___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x63400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid__2005270527___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBufferDecode@CDXGISwapChain@@QEAAJI@Z
pub unsafe fn CDXGISwapChain_AcquireBufferDecode(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x637a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireNextIndirectBuffer@CDXGISwapChain@@AEAAJXZ
pub unsafe fn CDXGISwapChain_AcquireNextIndirectBuffer(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x63830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?AddAppCompatHighDPIAwareRegKey@@YAXXZ
pub unsafe fn AddAppCompatHighDPIAwareRegKey() -> () {
    let address = crate::resolve(0x63a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?AddAppCompatPolicy@@YAXPEBDPEBU_EVENT_DESCRIPTOR@@@Z
pub unsafe fn AddAppCompatPolicy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x63a34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddUse@?$unique_usecntptr@UIDXGIResource@@@@AEAAXPEAUIDXGIResource@@@Z
pub unsafe fn unique_usecntptr_struct_IDXGIResource_AddUse(this: *mut unique_usecntptr_struct_IDXGIResource, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x63c64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut unique_usecntptr_struct_IDXGIResource, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_AddUseBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x63cd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AppPreventedFlip@CDXGISwapChain@@QEBAXXZ
pub unsafe fn CDXGISwapChain_AppPreventedFlip(this: *const CDXGISwapChain) -> () {
    let address = crate::resolve(0x63d58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Blt@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1K@Z
pub unsafe fn CDXGISwapChainWrapper_Blt(this: *mut CDXGISwapChainWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> () {
    let address = crate::resolve(0x63e58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?BltRegion@CDXGISwapChain@@QEAAXPEAUIDXGIResource@@0PEBUSUBRESOURCE_BLT_MAP@@PEAUHRGN__@@PEBUtagPOINT@@@Z
pub unsafe fn CDXGISwapChain_BltRegion(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x63ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMonitorPowerAndVidPnOwnership@CDXGISwapChain@@QEAAJXZ
pub unsafe fn CDXGISwapChain_CheckMonitorPowerAndVidPnOwnership(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x640f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@QEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH11@Z
pub unsafe fn CDXGISwapChain_CheckMultiplaneOverlaySupportInternal(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6412c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Combine@AutoHRGN@@QEAAHPEAUHRGN__@@H@Z
pub unsafe fn AutoHRGN_Combine(this: *mut AutoHRGN, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x64724);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertInvalidPresentCountToZero@CDXGISwapChain@@IEBAII@Z
pub unsafe fn CDXGISwapChain_ConvertInvalidPresentCountToZero(this: *const CDXGISwapChain, p0: u32) -> u32 {
    let address = crate::resolve(0x6476c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ConvertToKMT@CDXGISwapChain@@SAXPEBUDXGI_MULTIPLANE_OVERLAY_ATTRIBUTES@@PEAU_D3DKMT_MULTIPLANE_OVERLAY_ATTRIBUTES3@@@Z
pub unsafe fn CDXGISwapChain_ConvertToKMT(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x64798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateCompositionSurface@CDXGISwapChain@@IEAAJPEAPEAX@Z
pub unsafe fn CDXGISwapChain_CreateCompositionSurface(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64878);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateFocusProxyWindow@CDXGISwapChain@@QEAAXAEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_CreateFocusProxyWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x648b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateFullscreenProxy@CDXGISwapChain@@IEAAXPEBI@Z
pub unsafe fn CDXGISwapChain_CreateFullscreenProxy(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x649dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateHybridFSSurfaces@CDXGISwapChain@@AEAAJIIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@@Z
pub unsafe fn CDXGISwapChain_CreateHybridFSSurfaces(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64b38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxyFlipHelper@CDXGISwapChain@@AEAAJPEBUDXGI_SURFACE_DESC@@IIIIIPEAXPEBIPEAPEAUIDXGIResource@@_N4@Z
pub unsafe fn CDXGISwapChain_CreateProxyFlipHelper(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: bool, p10: bool) -> i32 {
    let address = crate::resolve(0x64f88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateWindowedIntermediateProxy@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_CreateWindowedIntermediateProxy(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x65304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateWindowedProxy@CDXGISwapChain@@IEAAXPEBI@Z
pub unsafe fn CDXGISwapChain_CreateWindowedProxy(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x65558);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EmulateScalingNone@CDXGISwapChain@@QEAAXAEAU_D3DKMT_PRESENT@@AEAU_D3DKMT_DIRTYREGIONS@@AEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_EmulateScalingNone(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x65920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z
pub unsafe fn CDXGISwapChain_EmulateXBOXBehavior(this: *mut CDXGISwapChain, p0: i32) -> () {
    let address = crate::resolve(0x65c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ExplicitSynch@CDXGISwapChain@@IEAAXI@Z
pub unsafe fn CDXGISwapChain_ExplicitSynch(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x65f1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FLOAT_to_SRGB@@YAMM@Z
pub unsafe fn FLOAT_to_SRGB(p0: f32) -> f32 {
    let address = crate::resolve(0x66154);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f32) -> f32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FlipHybridPrimary@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@IIPEAU_D3DKMT_PRESENT@@@Z
pub unsafe fn CDXGISwapChain_FlipHybridPrimary(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66198);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z
pub unsafe fn CDXGISwapChain_GetBackgroundColor(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z
pub unsafe fn CDXGISwapChain_GetBufferLayoutInfoTest(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x666b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainedOutputHwnd@@YAJPEAUHWND__@@AEBV?$CComPtr@VCDXGIFactory@@@ATL@@PEAVCDXGIAdapter@@PEAPEAUIDXGIOutput@@@Z
pub unsafe fn GetContainedOutputHwnd(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66954);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetContainingOutput(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingOutputImpl@CDXGISwapChain@@QEAAJPEAPEAUIDXGIOutput@@_N@Z
pub unsafe fn CDXGISwapChain_GetContainingOutputImpl(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x66c1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCoreWindow(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ
pub unsafe fn CDXGISwapChain_GetCurrentBackBufferIndex(this: *mut CDXGISwapChain) -> u32 {
    let address = crate::resolve(0x66e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCurrentCommandQueue(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentProxySurface@CDXGISwapChain@@IEAAPEAUIDXGIResource@@XZ
pub unsafe fn CDXGISwapChain_GetCurrentProxySurface(this: *mut CDXGISwapChain) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6709c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z
pub unsafe fn CDXGISwapChain_GetDesc1(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x670d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z
pub unsafe fn CDXGISwapChain_GetDestSize(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x671d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetDevice(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x672c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsPartner(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x672e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z
pub unsafe fn CDXGISwapChain_GetFrameStatisticsTest(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z
pub unsafe fn CDXGISwapChain_GetFullscreenDesc(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z
pub unsafe fn CDXGISwapChain_GetHwnd(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z
pub unsafe fn CDXGISwapChain_GetMatrixTransform(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x674a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMonitorRect@CDXGISwapChain@@IEBAHPEAUHWND__@@PEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetMonitorRect(this: *const CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x675d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayPriority@CDXGISwapChain@@IEAAXPEAH0@Z
pub unsafe fn CDXGISwapChain_GetMultiplaneOverlayPriority(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x67714);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetParent(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x677e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_GetRestrictToOutput(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z
pub unsafe fn CDXGISwapChain_GetRotation(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetSourceRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z
pub unsafe fn CDXGISwapChain_GetSourceSize(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_GetTargetRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ
pub unsafe fn CDXGISwapChain_HasProxyFrontBufferSurface(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x67c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IncrementPresentCount@CDXGISwapChain@@QEAAXXZ
pub unsafe fn CDXGISwapChain_IncrementPresentCount(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x67c64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InitCrossAdapterFence@CDXGISwapChain@@AEAAJAEAUCrossAdapterFence@1@@Z
pub unsafe fn CDXGISwapChain_InitCrossAdapterFence(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IntermediateProxyFlipBlit@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAXXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_IntermediateProxyFlipBlit(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> () {
    let address = crate::resolve(0x67e04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDWMPlane@CDXGISwapChain@@AEBA_NI@Z
pub unsafe fn CDXGISwapChain_IsDWMPlane(this: *const CDXGISwapChain, p0: u32) -> bool {
    let address = crate::resolve(0x67e8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain, u32) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIndirectUsingPrimaries@CDXGISwapChain@@AEAA_NPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_IsIndirectUsingPrimaries(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x67ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRectInSize@@YA_NPEBUtagRECT@@II@Z
pub unsafe fn IsRectInSize(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> bool {
    let address = crate::resolve(0x67fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsRedirected@CDXGISwapChain@@IEBA_NXZ
pub unsafe fn CDXGISwapChain_IsRedirected(this: *const CDXGISwapChain) -> bool {
    let address = crate::resolve(0x68028);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ
pub unsafe fn CDXGISwapChain_IsTemporaryMonoSupported(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x68060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTemporaryMonoSupportedImpl@CDXGISwapChain@@QEAAHXZ
pub unsafe fn CDXGISwapChain_IsTemporaryMonoSupportedImpl(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x680c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsVariableRefreshRateOverrideEligible@CDXGISwapChain@@IEAA_NI@Z
pub unsafe fn CDXGISwapChain_IsVariableRefreshRateOverrideEligible(this: *mut CDXGISwapChain, p0: u32) -> bool {
    let address = crate::resolve(0x680f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareIndirectPresent@CDXGISwapChain@@AEAAJI@Z
pub unsafe fn CDXGISwapChain_PrepareIndirectPresent(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x682e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareWindowedBltCrossAdapterSurface@CDXGISwapChain@@QEAAJXZ
pub unsafe fn CDXGISwapChain_PrepareWindowedBltCrossAdapterSurface(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x68428);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z
pub unsafe fn CDXGISwapChain__IDXGISwapChain4_Present1(this: *mut CDXGISwapChain__IDXGISwapChain4, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain__IDXGISwapChain4, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z
pub unsafe fn CDXGISwapChain_PresentBuffer(this: *mut CDXGISwapChain, p0: u32, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x68f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ProxyFlipBufferIndex@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_ProxyFlipBufferIndex(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 {
    let address = crate::resolve(0x69920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPublicUseCountWatcher_QueryInterface(this: *mut CPublicUseCountWatcher, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x699a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReCreateSwapchainBufferForProtection@CDXGISwapChain@@IEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_ReCreateSwapchainBufferForProtection(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x699bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecreateWindowedBuffers@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_RecreateWindowedBuffers(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x69c1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseLastIndirectBuffer@CDXGISwapChain@@AEAAJIPEAX@Z
pub unsafe fn CDXGISwapChain_ReleaseLastIndirectBuffer(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseRedirectionSurface@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_ReleaseRedirectionSurface(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x6a110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z
pub unsafe fn CDXGISwapChain_ReleaseUseBuffer(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6a1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z
pub unsafe fn CDXGISwapChain_ResizeTarget(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RestoreDesktopMode@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@@Z
pub unsafe fn CDXGISwapChain_CPrepWin32Sentinel_RestoreDesktopMode(this: *mut CDXGISwapChain_CPrepWin32Sentinel, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6a89c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain_CPrepWin32Sentinel, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RotateBackBufferIdentities@?$CRotateBackBufferIdentities@UCDXGISwapChainWrapper@@@@QEAAJ_N@Z
pub unsafe fn CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper_RotateBackBufferIdentities(this: *mut CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper, p0: bool) -> i32 {
    let address = crate::resolve(0x6a924);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RotateBackBufferIdentities@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@_N@Z
pub unsafe fn CDXGISwapChain_RotateBackBufferIdentities(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: bool) -> i32 {
    let address = crate::resolve(0x6abd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ScenarioResizeTarget@CDXGISwapChain@@IEAAJPEBUDXGI_MODE_DESC1@@@Z
pub unsafe fn CDXGISwapChain_ScenarioResizeTarget(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ad20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Set@AutoHRGN@@QEAAAEAV1@PEBUtagRECT@@@Z
pub unsafe fn AutoHRGN_Set(this: *mut AutoHRGN, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut AutoHRGN, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z
pub unsafe fn CDXGISwapChain_SetBackgroundColor(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDecodeBuffer@CDXGISwapChain@@IEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CDXGISwapChain_SetDecodeBuffer(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6b6f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDestSize@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SetDestSize(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x6b7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z
pub unsafe fn CDXGISwapChain_SetPresentDuration(this: *mut CDXGISwapChain, p0: u32) -> i32 {
    let address = crate::resolve(0x6b8d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPreviousBackBufferInitialized@CDXGISwapChain@@IEAAXI@Z
pub unsafe fn CDXGISwapChain_SetPreviousBackBufferInitialized(this: *mut CDXGISwapChain, p0: u32) -> () {
    let address = crate::resolve(0x6b930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_SetSourceRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b9d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_SetTargetRect(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6bad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SetupIndirectSwapChain@CDXGISwapChain@@AEAAJHPEAVCDXGIOutput@@PEA_N@Z
pub unsafe fn CDXGISwapChain_SetupIndirectSwapChain(this: *mut CDXGISwapChain, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6bbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ShouldTerminateOnIndirectStall@CDXGISwapChain@@AEAA_NXZ
pub unsafe fn CDXGISwapChain_ShouldTerminateOnIndirectStall(this: *mut CDXGISwapChain) -> bool {
    let address = crate::resolve(0x6bfdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapChainIndexToPresent@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_SwapChainIndexToPresent(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 {
    let address = crate::resolve(0x6c1d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapChainProxyIndexToPresent@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ
pub unsafe fn CFlipPresentToDWM_struct_CDXGISwapChainWrapper_SwapChainProxyIndexToPresent(this: *mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 {
    let address = crate::resolve(0x6c210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CFlipPresentToDWM_struct_CDXGISwapChainWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SynchronizeCurrentDisplayProperties@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_SynchronizeCurrentDisplayProperties(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x6c4e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TransformDirtyRegions@CDXGISwapChain@@QEAAXAEAU_D3DKMT_DIRTYREGIONS@@PEBUtagRECT@@@Z
pub unsafe fn CDXGISwapChain_TransformDirtyRegions(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6c644);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TransitionBackBuffer0ForProtection@CDXGISwapChain@@QEAAJXZ
pub unsafe fn CDXGISwapChain_TransitionBackBuffer0ForProtection(this: *mut CDXGISwapChain) -> i32 {
    let address = crate::resolve(0x6c79c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ
pub unsafe fn CPublicUseCountWatcher_UCBreakCyclicReferences(this: *mut CPublicUseCountWatcher) -> () {
    let address = crate::resolve(0x6c930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_UCEstablishCyclicReferences(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x6c950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ
pub unsafe fn CDXGISwapChain_UCEstablishCyclicReferences(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x6c950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ
pub unsafe fn CPublicUseCountWatcher_UCEstablishCyclicReferences(this: *mut CPublicUseCountWatcher) -> () {
    let address = crate::resolve(0x6c970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChain_UCQueryInterface(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPublicUseCountWatcher_UCQueryInterface(this: *mut CPublicUseCountWatcher, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6cab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPublicUseCountWatcher, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateEmulatedFrameStatistics@CDXGISwapChain@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z
pub unsafe fn CDXGISwapChain_UpdateEmulatedFrameStatistics(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6cdf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateMaxMinRect@FullscreenPresentInfo@@QEAAX_NAEAUtagRECT@@AEBU2@@Z
pub unsafe fn FullscreenPresentInfo_UpdateMaxMinRect(this: *mut FullscreenPresentInfo, p0: bool, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6cf2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FullscreenPresentInfo, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdatePrintScreenHandling@CDXGISwapChain@@IEAAXXZ
pub unsafe fn CDXGISwapChain_UpdatePrintScreenHandling(this: *mut CDXGISwapChain) -> () {
    let address = crate::resolve(0x6cf78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$TComObject@VCD3D12Device@@@@UEAA@XZ
pub unsafe fn TComObject_class_CD3D12Device_TComObject_class_CD3D12Device(this: *mut TComObject_class_CD3D12Device) -> () {
    let address = crate::resolve(0x6ddcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$TComObject@VCD3D12Device@@@@QEAA@XZ
pub unsafe fn TComObject_class_CD3D12Device__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut TComObject_class_CD3D12Device__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x6de00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$TComObject@VCD3D12Device@@@@UEAAPEAXI@Z
pub unsafe fn TComObject_class_CD3D12Device_vector_deleting_destructor(this: *mut TComObject_class_CD3D12Device, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6de20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$TComObject@VCD3D12Device@@@@UEAAPEAXI@Z
pub unsafe fn TComObject_class_CD3D12Device_scalar_deleting_destructor(this: *mut TComObject_class_CD3D12Device, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6de20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ApplySwapChainCreationStateFullScreen@CDXGISwapChainApplicationClass@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z
pub unsafe fn CDXGISwapChainApplicationClass_ApplySwapChainCreationStateFullScreen(this: *mut CDXGISwapChainApplicationClass, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6de60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainApplicationClass, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$TComObject@VCD3D12Device@@@@SAXAEBUTConstructorArgs@CD3D12Device@@PEAX1AEBU_GUID@@PEAPEAX@Z
pub unsafe fn TComObject_class_CD3D12Device_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6de6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$TComObject@VCD3D12Device@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn TComObject_class_CD3D12Device_QueryInterface(this: *mut TComObject_class_CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6df80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$TComObject@VCD3D12Device@@@@UEAAKXZ
pub unsafe fn TComObject_class_CD3D12Device_Release(this: *mut TComObject_class_CD3D12Device) -> u32 {
    let address = crate::resolve(0x6dfa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12Device) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_ResolveSharedResource(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6dff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ
pub unsafe fn DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase_operator_long(this: *mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 {
    let address = crate::resolve(0x6e218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_Valid__2005270527___class_Valid__2005270523___class_Valid__2005270517___class_Valid__2005270524___class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp__class_NoOp___class_DXGIContractHrBase) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z
pub unsafe fn CDXGISwapChain_CheckMultiplaneOverlaySupport(this: *mut CDXGISwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupport@CDXGISwapChainDWMLegacy@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z
pub unsafe fn CDXGISwapChainDWMLegacy_CheckMultiplaneOverlaySupport(this: *mut CDXGISwapChainDWMLegacy, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPresentDurationSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAI0@Z
pub unsafe fn CDXGISwapChainDWMLegacy_CheckPresentDurationSupport(this: *mut CDXGISwapChainDWMLegacy, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGISwapChain_GetCompositionSurface(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCompositionSurface@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAX@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetCompositionSurface(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingOutput@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAUIDXGIOutput@@@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetContainingOutput(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetDevice(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z
pub unsafe fn CDXGISwapChain_GetLogicalSurfaceHandle(this: *mut CDXGISwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLogicalSurfaceHandle@CDXGISwapChainDWMLegacy@@UEAAJPEA_K@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetLogicalSurfaceHandle(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetParent(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e6c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CDXGISwapChainDWMLegacy_GetPrivateData(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Present@CDXGISwapChainDWMLegacy@@UEAAJII@Z
pub unsafe fn CDXGISwapChainDWMLegacy_Present(this: *mut CDXGISwapChainDWMLegacy, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x6e710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeTarget@CDXGISwapChainDWMLegacy@@UEAAJPEBUDXGI_MODE_DESC@@@Z
pub unsafe fn CDXGISwapChainDWMLegacy_ResizeTarget(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFrontBufferRenderingMode@CDXGISwapChainDWMLegacy@@UEAAJH@Z
pub unsafe fn CDXGISwapChainDWMLegacy_SetFrontBufferRenderingMode(this: *mut CDXGISwapChainDWMLegacy, p0: i32) -> i32 {
    let address = crate::resolve(0x6ea00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z
pub unsafe fn CDXGISwapChain_SetHardwareProtection(this: *mut CDXGISwapChain, p0: i32) -> i32 {
    let address = crate::resolve(0x6ea20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJH@Z
pub unsafe fn CDXGISwapChainDWMLegacy_SetHardwareProtection(this: *mut CDXGISwapChainDWMLegacy, p0: i32) -> i32 {
    let address = crate::resolve(0x6eb10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CDXGISwapChainDWMLegacy_SetPrivateData(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6eb70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CDXGISwapChainDWMLegacy_SetPrivateDataInterface(this: *mut CDXGISwapChainDWMLegacy, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6eba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateFrameDuration@CDXGISwapChainDWMLegacy@@UEAAJI@Z
pub unsafe fn CDXGISwapChainDWMLegacy_SetPrivateFrameDuration(this: *mut CDXGISwapChainDWMLegacy, p0: u32) -> i32 {
    let address = crate::resolve(0x6ebe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapBuffers@CDXGISwapChain@@UEAAJII@Z
pub unsafe fn CDXGISwapChain_SwapBuffers(this: *mut CDXGISwapChain, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x6ec00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChain, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapBuffers@CDXGISwapChainDWMLegacy@@UEAAJII@Z
pub unsafe fn CDXGISwapChainDWMLegacy_SwapBuffers(this: *mut CDXGISwapChainDWMLegacy, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x6ecf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGISwapChainDWMLegacy, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@VideoMemoryBudgetModuleData@@QEAAJXZ
pub unsafe fn VideoMemoryBudgetModuleData_Init(this: *mut VideoMemoryBudgetModuleData) -> i32 {
    let address = crate::resolve(0x6f0fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut VideoMemoryBudgetModuleData) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsStereoEnabledInternal@StereoModuleData@@SA_NXZ
pub unsafe fn StereoModuleData_IsStereoEnabledInternal() -> bool {
    let address = crate::resolve(0x6f198);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidWindowMessage@NotificationRecord@NotificationRegistry@@QEBA_NXZ
pub unsafe fn NotificationRegistry_NotificationRecord_IsValidWindowMessage(this: *const NotificationRegistry_NotificationRecord) -> bool {
    let address = crate::resolve(0x6f218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NotificationRegistry_NotificationRecord) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn CDXGIFactory_RegisterOcclusionStatusWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusEvent(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusWinRTDisplayPropertiesCB(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6f3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn CDXGIFactory_RegisterStereoStatusWindow(this: *mut CDXGIFactory, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z
pub unsafe fn CDXGIAdapter_RegisterVideoMemoryBudgetChangeNotificationEvent(this: *mut CDXGIAdapter, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterWindowMessageA@NotificationRegistry@@QEAAJPEAUHWND__@@IPEAK@Z
pub unsafe fn NotificationRegistry_RegisterWindowMessageA(this: *mut NotificationRegistry, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f6c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NotificationRegistry, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z
pub unsafe fn CDXGIFactory_SetStereoEnabled(this: *mut CDXGIFactory, p0: i32) -> () {
    let address = crate::resolve(0x6f730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterAdaptersChangedEvent@CDXGIFactory@@UEAAJK@Z
pub unsafe fn CDXGIFactory_UnregisterAdaptersChangedEvent(this: *mut CDXGIFactory, p0: u32) -> i32 {
    let address = crate::resolve(0x6f970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z
pub unsafe fn CDXGIAdapter_UnregisterHardwareContentProtectionTeardownStatus(this: *mut CDXGIAdapter, p0: u32) -> () {
    let address = crate::resolve(0x6f9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z
pub unsafe fn CDXGIFactory_UnregisterStereoStatus(this: *mut CDXGIFactory, p0: u32) -> () {
    let address = crate::resolve(0x6fa70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ
pub unsafe fn CDXGIFactory_UnregisterStereoStatusWinRTDisplayPropertiesCB(this: *mut CDXGIFactory) -> () {
    let address = crate::resolve(0x6fae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIFactory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z
pub unsafe fn CDXGIAdapter_UnregisterVideoMemoryBudgetChangeNotification(this: *mut CDXGIAdapter, p0: u32) -> () {
    let address = crate::resolve(0x6fb30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIAdapter, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CComObject@VCDXGILightweightDevice@@@ATL@@QEAA@PEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_CComObject_class_CDXGILightweightDevice(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x70118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGIIndirectSwapChain@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CDXGIIndirectSwapChain_CDXGIIndirectSwapChain(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7017c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDXGILightweightDevice@@IEAA@XZ
pub unsafe fn CDXGILightweightDevice_CDXGILightweightDevice() -> () {
    let address = crate::resolve(0x7039c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GDI_THUNKS@@QEAA@XZ
pub unsafe fn GDI_THUNKS_GDI_THUNKS() -> () {
    let address = crate::resolve(0x70450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAA@XZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_CComObject_class_CDXGILightweightDevice_2(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> () {
    let address = crate::resolve(0x705ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGIIndirectSwapChain@@QEAA@XZ
pub unsafe fn CDXGIIndirectSwapChain_CDXGIIndirectSwapChain_2(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x70604);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDXGILightweightDevice@@IEAA@XZ
pub unsafe fn CDXGILightweightDevice_CDXGILightweightDevice_2(this: *mut CDXGILightweightDevice) -> () {
    let address = crate::resolve(0x7069c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CLock@CCriticalSection@@QEAA@XZ
pub unsafe fn CCriticalSection_CLock_CLock(this: *mut CCriticalSection_CLock) -> () {
    let address = crate::resolve(0x70794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CCriticalSection_CLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_vector_deleting_destructor(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x707b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAPEAXI@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_scalar_deleting_destructor(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x707b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Abandon@CDXGIIndirectSwapChain@@UEAAJXZ
pub unsafe fn CDXGIIndirectSwapChain_Abandon(this: *mut CDXGIIndirectSwapChain) -> i32 {
    let address = crate::resolve(0x707f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_AcquireBuffer(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x70830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_AddBuffer(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x708f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDXGIIndirectSwapChain@@AEAAXPEBU_SECURITY_ATTRIBUTES@@KPEBGKPEAPEAUIDXGIResource@@PEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_Create(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x70b28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CComObject@VCDXGILightweightDevice@@@ATL@@SAJPEAPEAV12@@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_CreateInstance(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x70ed4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureTextureTableSize@CDXGIIndirectSwapChain@@AEAAJI_N@Z
pub unsafe fn CDXGIIndirectSwapChain_EnsureTextureTableSize(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: bool) -> i32 {
    let address = crate::resolve(0x7123c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalConstruct@CDXGIIndirectSwapChain@@QEAAXAEBUTConstructorArgs@1@@Z
pub unsafe fn CDXGIIndirectSwapChain_FinalConstruct(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x712f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FinalRelease@CDXGIIndirectSwapChain@@QEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_FinalRelease(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x713e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FindTableSlot@CDXGIIndirectSwapChain@@AEAA_NPEAUIDXGIResource@@PEAI@Z
pub unsafe fn CDXGIIndirectSwapChain_FindTableSlot(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7148c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FlushDevice@CDXGIIndirectSwapChain@@AEAAXXZ
pub unsafe fn CDXGIIndirectSwapChain_FlushDevice(this: *mut CDXGIIndirectSwapChain) -> () {
    let address = crate::resolve(0x714d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeTableSlot@CDXGIIndirectSwapChain@@AEAAXI@Z
pub unsafe fn CDXGIIndirectSwapChain_FreeTableSlot(this: *mut CDXGIIndirectSwapChain, p0: u32) -> () {
    let address = crate::resolve(0x71554);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ
pub unsafe fn CDXGILightweightDevice_GetDeviceRemovedReason(this: *mut CDXGILightweightDevice) -> i32 {
    let address = crate::resolve(0x715f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z
pub unsafe fn CDXGIIndirectSwapChain_GetGlobalMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x716a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z
pub unsafe fn CDXGIIndirectSwapChain_GetMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x716c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMetaDataInternal@CDXGIIndirectSwapChain@@AEAAJIPEAXPEAI_N@Z
pub unsafe fn CDXGIIndirectSwapChain_GetMetaDataInternal(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: bool) -> i32 {
    let address = crate::resolve(0x716dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?HResultFromNT@CDXGIIndirectSwapChain@@CAJJ@Z
pub unsafe fn CDXGIIndirectSwapChain_HResultFromNT(p0: i32) -> i32 {
    let address = crate::resolve(0x71768);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InitThunks@CDXGIIndirectSwapChain@@AEAAJXZ
pub unsafe fn CDXGIIndirectSwapChain_InitThunks(this: *mut CDXGIIndirectSwapChain) -> i32 {
    let address = crate::resolve(0x717d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsNonSequenceConsumer@CDXGIIndirectSwapChain@@AEAA_NXZ
pub unsafe fn CDXGIIndirectSwapChain_IsNonSequenceConsumer(this: *mut CDXGIIndirectSwapChain) -> bool {
    let address = crate::resolve(0x719e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Open@CDXGIIndirectSwapChain@@AEAAXPEAXKHPEBG0K@Z
pub unsafe fn CDXGIIndirectSwapChain_Open(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32) -> () {
    let address = crate::resolve(0x71a04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, u32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?ProcessAcquire@CDXGIIndirectSwapChain@@AEAAJPEAU_D3DKMT_ACQUIRESWAPCHAIN@@PEAIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_ProcessAcquire(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71cac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_QueryInterface(this: *mut ATL_CComObject_class_CDXGILightweightDevice, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ
pub unsafe fn ATL_CComObject_class_CDXGILightweightDevice_Release(this: *mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 {
    let address = crate::resolve(0x71eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComObject_class_CDXGILightweightDevice) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_ReleaseBuffer(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFromSwapChain@CDXGILightweightDevice@@UEAAXXZ
pub unsafe fn CDXGILightweightDevice_ReleaseFromSwapChain(this: *mut CDXGILightweightDevice) -> () {
    let address = crate::resolve(0x722c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGILightweightDevice) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CDXGIIndirectSwapChain_RemoveBuffer(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x723d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetForOutput@CDXGIIndirectSwapChain@@QEAAJPEAUIDXGIOutput@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIIndirectSwapChain_SetForOutput(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetForOutput@CDXGIIndirectSwapChain@@UEAAJIII@Z
pub unsafe fn CDXGIIndirectSwapChain_SetForOutput_2(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x72520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_SetGlobalMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXH@Z
pub unsafe fn CDXGIIndirectSwapChain_SetMetaData(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x725c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?StopIndirectDisplaySession@CDXGIIndirectSwapChain@@UEAAXPEAUIDXGIOutput@@PEAUIUnknown@@@Z
pub unsafe fn CDXGIIndirectSwapChain_StopIndirectDisplaySession(this: *mut CDXGIIndirectSwapChain, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x72640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDXGIIndirectSwapChain_UCQueryInterface(this: *mut CDXGIIndirectSwapChain, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x726c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGIIndirectSwapChain, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainDDAEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChainDWM1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainDDAEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x73e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x73f6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCompositionEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCompositionEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x74064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForCoreWindowEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForCoreWindowEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> () {
    let address = crate::resolve(0x74160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LogCreateSwapChainForHwndEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChain1@@J@Z
pub unsafe fn CDXGITelemetryHelper_LogCreateSwapChainForHwndEvent(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: i32) -> () {
    let address = crate::resolve(0x74268);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?LogDXGI2FactoryCreateAttempt@CDXGITelemetryHelper@@QEAAXI@Z
pub unsafe fn CDXGITelemetryHelper_LogDXGI2FactoryCreateAttempt(this: *mut CDXGITelemetryHelper, p0: u32) -> () {
    let address = crate::resolve(0x74368);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LogFullscreenPresentInfo@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@AEBUFullscreenPresentInfo@@@Z
pub unsafe fn CDXGITelemetryHelper_LogFullscreenPresentInfo(this: *mut CDXGITelemetryHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x745f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LogMultiSwapChainPresentEvent@CDXGITelemetryHelper@@QEAAXXZ
pub unsafe fn CDXGITelemetryHelper_LogMultiSwapChainPresentEvent(this: *mut CDXGITelemetryHelper) -> () {
    let address = crate::resolve(0x74b10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LogTakeOwnershipCall@CDXGITelemetryHelper@@QEAAXXZ
pub unsafe fn CDXGITelemetryHelper_LogTakeOwnershipCall(this: *mut CDXGITelemetryHelper) -> () {
    let address = crate::resolve(0x74cbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Register@CDXGITelemetryHelper@@UEAAJXZ
pub unsafe fn CDXGITelemetryHelper_Register(this: *mut CDXGITelemetryHelper) -> i32 {
    let address = crate::resolve(0x74d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDXGITelemetryHelper) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReparentOutputs@@YAXPEAUSAdapterDesc@@0@Z
pub unsafe fn ReparentOutputs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x75518);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SOutputDesc@@QEAA@IAEBU_DISPLAY_DEVICEW@@_N@Z
pub unsafe fn SOutputDesc_SOutputDesc_2(p0: u32, p1: *mut ::core::ffi::c_void, p2: bool) -> () {
    let address = crate::resolve(0x756c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SOutputDesc@@QEAA@IPEBG_N1@Z
pub unsafe fn SOutputDesc_SOutputDesc_3(p0: u32, p1: *mut ::core::ffi::c_void, p2: bool, p3: bool) -> () {
    let address = crate::resolve(0x75768);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, bool, bool) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ProcessVideoMemoryReporting@@YAXP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZIPEAU_D3DKMT_SEGMENTSIZEINFO@@@Z
pub unsafe fn ProcessVideoMemoryReporting(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7580c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CUseCountedObject@VCD3D12Fence@@@@QEAA@PEAXAEBUTConstructorArgs@CD3D12Fence@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12Fence_CUseCountedObject_class_CD3D12Fence(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x758dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CUseCountedObject@VCD3D12Resource@@@@QEAA@PEAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_CUseCountedObject_class_CD3D12Resource(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x759dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CD3D12Device@@QEAA@AEBUTConstructorArgs@0@@Z
pub unsafe fn CD3D12Device_CD3D12Device(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x75ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SPerQueueTypeData@CD3D12Device@@QEAA@XZ
pub unsafe fn CD3D12Device_SPerQueueTypeData_SPerQueueTypeData() -> () {
    let address = crate::resolve(0x75e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0ScopedD3D12InternalDeviceChildCreation@@QEAA@PEAUID3D12DebugDeviceInternal@@@Z
pub unsafe fn ScopedD3D12InternalDeviceChildCreation_ScopedD3D12InternalDeviceChildCreation(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x75ecc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAA@XZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_CDelegatingUseCountedObject_class_CD3D12Resource(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> () {
    let address = crate::resolve(0x75f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CUseCountedObject@VCD3D12Fence@@@@UEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12Fence_CUseCountedObject_class_CD3D12Fence_2(this: *mut CUseCountedObject_class_CD3D12Fence) -> () {
    let address = crate::resolve(0x75f38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CUseCountedObject@VCD3D12Resource@@@@UEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_CUseCountedObject_class_CD3D12Resource_2(this: *mut CUseCountedObject_class_CD3D12Resource) -> () {
    let address = crate::resolve(0x76008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CD3D12Device@@QEAA@XZ
pub unsafe fn CD3D12Device_CD3D12Device_2(this: *mut CD3D12Device) -> () {
    let address = crate::resolve(0x760a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CUseCountedObject@VCD3D12Fence@@@@QEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12Fence__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CUseCountedObject_class_CD3D12Fence__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x7625c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CFinalReleaseSentinel@?$CUseCountedObject@VCD3D12Resource@@@@QEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource__CFinalReleaseSentinel_CFinalReleaseSentinel(this: *mut CUseCountedObject_class_CD3D12Resource__CFinalReleaseSentinel) -> () {
    let address = crate::resolve(0x762dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource__CFinalReleaseSentinel) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CUseCountedObject@VCD3D12Fence@@@@QEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12Fence__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CUseCountedObject_class_CD3D12Fence__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x762f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProtectFinalConstruct@?$CUseCountedObject@VCD3D12Resource@@@@QEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource__CProtectFinalConstruct_CProtectFinalConstruct(this: *mut CUseCountedObject_class_CD3D12Resource__CProtectFinalConstruct) -> () {
    let address = crate::resolve(0x76338);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource__CProtectFinalConstruct) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SPerNodeData@SPerQueueTypeData@CD3D12Device@@QEAA@XZ
pub unsafe fn CD3D12Device_SPerQueueTypeData_SPerNodeData_SPerNodeData_2(this: *mut CD3D12Device_SPerQueueTypeData_SPerNodeData) -> () {
    let address = crate::resolve(0x76380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device_SPerQueueTypeData_SPerNodeData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SPerQueueTypeData@CD3D12Device@@QEAA@XZ
pub unsafe fn CD3D12Device_SPerQueueTypeData_SPerQueueTypeData_2(this: *mut CD3D12Device_SPerQueueTypeData) -> () {
    let address = crate::resolve(0x763cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device_SPerQueueTypeData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1ScopedD3D12InternalDeviceChildCreation@@QEAA@XZ
pub unsafe fn ScopedD3D12InternalDeviceChildCreation_ScopedD3D12InternalDeviceChildCreation_2(this: *mut ScopedD3D12InternalDeviceChildCreation) -> () {
    let address = crate::resolve(0x76458);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ScopedD3D12InternalDeviceChildCreation) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SwapChainAssistantLocals@CD3D12Device@@QEAA@XZ
pub unsafe fn CD3D12Device_SwapChainAssistantLocals_SwapChainAssistantLocals(this: *mut CD3D12Device_SwapChainAssistantLocals) -> () {
    let address = crate::resolve(0x76488);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device_SwapChainAssistantLocals) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAPEAXI@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_vector_deleting_destructor(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x76500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAPEAXI@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_scalar_deleting_destructor(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x76500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CUseCountedObject@VCD3D12Fence@@@@UEAAPEAXI@Z
pub unsafe fn CUseCountedObject_class_CD3D12Fence_vector_deleting_destructor(this: *mut CUseCountedObject_class_CD3D12Fence, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x76540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CUseCountedObject@VCD3D12Fence@@@@UEAAPEAXI@Z
pub unsafe fn CUseCountedObject_class_CD3D12Fence_scalar_deleting_destructor(this: *mut CUseCountedObject_class_CD3D12Fence, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x76540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CUseCountedObject@VCD3D12Resource@@@@UEAAPEAXI@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_vector_deleting_destructor(this: *mut CUseCountedObject_class_CD3D12Resource, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x76580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CUseCountedObject@VCD3D12Resource@@@@UEAAPEAXI@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_scalar_deleting_destructor(this: *mut CUseCountedObject_class_CD3D12Resource, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x76580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_AcquireResource(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x765c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_AddRef(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x765f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Fence_AddRef(this: *mut CUseCountedObject_class_CD3D12Fence) -> u32 {
    let address = crate::resolve(0x76610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_AddRef(this: *mut CUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x76650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustPresentLimitSemaphore@CD3D12Device@@AEAAXI@Z
pub unsafe fn CD3D12Device_AdjustPresentLimitSemaphore(this: *mut CD3D12Device, p0: u32) -> () {
    let address = crate::resolve(0x76684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z
pub unsafe fn CD3D12Device_CheckDirectFlipSupport(this: *mut CD3D12Device, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CommandListSubmitted@SPerQueueTypeData@CD3D12Device@@QEAAXXZ
pub unsafe fn CD3D12Device_SPerQueueTypeData_CommandListSubmitted(this: *mut CD3D12Device_SPerQueueTypeData) -> () {
    let address = crate::resolve(0x76c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device_SPerQueueTypeData) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x76e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CUseCountedObject@VCD3D12Fence@@@@SAXAEBUTConstructorArgs@CD3D12Fence@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12Fence_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x76f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x76fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAXPEBUDXGI_SURFACE_DESC@@IIII2PEAPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_CreateSurfaceInternal(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSurfaceInternalExtended@CD3D12Device@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_CreateSurfaceInternalExtended(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: u32, p6: u32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x770bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CUseCountedObject@VCD3D12Fence@@@@SAXPEAV1@@Z
pub unsafe fn CUseCountedObject_class_CD3D12Fence_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x77910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CUseCountedObject@VCD3D12Resource@@@@SAXPEAV1@@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x77910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_UCDestroy(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> () {
    let address = crate::resolve(0x77910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ
pub unsafe fn CD3D12Device_DriverSupportsOverlays(this: *mut CD3D12Device) -> i32 {
    let address = crate::resolve(0x77940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@CD3D12Device@@UEAAHI@Z
pub unsafe fn CD3D12Device_Flush(this: *mut CD3D12Device, p0: u32) -> i32 {
    let address = crate::resolve(0x77c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAdapterKernelHandle@CD3D12Device@@AEAAJPEAI@Z
pub unsafe fn CD3D12Device_GetAdapterKernelHandle(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77cdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBaseAdapter@CD3D12Device@@AEAAJAEAV?$CComPtr@UIDXGIAdapter@@@ATL@@@Z
pub unsafe fn CD3D12Device_GetBaseAdapter(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77d4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentResourceAndCommandQueue@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX01@Z
pub unsafe fn CD3D12Device_GetCurrentResourceAndCommandQueue(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z
pub unsafe fn CD3D12Device_GetDesc(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ
pub unsafe fn CD3D12Device_GetDeviceRemovedReason(this: *mut CD3D12Device) -> i32 {
    let address = crate::resolve(0x78220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ
pub unsafe fn CD3D12Device_GetFlipExSemaphoreHandle(this: *mut CD3D12Device) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x78240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CD3D12Device_GetGammaCaps(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x782f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z
pub unsafe fn CD3D12Device_GetMultiplaneOverlayCaps(this: *mut CD3D12Device, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z
pub unsafe fn CD3D12Device_GetMultiplaneOverlayGroupCaps(this: *mut CD3D12Device, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSwapChainObject@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Device_GetSwapChainObject(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InsertImplicitSync@CD3D12Device@@UEAAJXZ
pub unsafe fn CD3D12Device_InsertImplicitSync(this: *mut CD3D12Device) -> i32 {
    let address = crate::resolve(0x78820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsXBOX@CD3D12Device@@UEAAHXZ
pub unsafe fn CD3D12Device_IsXBOX(this: *mut CD3D12Device) -> i32 {
    let address = crate::resolve(0x789c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?NodeIndexFromQueue@@YAIPEAUID3D12CommandQueue@@@Z
pub unsafe fn NodeIndexFromQueue(p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x78a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenFence@CD3D12Device@@UEAAJPEAXPEAPEAUIDXGIFenceInternal@@@Z
pub unsafe fn CD3D12Device_OpenFence(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Device_OpenSharedResource1(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Device_OpenSharedResource(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z
pub unsafe fn CD3D12Device_Present(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentExtended@CD3D12Device@@QEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIIPEAI@Z
pub unsafe fn CD3D12Device_PresentExtended(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78e1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_QueryInterface(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12Resource_QueryInterface(this: *mut CUseCountedObject_class_CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12Fence_QueryInterface(this: *mut CUseCountedObject_class_CD3D12Fence, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_Release(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x795b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Fence_Release(this: *mut CUseCountedObject_class_CD3D12Fence) -> u32 {
    let address = crate::resolve(0x795d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_Release(this: *mut CUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x796a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveDevice@CD3D12Device@@UEAAXJ@Z
pub unsafe fn CD3D12Device_RemoveDevice(this: *mut CD3D12Device, p0: i32) -> () {
    let address = crate::resolve(0x79770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReturnCreatedFence@CD3D12Device@@AEAAJJPEAUID3D12Fence@@_NAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Device_ReturnCreatedFence(this: *mut CD3D12Device, p0: i32, p1: *mut ::core::ffi::c_void, p2: bool, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7978c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, i32, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?ReturnCreatedResource@CD3D12Device@@AEAAJJPEAUIUnknown@@PEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@_NAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Device_ReturnCreatedResource(this: *mut CD3D12Device, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: bool, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetCurrentSwapchainBuffer@CD3D12Device@@QEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12Device_SetCurrentSwapchainBuffer(this: *mut CD3D12Device, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x79934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Device, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_UCAddUse(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x79a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12Resource_UCReleaseUse(this: *mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x79aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Fence_UCReleaseUse(this: *mut CUseCountedObject_class_CD3D12Fence) -> u32 {
    let address = crate::resolve(0x79ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Fence) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12Resource_UCReleaseUse(this: *mut CUseCountedObject_class_CD3D12Resource) -> u32 {
    let address = crate::resolve(0x79b00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12Resource) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CD3D12Resource@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CD3D12Resource_CD3D12Resource(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x79c64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CD3D12Resource@@QEAA@XZ
pub unsafe fn CD3D12Resource_CD3D12Resource_2(this: *mut CD3D12Resource) -> () {
    let address = crate::resolve(0x79d60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z
pub unsafe fn CD3D12Resource_CreateSharedHandle(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z
pub unsafe fn CD3D12Resource_CreateSharedHandleInternal(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CD3D12Resource_GetDesc(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Resource_GetDevice(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12Resource_GetParent(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CD3D12Resource_GetPrivateData(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CD3D12Resource_SetPrivateData(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CD3D12Resource_SetPrivateDataInterface(this: *mut CD3D12Resource, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Resource, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CD3D12Fence@@QEAA@XZ
pub unsafe fn CD3D12Fence_CD3D12Fence(this: *mut CD3D12Fence) -> () {
    let address = crate::resolve(0x7a118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Fence) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSharedHandle@CD3D12Fence@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z
pub unsafe fn CD3D12Fence_CreateSharedHandle(this: *mut CD3D12Fence, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12Fence, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnderlyingHwnd@@YAPEAUHWND__@@PEAUIUnknown@@@Z
pub unsafe fn GetUnderlyingHwnd(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7a1a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegDWORD@@YA_NPEAUHKEY__@@PEBDPEAK@Z
pub unsafe fn RegDWORD(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a34c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegDWORDPresentAndNonZero@@YA_NPEAUHKEY__@@PEBD@Z
pub unsafe fn RegDWORDPresentAndNonZero(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a3b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CRegistryWatcher@@QEAA@XZ
pub unsafe fn CRegistryWatcher_CRegistryWatcher(this: *mut CRegistryWatcher) -> () {
    let address = crate::resolve(0x7a418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRegistryWatcher) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?WaitCallback@@YAXPEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_WAIT@@K@Z
pub unsafe fn WaitCallback(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> () {
    let address = crate::resolve(0x7a430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?WaitWorker@@YAXPEAVCRegistryWatcher@@PEAU_TP_WAIT@@@Z
pub unsafe fn WaitWorker(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7a454);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DwmUpdateProxyWindow@@YAXPEAUHWND__@@0@Z
pub unsafe fn DwmUpdateProxyWindow(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7a950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_5986ec43f0e105ef3c40cdb4e3b8b8d4>@@CAXXZ
pub unsafe fn lambda_5986ec43f0e105ef3c40cdb4e3b8b8d4_lambda_invoker_cdecl() -> () {
    let address = crate::resolve(0x7acc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ??$DirectXDatabaseAccessError@_NHAEAJAEAPEBGIAEAPEBGW4DX_DB_SOURCE@@@DirectXDatabaseHelperTelemetry@@SAX$$QEA_N$$QEAHAEAJAEAPEBG$$QEAI3$$QEAW4DX_DB_SOURCE@@@Z
pub unsafe fn DirectXDatabaseHelperTelemetry_DirectXDatabaseAccessError_bool__int__long____unsigned_short_const______unsigned_int__unsigned_short_const______enum_DX_DB_SOURCE(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7ad28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ??$DirectXDatabaseConfigAccessError@_NHAEAJIAEAW4DX_DB_SOURCE@@@DirectXDatabaseHelperTelemetry@@SAX$$QEA_N$$QEAHAEAJ$$QEAIAEAW4DX_DB_SOURCE@@@Z
pub unsafe fn DirectXDatabaseHelperTelemetry_DirectXDatabaseConfigAccessError_bool__int__long____unsigned_int__enum_DX_DB_SOURCE(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7ae4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EDirectXDatabaseHelperLogging@@UEAAPEAXI@Z
pub unsafe fn DirectXDatabaseHelperLogging_vector_deleting_destructor(this: *mut DirectXDatabaseHelperLogging, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7b7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DirectXDatabaseHelperLogging, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EDirectXDatabaseHelperTelemetry@@UEAAPEAXI@Z
pub unsafe fn DirectXDatabaseHelperTelemetry_vector_deleting_destructor(this: *mut DirectXDatabaseHelperTelemetry, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7b7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DirectXDatabaseHelperTelemetry, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDirectXDatabaseHelperLogging@@UEAAPEAXI@Z
pub unsafe fn DirectXDatabaseHelperLogging_scalar_deleting_destructor(this: *mut DirectXDatabaseHelperLogging, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7b7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DirectXDatabaseHelperLogging, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDirectXDatabaseHelperTelemetry@@UEAAPEAXI@Z
pub unsafe fn DirectXDatabaseHelperTelemetry_scalar_deleting_destructor(this: *mut DirectXDatabaseHelperTelemetry, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7b7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DirectXDatabaseHelperTelemetry, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDeviceApplicableForDxDb@@YAJAEA_N@Z
pub unsafe fn IsDeviceApplicableForDxDb(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7bea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?LogError@@YAXJPEBDP6AXJ00H@Z@Z
pub unsafe fn LogError(p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7c0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InitDatabase@SdbHelper@@QEAAJPEBGP6AXJPEBD1H@Z@Z
pub unsafe fn SdbHelper_InitDatabase(this: *mut SdbHelper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7cfdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SdbHelper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryDirectXDatabaseImpl@SdbHelper@@AEAAJPEBGKPEAXPEAI0_NP6AXJPEBD4H@Z@Z
pub unsafe fn SdbHelper_QueryDirectXDatabaseImpl(this: *mut SdbHelper, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: bool, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SdbHelper, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@AutoString@PerAppUserSettingsHelper@@QEAAXXZ
pub unsafe fn PerAppUserSettingsHelper_AutoString_Free(this: *mut PerAppUserSettingsHelper_AutoString) -> () {
    let address = crate::resolve(0x7d924);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut PerAppUserSettingsHelper_AutoString) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SearchStringForValueName@@YAHPEBG0PEA_KPEAG@Z
pub unsafe fn SearchStringForValueName(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d954);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_c7842ee9efe6d7aec247569422dc4ef7>@@CAXXZ
pub unsafe fn lambda_c7842ee9efe6d7aec247569422dc4ef7_lambda_invoker_cdecl() -> () {
    let address = crate::resolve(0x7da80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?LogDuplicateAppEntryInDatabase@DirectXDatabaseHelperTelemetry@@SAXPEBGIIPEAU_GUID@@0I@Z
pub unsafe fn DirectXDatabaseHelperTelemetry_LogDuplicateAppEntryInDatabase(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32) -> () {
    let address = crate::resolve(0x7df68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?SanitizeProcessName@DirectXDatabaseHelperTelemetry@@SAPEBGPEBG@Z
pub unsafe fn DirectXDatabaseHelperTelemetry_SanitizeProcessName(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7e120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?PiiFilterpAddEnvironment@@YAJPEAU_PII_FILTER@@@Z
pub unsafe fn PiiFilterpAddEnvironment(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e8f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?PiiFilterpAddItemSorted@@YAJPEAU_PII_FILTER@@PEAG1@Z
pub unsafe fn PiiFilterpAddItemSorted(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7eae4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?PiiFilterpAddProfiles@@YAJPEAU_PII_FILTER@@@Z
pub unsafe fn PiiFilterpAddProfiles(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7eb98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

