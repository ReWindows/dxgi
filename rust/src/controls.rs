//! FFI bindings for `controls`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "dxgi", kind = "raw-dylib"))]
unsafe extern "C" {
    /// Method | PE Export | ABI __cdecl | ?DeviceCompletedHWNDFullscreenTransition@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXXZ
    #[link_name = "?DeviceCompletedHWNDFullscreenTransition@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXXZ"]
    pub fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_DeviceCompletedHWNDFullscreenTransition(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> ();

    /// Method | PE Export | ABI __cdecl | ?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ
    #[link_name = "?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ"]
    pub fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_LUCBeginLayerDestruction(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> ();

    /// Method | PE Export | ABI __cdecl | ?LUCBeginLayerDestruction@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ
    #[link_name = "?LUCBeginLayerDestruction@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ"]
    pub fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_LUCBeginLayerDestruction(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> ();

    /// Method | PE Export | ABI __cdecl | ?ReleaseResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z
    #[link_name = "?ReleaseResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z"]
    pub fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_ReleaseResource(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> ();

    /// Accessor | PE Export | ABI __cdecl | ?SetTransitionalPrimaryResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z
    #[link_name = "?SetTransitionalPrimaryResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z"]
    pub fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_SetTransitionalPrimaryResource(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> ();

    /// Method | PE Export | ABI __cdecl | ?UCBreakCyclicReferences@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXXZ
    #[link_name = "?UCBreakCyclicReferences@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXXZ"]
    pub fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_UCBreakCyclicReferences(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> ();

    /// Method | PE Export | ABI __cdecl | ?UCEstablishCyclicReferences@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXXZ
    #[link_name = "?UCEstablishCyclicReferences@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXXZ"]
    pub fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_UCEstablishCyclicReferences(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> ();

    /// Method | PE Export | ABI __cdecl | ?Unmap@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@I@Z
    #[link_name = "?Unmap@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@I@Z"]
    pub fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_Unmap(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: u32) -> ();

    /// Method | PE Export | ABI __cdecl | ?CreateSubresourceSurface@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAPEAUIDXGISurface2@@@Z
    #[link_name = "?CreateSubresourceSurface@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAPEAUIDXGISurface2@@@Z"]
    pub fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CreateSubresourceSurface(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32, p1: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetContextResolver@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAPEAX@Z
    #[link_name = "?GetContextResolver@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAPEAX@Z"]
    pub fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetContextResolver(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?GetSharedHandle@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAPEAX@Z
    #[link_name = "?GetSharedHandle@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAPEAX@Z"]
    pub fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetSharedHandle(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> i32;

    /// Method | PE Export | ABI __cdecl | ?Map@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z
    #[link_name = "?Map@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z"]
    pub fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_Map(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32;

    /// Method | PE Export | ABI __cdecl | ?Map@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z
    #[link_name = "?Map@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z"]
    pub fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_Map(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: u32) -> i32;

    /// Method | PE Export | ABI __cdecl | ?PresentMultiplaneOverlay@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z
    #[link_name = "?PresentMultiplaneOverlay@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z"]
    pub fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_PresentMultiplaneOverlay(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?SetEvictionPriority@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJI@Z
    #[link_name = "?SetEvictionPriority@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJI@Z"]
    pub fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_SetEvictionPriority(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32) -> i32;

    /// Accessor | PE Export | ABI __cdecl | ?SetHardwareProtection@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@H@Z
    #[link_name = "?SetHardwareProtection@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@H@Z"]
    pub fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_SetHardwareProtection(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: i32) -> i32;

    /// Method | PE Export | ABI __cdecl | ?Unmap@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJXZ
    #[link_name = "?Unmap@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJXZ"]
    pub fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_Unmap(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJXZ"]
    pub fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_LUCCompleteLayerConstruction(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> i32;

    /// Method | PE Export | ABI __cdecl | ?LUCCompleteLayerConstruction@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJXZ
    #[link_name = "?LUCCompleteLayerConstruction@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJXZ"]
    pub fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_LUCCompleteLayerConstruction(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> i32;

    /// Method | PE Export | ABI __cdecl | ?RotateResourceIdentities@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z
    #[link_name = "?RotateResourceIdentities@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z"]
    pub fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_RotateResourceIdentities(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32;

}

/// Method | PDB Internal | ABI __cdecl | ?QueryBlockListDatabase@CDriverBlockList@@AEBA_NPEBGQEAGPEAKPEAX@Z
pub unsafe fn CDriverBlockList_QueryBlockListDatabase(this: *const CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1b3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAdapterDriverVersionBlocked@CDriverBlockList@@AEBA_NAEBUSAdapterDesc@@PEAX@Z
pub unsafe fn CDriverBlockList_IsAdapterDriverVersionBlocked(this: *const CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1c4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDriverBlockList@@QEAA@XZ
pub unsafe fn CDriverBlockList_CDriverBlockList(this: *mut CDriverBlockList) -> () {
    let address = crate::resolve(0xc668);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDriverBlockList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAdapterBlocked@CDriverBlockList@@QEAA_NAEBUSAdapterDesc@@PEAPEAX@Z
pub unsafe fn CDriverBlockList_IsAdapterBlocked(this: *mut CDriverBlockList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0xc6c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDriverBlockList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CDriverBlockList@@QEAA@XZ
pub unsafe fn CDriverBlockList_CDriverBlockList_2() -> () {
    let address = crate::resolve(0xc820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?CheckMultiplaneOverlaySupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CheckMultiplaneOverlaySupport(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHardwareProtectionCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAH0@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetHardwareProtectionCaps(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEvictionPriority@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAI@Z
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetEvictionPriority(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x203f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUsage@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAI@Z
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetUsage(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x203f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_UCAddUse(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 {
    let address = crate::resolve(0x20860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_AddRef(this: *mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 {
    let address = crate::resolve(0x208f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@UID3D11Texture2D@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_struct_ID3D11Texture2D_CComPtr_struct_ID3D11Texture2D(this: *mut ATL_CComPtr_struct_ID3D11Texture2D) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_struct_ID3D11Texture2D) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CComPtr@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@ATL@@QEAA@XZ
pub unsafe fn ATL_CComPtr_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CComPtr_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList(this: *mut ATL_CComPtr_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () {
    let address = crate::resolve(0x324c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CComPtr_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CETWEvent_IDXGIOutput_GetDisplayModeList@@QEAA@XZ
pub unsafe fn CETWEvent_IDXGIOutput_GetDisplayModeList_CETWEvent_IDXGIOutput_GetDisplayModeList(this: *mut CETWEvent_IDXGIOutput_GetDisplayModeList) -> () {
    let address = crate::resolve(0x3ba24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CETWEvent_IDXGIOutput_GetDisplayModeList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@AEBUTConstructorArgs@0@@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x469d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x46c48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@QEAA@PEAXAEBUTConstructorArgs@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x46d58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@QEAA@PEAXAEBUTConstructorArgs@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@PEAUILockOwner@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x46f24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@QEAA@PEAXAEBUTConstructorArgs@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x46fec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_2(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () {
    let address = crate::resolve(0x47488);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAA@XZ
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_2(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () {
    let address = crate::resolve(0x47578);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAA@XZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_2(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () {
    let address = crate::resolve(0x475d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAA@XZ
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_2(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () {
    let address = crate::resolve(0x47668);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAA@XZ
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_2(this: *mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () {
    let address = crate::resolve(0x476a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAPEAXI@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vector_deleting_destructor(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAPEAXI@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_scalar_deleting_destructor(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAPEAXI@Z
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vector_deleting_destructor(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAPEAXI@Z
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_scalar_deleting_destructor(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_E?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAPEAXI@Z
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vector_deleting_destructor(this: *mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_G?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAPEAXI@Z
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_scalar_deleting_destructor(this: *mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AcquireResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_AcquireResource(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_AddRef(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 {
    let address = crate::resolve(0x48010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_AddRef(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 {
    let address = crate::resolve(0x48080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustPresentLimitSemaphore@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@AEAAXI@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_AdjustPresentLimitSemaphore(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32) -> () {
    let address = crate::resolve(0x480b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckDirectFlipSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAUIDXGIResource@@0PEAH@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CheckDirectFlipSupport(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckPresentDurationSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIIPEAI0@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CheckPresentDurationSupport(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@SAXAEBUTConstructorArgs@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@SAXAEBUTConstructorArgs@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x490a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@SAXAEBUTConstructorArgs@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@PEAX1AEBU_GUID@@PEAPEAX@Z
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CreateInstance(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4917c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSharedHandle@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CreateSharedHandle(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSurfaceInternal@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEAPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CreateSurfaceInternal(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSurfaceInternalExtended@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_CreateSurfaceInternalExtended(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x492fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// Method | PDB Internal | ABI __cdecl | ?Delete@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@SAXPEAV1@@Z
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_Delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a9d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_UCDestroy(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () {
    let address = crate::resolve(0x4a9d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyTrackedFence@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_DestroyTrackedFence(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4aa00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DriverSupportsOverlays@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHXZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_DriverSupportsOverlays(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> i32 {
    let address = crate::resolve(0x4aa20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHI@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_Flush(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32) -> i32 {
    let address = crate::resolve(0x4b8e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetDesc(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDesc@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetDesc(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDevice@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetDevice(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDeviceRemovedReason@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJXZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetDeviceRemovedReason(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> i32 {
    let address = crate::resolve(0x4c2b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFlipExSemaphoreHandle@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAPEAXXZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetFlipExSemaphoreHandle(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4c2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGammaCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetGammaCaps(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetMultiplaneOverlayCaps(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMultiplaneOverlayGroupCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetMultiplaneOverlayGroupCaps(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParent@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetParent(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrivateData@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_GetPrivateData(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsXBOX@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHXZ
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_IsXBOX(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> i32 {
    let address = crate::resolve(0x4d3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenSharedResource1@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_OpenSharedResource1(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenSharedResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_OpenSharedResource(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4de30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Present@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_Present(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?PresentExtended@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAAJPEBUDXGI_PRESENTSURFACE@@PEBQEAUIDXGIResource@@IPEAU3@PEAXIIPEAHPEAI@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_PresentExtended(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4df3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_QueryInterface(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_QueryInterface(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_QueryInterface(this: *mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_Release(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 {
    let address = crate::resolve(0x4e7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_Release(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 {
    let address = crate::resolve(0x4e8e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_Release(this: *mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 {
    let address = crate::resolve(0x4e9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseSurfaces@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAAXPEBQEAUIDXGIResource@@IPEAU2@@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_ReleaseSurfaces(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ea34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveDevice@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXJ@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_RemoveDevice(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: i32) -> () {
    let address = crate::resolve(0x4eb00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResolveSharedResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_ResolveSharedResource(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ec10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReturnCreatedResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@AEAAJJPEAUIUnknown@@PEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@_NAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_ReturnCreatedResource(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: bool, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ec20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDisplayMode@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@@Z
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_SetDisplayMode(this: *mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ed30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateData@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@IPEBX@Z
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_SetPrivateData(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ed90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPrivateDataInterface@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
pub unsafe fn CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_SetPrivateDataInterface(this: *mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UCAddUse@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_UCAddUse(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 {
    let address = crate::resolve(0x4f5f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCDestroy@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_UCDestroy(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () {
    let address = crate::resolve(0x4f610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ
pub unsafe fn CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_UCReleaseUse(this: *mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 {
    let address = crate::resolve(0x4f620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UCReleaseUse@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ
pub unsafe fn CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_UCReleaseUse(this: *mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 {
    let address = crate::resolve(0x4f670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList) -> u32 = ::core::mem::transmute(address);
    f(this)
}

