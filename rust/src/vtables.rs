//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `CDXGIResourceImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>'}", rva: 0x61400, first_slot: 0, slot_count: 24, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapterInternal2'}", rva: 0x614C0, first_slot: 24, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'", rva: 0x61530, first_slot: 38, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `CLockedFactoryChild'}", rva: 0x61560, first_slot: 44, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CModule::`vftable'", rva: 0x62038, first_slot: 46, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::`vftable'", rva: 0x62198, first_slot: 52, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutputPartner'}", rva: 0x622A0, first_slot: 55, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutputDWM'}", rva: 0x622C0, first_slot: 59, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `CLockedIndirectFactoryChild<class CDXGIAdapter>'}", rva: 0x62318, first_slot: 70, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `CDXGIResourceImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>'}", rva: 0x62328, first_slot: 72, slot_count: 32, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `CLockedObject'}", rva: 0x62428, first_slot: 104, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `ILockOwner'}", rva: 0x62438, first_slot: 106, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryTest'}", rva: 0x62468, first_slot: 112, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryPartner'}", rva: 0x62488, first_slot: 116, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIDisplayControl'}", rva: 0x624C0, first_slot: 123, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIDebugProducer'}", rva: 0x624E8, first_slot: 128, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryDWM'}", rva: 0x62518, first_slot: 134, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryDWM2'}", rva: 0x62538, first_slot: 138, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryMedia'}", rva: 0x62560, first_slot: 143, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryInternal'}", rva: 0x62588, first_slot: 148, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIFactory4>'}", rva: 0x625B8, first_slot: 154, slot_count: 29, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainTest'}", rva: 0x62AD0, first_slot: 183, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGIDecodeSwapChain'}", rva: 0x62AF0, first_slot: 187, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainInternal'}", rva: 0x62B50, first_slot: 199, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainMedia'}", rva: 0x62B80, first_slot: 205, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainPartner'}", rva: 0x62BB0, first_slot: 211, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainXAML'}", rva: 0x62C08, first_slot: 222, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainDWM1'}", rva: 0x62C48, first_slot: 230, slot_count: 30, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IUseCounted2'}", rva: 0x62D38, first_slot: 260, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChain3'}", rva: 0x62D80, first_slot: 269, slot_count: 45, confidence: "likely" },
    VTableInfo { name: "const _com_error::`vftable'", rva: 0x63178, first_slot: 314, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CDXGIIUnknownNotifier<void, class CDXGIOutput>::`vftable'", rva: 0x63180, first_slot: 315, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const std::length_error::`vftable'", rva: 0x63198, first_slot: 318, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::error_category::`vftable'", rva: 0x631A8, first_slot: 320, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::_Generic_error_category::`vftable'", rva: 0x631D8, first_slot: 326, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::_Iostream_error_category::`vftable'", rva: 0x63220, first_slot: 332, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::_System_error_category::`vftable'", rva: 0x63278, first_slot: 338, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const type_info::`vftable'", rva: 0x645C0, first_slot: 344, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CSourceBits::`vftable'", rva: 0x64DA0, first_slot: 345, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CDXGKernelEnumeration::`vftable'", rva: 0x64DC8, first_slot: 350, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::bad_alloc::`vftable'", rva: 0x64DD8, first_slot: 352, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CLockedObject::`vftable'", rva: 0x6A7C8, first_slot: 354, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CLockedFactoryChild::`vftable'", rva: 0x6AAA0, first_slot: 356, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CPublicUseCountWatcher::`vftable'", rva: 0x6AD10, first_slot: 358, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'{for `CLockedIndirectFactoryChild<class CDXGIOutput>'}", rva: 0x6B528, first_slot: 367, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'{for `CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>'}", rva: 0x6B538, first_slot: 369, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const CSourceBitsDIBSection::`vftable'", rva: 0x6B5B8, first_slot: 385, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CSourceBitsExistingDXGISurface::`vftable'", rva: 0x6B5E0, first_slot: 390, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<4>::`vftable'", rva: 0x6B608, first_slot: 395, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<3>::`vftable'", rva: 0x6B610, first_slot: 396, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<2>::`vftable'", rva: 0x6B618, first_slot: 397, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<1>::`vftable'", rva: 0x6B620, first_slot: 398, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<0>::`vftable'", rva: 0x6B628, first_slot: 399, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `IUseCounted2'}", rva: 0x6B658, first_slot: 405, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `IDXGIIndirectSwapChain'}", rva: 0x6B6A0, first_slot: 414, slot_count: 17, confidence: "likely" },
    VTableInfo { name: "const TComObject<class CD3D12Device>::`vftable'", rva: 0x6B728, first_slot: 431, slot_count: 50, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapPool>::`vftable'{for `IDXGISwapChainInternal'}", rva: 0x6B908, first_slot: 481, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapPool>::`vftable'{for `IDXGIDebugSwapPool'}", rva: 0x6B938, first_slot: 487, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapPool>::`vftable'{for `IUseCounted2'}", rva: 0x6B980, first_slot: 496, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapPool>::`vftable'{for `IDXGISwapPool'}", rva: 0x6B9C8, first_slot: 505, slot_count: 15, confidence: "likely" },
    VTableInfo { name: "const CSwapBuffer::`vftable'", rva: 0x6BA40, first_slot: 520, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGISurface'}", rva: 0x6BA70, first_slot: 526, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResource1'}", rva: 0x6BAC8, first_slot: 537, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IUseCounted'}", rva: 0x6BB38, first_slot: 551, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGISurface'}", rva: 0x6BC20, first_slot: 562, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResource1'}", rva: 0x6BC78, first_slot: 573, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IUseCounted'}", rva: 0x6BCE8, first_slot: 587, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IDXGISurface'}", rva: 0x6BD40, first_slot: 598, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IDXGIResource1'}", rva: 0x6BD98, first_slot: 609, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IUseCounted'}", rva: 0x6BE08, first_slot: 623, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const InterfaceAndModuleRef::`vftable'", rva: 0x6BE48, first_slot: 631, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CD3D12Device::`vftable'", rva: 0x6BE68, first_slot: 635, slot_count: 49, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGILightweightDevice>::`vftable'", rva: 0x6BFF0, first_slot: 684, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CDXGILightweightDevice::`vftable'", rva: 0x6C040, first_slot: 694, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGI2Factory>::`vftable'", rva: 0x6C150, first_slot: 703, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGI2Display>::`vftable'", rva: 0x6C180, first_slot: 709, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGI2Enumeration>::`vftable'", rva: 0x6C1B8, first_slot: 716, slot_count: 6, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0x61400, slot: 0, byte_offset: 0, target_rva: 0x11AC0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIAdapter>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 1, byte_offset: 8, target_rva: 0x22490, target_id: Some("?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 2, byte_offset: 16, target_rva: 0x11900, target_id: Some("?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 3, byte_offset: 24, target_rva: 0x9FE0, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 4, byte_offset: 32, target_rva: 0x4C1B0, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 5, byte_offset: 40, target_rva: 0xA1B0, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 6, byte_offset: 48, target_rva: 0xCB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 7, byte_offset: 56, target_rva: 0xB370, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 8, byte_offset: 64, target_rva: 0xCD40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 9, byte_offset: 72, target_rva: 0xA7B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 10, byte_offset: 80, target_rva: 0xAF50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 11, byte_offset: 88, target_rva: 0xAD50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 12, byte_offset: 96, target_rva: 0x38E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 13, byte_offset: 104, target_rva: 0x55E70, target_id: Some("?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIAdapter::UnregisterHardwareContentProtectionTeardownStatus(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 14, byte_offset: 112, target_rva: 0x388E0, target_id: Some("?QueryVideoMemoryInfo@CDXGIAdapter@@UEAAJIW4DXGI_MEMORY_SEGMENT_GROUP@@PEAUDXGI_QUERY_VIDEO_MEMORY_INFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::QueryVideoMemoryInfo(unsigned int, enum DXGI_MEMORY_SEGMENT_GROUP, struct DXGI_QUERY_VIDEO_MEMORY_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 15, byte_offset: 120, target_rva: 0x38CD0, target_id: Some("?SetVideoMemoryReservation@CDXGIAdapter@@UEAAJIW4DXGI_MEMORY_SEGMENT_GROUP@@_K@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::SetVideoMemoryReservation(unsigned int, enum DXGI_MEMORY_SEGMENT_GROUP, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 16, byte_offset: 128, target_rva: 0x55B80, target_id: Some("?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::RegisterVideoMemoryBudgetChangeNotificationEvent(void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 17, byte_offset: 136, target_rva: 0x55F90, target_id: Some("?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIAdapter::UnregisterVideoMemoryBudgetChangeNotification(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 18, byte_offset: 144, target_rva: 0x223B0, target_id: Some("?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIDeviceSubObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 19, byte_offset: 152, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 20, byte_offset: 160, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 21, byte_offset: 168, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 22, byte_offset: 176, target_rva: 0x22C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61400, slot: 23, byte_offset: 184, target_rva: 0x11A80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 0, byte_offset: 0, target_rva: 0x22750, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 1, byte_offset: 8, target_rva: 0x22390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 2, byte_offset: 16, target_rva: 0x22890, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 3, byte_offset: 24, target_rva: 0x387C0, target_id: Some("?GetUMDDeviceSize@CDXGIBaseAdapter@@UEAA_KIII@Z"), target_name: Some("public: virtual uint64_t __cdecl CDXGIBaseAdapter::GetUMDDeviceSize(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 4, byte_offset: 32, target_rva: 0xC540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 5, byte_offset: 40, target_rva: 0xB500, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 6, byte_offset: 48, target_rva: 0x22400, target_id: Some("?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::RetireUsage(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 7, byte_offset: 56, target_rva: 0xB490, target_id: Some("?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::SetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 8, byte_offset: 64, target_rva: 0xB420, target_id: Some("?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::GetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 9, byte_offset: 72, target_rva: 0xCB40, target_id: Some("?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::IsWARP(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 10, byte_offset: 80, target_rva: 0x4B90, target_id: Some("?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGIBaseAdapter::GetPrimaryVidPnSourceId(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 11, byte_offset: 88, target_rva: 0xB400, target_id: Some("?WddmVersion@CDXGIBaseAdapter@@UEAA?AW4_QAI_DRIVERVERSION@@XZ"), target_name: Some("public: virtual enum _QAI_DRIVERVERSION __cdecl CDXGIBaseAdapter::WddmVersion(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 12, byte_offset: 96, target_rva: 0x388C0, target_id: Some("?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::MismatchedVendorLda(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614C0, slot: 13, byte_offset: 104, target_rva: 0x388A0, target_id: Some("?IsLda@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::IsLda(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61530, slot: 0, byte_offset: 0, target_rva: 0x22760, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61530, slot: 1, byte_offset: 8, target_rva: 0x224A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61530, slot: 2, byte_offset: 16, target_rva: 0x228A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61530, slot: 3, byte_offset: 24, target_rva: 0xA680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61530, slot: 4, byte_offset: 32, target_rva: 0xA620, target_id: Some("?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::CloseKernelHandle(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61530, slot: 5, byte_offset: 40, target_rva: 0x1E7F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61560, slot: 0, byte_offset: 0, target_rva: 0xF780, target_id: Some("?TakeLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61560, slot: 1, byte_offset: 8, target_rva: 0xF7A0, target_id: Some("?ReleaseLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62038, slot: 0, byte_offset: 0, target_rva: 0x44070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62038, slot: 1, byte_offset: 8, target_rva: 0x9DE0, target_id: Some("?Lock@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::Lock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62038, slot: 2, byte_offset: 16, target_rva: 0x9E00, target_id: Some("?Unlock@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::Unlock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62038, slot: 3, byte_offset: 24, target_rva: 0x22470, target_id: Some("?GetLockCount@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::GetLockCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62038, slot: 4, byte_offset: 32, target_rva: 0x44C00, target_id: Some("?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::GetGITPtr(struct IGlobalInterfaceTable * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62038, slot: 5, byte_offset: 40, target_rva: 0x44190, target_id: Some("?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z"), target_name: Some("public: virtual long __cdecl ATL::CAtlModuleT<class CModule>::AddCommonRGSReplacements(struct IRegistrarBase *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62198, slot: 0, byte_offset: 0, target_rva: 0x4BE10, target_id: Some("?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62198, slot: 1, byte_offset: 8, target_rva: 0x22540, target_id: Some("?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62198, slot: 2, byte_offset: 16, target_rva: 0x5450, target_id: Some("?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622A0, slot: 0, byte_offset: 0, target_rva: 0x223D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622A0, slot: 1, byte_offset: 8, target_rva: 0x223A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622A0, slot: 2, byte_offset: 16, target_rva: 0x223F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622A0, slot: 3, byte_offset: 24, target_rva: 0x42230, target_id: Some("?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::ModifyGammaControl(struct DXGI_RGB const *, struct DXGI_RGB const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 0, byte_offset: 0, target_rva: 0x223C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 1, byte_offset: 8, target_rva: 0x22390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 2, byte_offset: 16, target_rva: 0x223E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 3, byte_offset: 24, target_rva: 0x84C0, target_id: Some("?HasDDAClient@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::HasDDAClient(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 4, byte_offset: 32, target_rva: 0x8570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 5, byte_offset: 40, target_rva: 0x8820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 6, byte_offset: 48, target_rva: 0x42CC0, target_id: Some("?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::WaitForVBlankOrObjects(unsigned int, void * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 7, byte_offset: 56, target_rva: 0x88A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 8, byte_offset: 64, target_rva: 0x34EA0, target_id: Some("?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 9, byte_offset: 72, target_rva: 0x1F0B0, target_id: Some("?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetVBlankEvent(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622C0, slot: 10, byte_offset: 80, target_rva: 0x8940, target_id: Some("?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::IsIndependentFlipSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 0, byte_offset: 0, target_rva: 0xF7C0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 1, byte_offset: 8, target_rva: 0xF810, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 0, byte_offset: 0, target_rva: 0x6870, target_id: Some("?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 1, byte_offset: 8, target_rva: 0x22490, target_id: Some("?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 2, byte_offset: 16, target_rva: 0x66B0, target_id: Some("?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 3, byte_offset: 24, target_rva: 0x389A0, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 4, byte_offset: 32, target_rva: 0x38CA0, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 5, byte_offset: 40, target_rva: 0x386B0, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 6, byte_offset: 48, target_rva: 0x8270, target_id: Some("?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 7, byte_offset: 56, target_rva: 0x82D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 8, byte_offset: 64, target_rva: 0x40690, target_id: Some("?GetDisplayModeList@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 9, byte_offset: 72, target_rva: 0x40410, target_id: Some("?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode(struct DXGI_MODE_DESC const *, struct DXGI_MODE_DESC *, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 10, byte_offset: 80, target_rva: 0x8410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 11, byte_offset: 88, target_rva: 0x42B00, target_id: Some("?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::TakeOwnership(struct IUnknown *, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 12, byte_offset: 96, target_rva: 0x424D0, target_id: Some("?ReleaseOwnership@CDXGIOutput@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIOutput::ReleaseOwnership(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 13, byte_offset: 104, target_rva: 0x41B80, target_id: Some("?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControlCapabilities(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 14, byte_offset: 112, target_rva: 0x42890, target_id: Some("?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetGammaControl(struct DXGI_GAMMA_CONTROL const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 15, byte_offset: 120, target_rva: 0x419B0, target_id: Some("?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControl(struct DXGI_GAMMA_CONTROL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 16, byte_offset: 128, target_rva: 0x42700, target_id: Some("?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetDisplaySurface(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 17, byte_offset: 136, target_rva: 0x40750, target_id: Some("?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 18, byte_offset: 144, target_rva: 0x41720, target_id: Some("?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 19, byte_offset: 152, target_rva: 0x40630, target_id: Some("?GetDisplayModeList1@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList1(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 20, byte_offset: 160, target_rva: 0x40360, target_id: Some("?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode1(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 21, byte_offset: 168, target_rva: 0x40730, target_id: Some("?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData1(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 22, byte_offset: 176, target_rva: 0x3FF60, target_id: Some("?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput(struct IUnknown *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 23, byte_offset: 184, target_rva: 0x4DE0, target_id: Some("?SupportsOverlays@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::SupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 24, byte_offset: 192, target_rva: 0x4FA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 25, byte_offset: 200, target_rva: 0x50F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 26, byte_offset: 208, target_rva: 0x3FC70, target_id: Some("?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput1(struct IUnknown *, unsigned int, unsigned int, enum DXGI_FORMAT const *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 27, byte_offset: 216, target_rva: 0x223B0, target_id: Some("?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIDeviceSubObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 28, byte_offset: 224, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 29, byte_offset: 232, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 30, byte_offset: 240, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62328, slot: 31, byte_offset: 248, target_rva: 0x6830, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62428, slot: 0, byte_offset: 0, target_rva: 0xF830, target_id: Some("?TakeLock@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62428, slot: 1, byte_offset: 8, target_rva: 0xF8A0, target_id: Some("?ReleaseLock@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62438, slot: 0, byte_offset: 0, target_rva: 0x227F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62438, slot: 1, byte_offset: 8, target_rva: 0x22530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62438, slot: 2, byte_offset: 16, target_rva: 0x22930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62438, slot: 3, byte_offset: 24, target_rva: 0x4B2E0, target_id: Some("?LOEnter@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::LOEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62438, slot: 4, byte_offset: 32, target_rva: 0x4B300, target_id: Some("?LOLeave@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::LOLeave(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62438, slot: 5, byte_offset: 40, target_rva: 0x4B320, target_id: Some("?LOTryEnter@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::LOTryEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62468, slot: 0, byte_offset: 0, target_rva: 0x227E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62468, slot: 1, byte_offset: 8, target_rva: 0x22520, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62468, slot: 2, byte_offset: 16, target_rva: 0x22920, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62468, slot: 3, byte_offset: 24, target_rva: 0x22730, target_id: Some("?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual unsigned int __cdecl CDXGIFactory::GetVidPnSourceId(struct IDXGIOutput *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62488, slot: 0, byte_offset: 0, target_rva: 0x227D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62488, slot: 1, byte_offset: 8, target_rva: 0x22510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62488, slot: 2, byte_offset: 16, target_rva: 0x22910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62488, slot: 3, byte_offset: 24, target_rva: 0x48270, target_id: Some("?CreateIndirectSwapChain@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@KPEAPEAUIDXGIResource@@PEAXW4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@PEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAXPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateIndirectSwapChain(struct IDXGIDevice *, unsigned long, struct IDXGIResource * *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62488, slot: 4, byte_offset: 32, target_rva: 0x4BBB0, target_id: Some("?OpenIndirectSwapChainFromHandle@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@PEAX1W4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@KPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::OpenIndirectSwapChainFromHandle(struct IDXGIDevice *, void *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, unsigned long, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62488, slot: 5, byte_offset: 40, target_rva: 0x4BC80, target_id: Some("?OpenIndirectSwapChainFromName@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@KHPEBGPEAXW4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@KPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::OpenIndirectSwapChainFromName(struct IDXGIDevice *, unsigned long, int, unsigned short const *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, unsigned long, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62488, slot: 6, byte_offset: 48, target_rva: 0x47C40, target_id: Some("?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::ApplicationPresentationMode(struct HWND__*, void *, enum DXGI_APPLICATION_PRESENT_MODE *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x624C0, slot: 0, byte_offset: 0, target_rva: 0x227C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624C0, slot: 1, byte_offset: 8, target_rva: 0x22500, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624C0, slot: 2, byte_offset: 16, target_rva: 0x22900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624C0, slot: 3, byte_offset: 24, target_rva: 0xF850, target_id: Some("?IsStereoEnabled@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsStereoEnabled(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x624C0, slot: 4, byte_offset: 32, target_rva: 0x55D60, target_id: Some("?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::SetStereoEnabled(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x624E8, slot: 0, byte_offset: 0, target_rva: 0x227B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624E8, slot: 1, byte_offset: 8, target_rva: 0x224F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624E8, slot: 2, byte_offset: 16, target_rva: 0x228F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624E8, slot: 3, byte_offset: 24, target_rva: 0x497D0, target_id: Some("?DumpProducer@CDXGIFactory@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIFactory::DumpProducer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x624E8, slot: 4, byte_offset: 32, target_rva: 0x493C0, target_id: Some("?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::DumpObject(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x624E8, slot: 5, byte_offset: 40, target_rva: 0x4AF20, target_id: Some("?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::GetSummaryInfoQueueMessageID(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62518, slot: 0, byte_offset: 0, target_rva: 0x227A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62518, slot: 1, byte_offset: 8, target_rva: 0x224E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62518, slot: 2, byte_offset: 16, target_rva: 0x228E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62518, slot: 3, byte_offset: 24, target_rva: 0x1E9C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62538, slot: 0, byte_offset: 0, target_rva: 0x22790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62538, slot: 1, byte_offset: 8, target_rva: 0x224D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62538, slot: 2, byte_offset: 16, target_rva: 0x228D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62538, slot: 3, byte_offset: 24, target_rva: 0xFC60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62538, slot: 4, byte_offset: 32, target_rva: 0x487C0, target_id: Some("?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDDA(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct IDXGIOutput *, struct IDXGISwapChainDWM1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62560, slot: 0, byte_offset: 0, target_rva: 0x22780, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62560, slot: 1, byte_offset: 8, target_rva: 0x224C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62560, slot: 2, byte_offset: 16, target_rva: 0x228C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62560, slot: 3, byte_offset: 24, target_rva: 0x3390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62560, slot: 4, byte_offset: 32, target_rva: 0x47F90, target_id: Some("?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateDecodeSwapChainForCompositionSurfaceHandle(struct IUnknown *, void *, struct DXGI_DECODE_SWAP_CHAIN_DESC *, struct IDXGIResource *, struct IDXGIOutput *, struct IDXGIDecodeSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62588, slot: 0, byte_offset: 0, target_rva: 0x22770, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62588, slot: 1, byte_offset: 8, target_rva: 0x224B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62588, slot: 2, byte_offset: 16, target_rva: 0x228B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62588, slot: 3, byte_offset: 24, target_rva: 0x56E20, target_id: Some("?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_POOL_DESC@@PEAPEAUIDXGISwapPool@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapPoolInternal(struct IUnknown *, struct DXGI_SWAP_POOL_DESC const *, struct IDXGISwapPool * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62588, slot: 4, byte_offset: 32, target_rva: 0x55A70, target_id: Some("?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::RegisterStereoStatusWinRTDisplayPropertiesCB(void *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62588, slot: 5, byte_offset: 40, target_rva: 0x55F50, target_id: Some("?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatusWinRTDisplayPropertiesCB(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 0, byte_offset: 0, target_rva: 0x9CD0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 1, byte_offset: 8, target_rva: 0x22490, target_id: Some("?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 2, byte_offset: 16, target_rva: 0x9AE0, target_id: Some("?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 3, byte_offset: 24, target_rva: 0x5DF70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 4, byte_offset: 32, target_rva: 0x4C210, target_id: Some("?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 5, byte_offset: 40, target_rva: 0x4AE70, target_id: Some("?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 6, byte_offset: 48, target_rva: 0x226D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 7, byte_offset: 56, target_rva: 0x10FA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 8, byte_offset: 64, target_rva: 0xFA40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 9, byte_offset: 72, target_rva: 0x4AF30, target_id: Some("?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetWindowAssociation(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 10, byte_offset: 80, target_rva: 0x48640, target_id: Some("?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChain(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC *, struct IDXGISwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 11, byte_offset: 88, target_rva: 0x3590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 12, byte_offset: 96, target_rva: 0x114C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 13, byte_offset: 104, target_rva: 0x11090, target_id: Some("?IsCurrent@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsCurrent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 14, byte_offset: 112, target_rva: 0x11040, target_id: Some("?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsWindowedStereoEnabled(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 15, byte_offset: 120, target_rva: 0x48A70, target_id: Some("?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForHwnd(struct IUnknown *, struct HWND__*, struct DXGI_SWAP_CHAIN_DESC1const *, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 16, byte_offset: 128, target_rva: 0x488E0, target_id: Some("?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForCoreWindow(struct IUnknown *, struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 17, byte_offset: 136, target_rva: 0x4AE80, target_id: Some("?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetSharedResourceAdapterLuid(void *, struct _LUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 18, byte_offset: 144, target_rva: 0x55AE0, target_id: Some("?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterStereoStatusWindow(struct HWND__*, unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 19, byte_offset: 152, target_rva: 0x31D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 20, byte_offset: 160, target_rva: 0x55EF0, target_id: Some("?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatus(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 21, byte_offset: 168, target_rva: 0x559B0, target_id: Some("?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterOcclusionStatusWindow(struct HWND__*, unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 22, byte_offset: 176, target_rva: 0x1E910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 23, byte_offset: 184, target_rva: 0x1E730, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 24, byte_offset: 192, target_rva: 0x3260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 25, byte_offset: 200, target_rva: 0x22660, target_id: Some("?GetCreationFlags@CDXGIFactory@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGIFactory::GetCreationFlags(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 26, byte_offset: 208, target_rva: 0x49B40, target_id: Some("?EnumAdapterByLuid@CDXGIFactory@@UEAAJU_LUID@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumAdapterByLuid(struct _LUID, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 27, byte_offset: 216, target_rva: 0x49C90, target_id: Some("?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumWarpAdapter(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625B8, slot: 28, byte_offset: 224, target_rva: 0x9C90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD0, slot: 0, byte_offset: 0, target_rva: 0x22880, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD0, slot: 1, byte_offset: 8, target_rva: 0x225D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD0, slot: 2, byte_offset: 16, target_rva: 0x229C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD0, slot: 3, byte_offset: 24, target_rva: 0x513A0, target_id: Some("?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 0, byte_offset: 0, target_rva: 0x22870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 1, byte_offset: 8, target_rva: 0x225C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 2, byte_offset: 16, target_rva: 0x229B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 3, byte_offset: 24, target_rva: 0x51830, target_id: Some("?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 4, byte_offset: 32, target_rva: 0x53620, target_id: Some("?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 5, byte_offset: 40, target_rva: 0x538A0, target_id: Some("?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetTargetRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 6, byte_offset: 48, target_rva: 0x533D0, target_id: Some("?SetDestSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetDestSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 7, byte_offset: 56, target_rva: 0x510B0, target_id: Some("?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 8, byte_offset: 64, target_rva: 0x512D0, target_id: Some("?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetTargetRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 9, byte_offset: 72, target_rva: 0x50660, target_id: Some("?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDestSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 10, byte_offset: 80, target_rva: 0x53160, target_id: Some("?SetColorSpace@CDXGISwapChain@@UEAAJW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace(enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AF0, slot: 11, byte_offset: 88, target_rva: 0x502A0, target_id: Some("?GetColorSpace@CDXGISwapChain@@UEAA?AW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@XZ"), target_name: Some("public: virtual enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS __cdecl CDXGISwapChain::GetColorSpace(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62B50, slot: 0, byte_offset: 0, target_rva: 0x22860, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B50, slot: 1, byte_offset: 8, target_rva: 0x225B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B50, slot: 2, byte_offset: 16, target_rva: 0x229A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B50, slot: 3, byte_offset: 24, target_rva: 0x1D40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B50, slot: 4, byte_offset: 32, target_rva: 0x12F20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B50, slot: 5, byte_offset: 40, target_rva: 0x505A0, target_id: Some("?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62B80, slot: 0, byte_offset: 0, target_rva: 0x22850, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B80, slot: 1, byte_offset: 8, target_rva: 0x225A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B80, slot: 2, byte_offset: 16, target_rva: 0x22990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B80, slot: 3, byte_offset: 24, target_rva: 0x1D10, target_id: Some("?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsMedia(struct DXGI_FRAME_STATISTICS_MEDIA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62B80, slot: 4, byte_offset: 32, target_rva: 0x535C0, target_id: Some("?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPresentDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62B80, slot: 5, byte_offset: 40, target_rva: 0x22620, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 0, byte_offset: 0, target_rva: 0x22840, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 1, byte_offset: 8, target_rva: 0x22590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 2, byte_offset: 16, target_rva: 0x22980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 3, byte_offset: 24, target_rva: 0x22A10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 4, byte_offset: 32, target_rva: 0x22A40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 5, byte_offset: 40, target_rva: 0x22720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 6, byte_offset: 48, target_rva: 0x22700, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 7, byte_offset: 56, target_rva: 0x22690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 8, byte_offset: 64, target_rva: 0x22640, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 9, byte_offset: 72, target_rva: 0x52F40, target_id: Some("?SetAlphaMode@CDXGISwapChain@@UEAAXW4DXGI_ALPHA_MODE@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::SetAlphaMode(enum DXGI_ALPHA_MODE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62BB0, slot: 10, byte_offset: 80, target_rva: 0x50760, target_id: Some("?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsPartner(struct DXGI_FRAME_STATISTICS_PARTNER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C08, slot: 0, byte_offset: 0, target_rva: 0x22830, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C08, slot: 1, byte_offset: 8, target_rva: 0x22580, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C08, slot: 2, byte_offset: 16, target_rva: 0x22970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C08, slot: 3, byte_offset: 24, target_rva: 0x22A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C08, slot: 4, byte_offset: 32, target_rva: 0x22A30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C08, slot: 5, byte_offset: 40, target_rva: 0x22710, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C08, slot: 6, byte_offset: 48, target_rva: 0x226F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C08, slot: 7, byte_offset: 56, target_rva: 0x22680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 0, byte_offset: 0, target_rva: 0x22820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 1, byte_offset: 8, target_rva: 0x22570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 2, byte_offset: 16, target_rva: 0x22960, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 3, byte_offset: 24, target_rva: 0x229F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 4, byte_offset: 32, target_rva: 0x22A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 5, byte_offset: 40, target_rva: 0x22B30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 6, byte_offset: 48, target_rva: 0x226E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 7, byte_offset: 56, target_rva: 0x22B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 8, byte_offset: 64, target_rva: 0x22740, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 9, byte_offset: 72, target_rva: 0x22630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 10, byte_offset: 80, target_rva: 0x22670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 11, byte_offset: 88, target_rva: 0x229D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 12, byte_offset: 96, target_rva: 0x229E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 13, byte_offset: 104, target_rva: 0x22650, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 14, byte_offset: 112, target_rva: 0x226A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 15, byte_offset: 120, target_rva: 0x226C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 16, byte_offset: 128, target_rva: 0x12740, target_id: Some("?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentDWM(unsigned int, unsigned int, unsigned int, struct tagRECT const *, unsigned int, struct DXGI_SCROLL_RECT const *, struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 17, byte_offset: 136, target_rva: 0x1AC0, target_id: Some("?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetLogicalSurfaceHandle(uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 18, byte_offset: 144, target_rva: 0x1B60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 19, byte_offset: 152, target_rva: 0x50310, target_id: Some("?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 20, byte_offset: 160, target_rva: 0x12AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 21, byte_offset: 168, target_rva: 0x12D70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 22, byte_offset: 176, target_rva: 0x4DB10, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 23, byte_offset: 184, target_rva: 0x1F130, target_id: Some("?PresentMultiplaneOverlay@CDXGISwapChain@@UEAAJIIIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentMultiplaneOverlay(unsigned int, unsigned int, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 24, byte_offset: 192, target_rva: 0x1C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 25, byte_offset: 200, target_rva: 0x22A90, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 26, byte_offset: 208, target_rva: 0x534A0, target_id: Some("?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 27, byte_offset: 216, target_rva: 0x12EF0, target_id: Some("?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 28, byte_offset: 224, target_rva: 0x535A0, target_id: Some("?SetLatencyHint@CDXGISwapChain@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C48, slot: 29, byte_offset: 232, target_rva: 0x54140, target_id: Some("?SwapBuffers@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D38, slot: 0, byte_offset: 0, target_rva: 0x22810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D38, slot: 1, byte_offset: 8, target_rva: 0x22560, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D38, slot: 2, byte_offset: 16, target_rva: 0x22950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D38, slot: 3, byte_offset: 24, target_rva: 0x22A50, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D38, slot: 4, byte_offset: 32, target_rva: 0x1AED0, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D38, slot: 5, byte_offset: 40, target_rva: 0x18050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D38, slot: 6, byte_offset: 48, target_rva: 0x34C00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D38, slot: 7, byte_offset: 56, target_rva: 0x4C330, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D38, slot: 8, byte_offset: 64, target_rva: 0x54450, target_id: Some("?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 0, byte_offset: 0, target_rva: 0x1B080, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChain>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 1, byte_offset: 8, target_rva: 0x1B1D0, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 2, byte_offset: 16, target_rva: 0x1B0A0, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 3, byte_offset: 24, target_rva: 0x4C190, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 4, byte_offset: 32, target_rva: 0x34BD0, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 5, byte_offset: 40, target_rva: 0x57200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 6, byte_offset: 48, target_rva: 0x50E20, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 7, byte_offset: 56, target_rva: 0x4A690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 8, byte_offset: 64, target_rva: 0x11A0, target_id: Some("?Present@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::Present(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 9, byte_offset: 72, target_rva: 0x12230, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 10, byte_offset: 80, target_rva: 0x17910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 11, byte_offset: 88, target_rva: 0x17BC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 12, byte_offset: 96, target_rva: 0x123B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 13, byte_offset: 104, target_rva: 0x17CB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 14, byte_offset: 112, target_rva: 0x52820, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 15, byte_offset: 120, target_rva: 0x1ED10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 16, byte_offset: 128, target_rva: 0x50740, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 17, byte_offset: 136, target_rva: 0x12520, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 18, byte_offset: 144, target_rva: 0x15E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 19, byte_offset: 152, target_rva: 0x50790, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 20, byte_offset: 160, target_rva: 0x50890, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 21, byte_offset: 168, target_rva: 0x50490, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 22, byte_offset: 176, target_rva: 0x125D0, target_id: Some("?Present1@?QIDXGISwapChain3@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain3]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 23, byte_offset: 184, target_rva: 0x51650, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 24, byte_offset: 192, target_rva: 0x1130, target_id: Some("?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 25, byte_offset: 200, target_rva: 0x52F60, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 26, byte_offset: 208, target_rva: 0x50140, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 27, byte_offset: 216, target_rva: 0x16D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 28, byte_offset: 224, target_rva: 0x50FC0, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 29, byte_offset: 232, target_rva: 0x53720, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 30, byte_offset: 240, target_rva: 0x51180, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 31, byte_offset: 248, target_rva: 0x17C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 32, byte_offset: 256, target_rva: 0x50AC0, target_id: Some("?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMaximumFrameLatency(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 33, byte_offset: 264, target_rva: 0x18A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 34, byte_offset: 272, target_rva: 0x1980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 35, byte_offset: 280, target_rva: 0x50980, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 36, byte_offset: 288, target_rva: 0x50520, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 37, byte_offset: 296, target_rva: 0x4DA30, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 38, byte_offset: 304, target_rva: 0x53110, target_id: Some("?SetColorSpace1@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace1(enum DXGI_COLOR_SPACE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 39, byte_offset: 312, target_rva: 0x524E0, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 40, byte_offset: 320, target_rva: 0x4DD30, target_id: Some("?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH11@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupportInternal(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 41, byte_offset: 328, target_rva: 0x1F330, target_id: Some("?PresentMultiplaneOverlayInternal@CDXGISwapChain@@UEAAJIIIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentMultiplaneOverlayInternal(unsigned int, unsigned int, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 42, byte_offset: 336, target_rva: 0x1B040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 43, byte_offset: 344, target_rva: 0x22C80, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChain>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D80, slot: 44, byte_offset: 352, target_rva: 0x93E0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChain>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63178, slot: 0, byte_offset: 0, target_rva: 0x38550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63180, slot: 0, byte_offset: 0, target_rva: 0x4BE10, target_id: Some("?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63180, slot: 1, byte_offset: 8, target_rva: 0x22540, target_id: Some("?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63180, slot: 2, byte_offset: 16, target_rva: 0x1EEF0, target_id: Some("?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63198, slot: 0, byte_offset: 0, target_rva: 0x20150, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63198, slot: 1, byte_offset: 8, target_rva: 0x20EC0, target_id: Some("?what@exception@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631A8, slot: 0, byte_offset: 0, target_rva: 0x20120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x631A8, slot: 1, byte_offset: 8, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x631A8, slot: 2, byte_offset: 16, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x631A8, slot: 3, byte_offset: 24, target_rva: 0x20490, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631A8, slot: 4, byte_offset: 32, target_rva: 0x204B0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631A8, slot: 5, byte_offset: 40, target_rva: 0x204D0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631D8, slot: 0, byte_offset: 0, target_rva: 0x20120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x631D8, slot: 1, byte_offset: 8, target_rva: 0x20710, target_id: Some("?name@_Generic_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_Generic_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631D8, slot: 2, byte_offset: 16, target_rva: 0x205E0, target_id: Some("?message@_Generic_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_Generic_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631D8, slot: 3, byte_offset: 24, target_rva: 0x20490, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631D8, slot: 4, byte_offset: 32, target_rva: 0x204B0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631D8, slot: 5, byte_offset: 40, target_rva: 0x204D0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63220, slot: 0, byte_offset: 0, target_rva: 0x20120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63220, slot: 1, byte_offset: 8, target_rva: 0x20720, target_id: Some("?name@_Iostream_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_Iostream_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63220, slot: 2, byte_offset: 16, target_rva: 0x20650, target_id: Some("?message@_Iostream_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_Iostream_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63220, slot: 3, byte_offset: 24, target_rva: 0x20490, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63220, slot: 4, byte_offset: 32, target_rva: 0x204B0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63220, slot: 5, byte_offset: 40, target_rva: 0x204D0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63278, slot: 0, byte_offset: 0, target_rva: 0x20120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63278, slot: 1, byte_offset: 8, target_rva: 0x20730, target_id: Some("?name@_System_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_System_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63278, slot: 2, byte_offset: 16, target_rva: 0x206A0, target_id: Some("?message@_System_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_System_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63278, slot: 3, byte_offset: 24, target_rva: 0x20440, target_id: Some("?default_error_condition@_System_error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::_System_error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63278, slot: 4, byte_offset: 32, target_rva: 0x204B0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63278, slot: 5, byte_offset: 40, target_rva: 0x204D0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x645C0, slot: 0, byte_offset: 0, target_rva: 0x20E60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DA0, slot: 0, byte_offset: 0, target_rva: 0x3DB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DA0, slot: 1, byte_offset: 8, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DA0, slot: 2, byte_offset: 16, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DA0, slot: 3, byte_offset: 24, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DA0, slot: 4, byte_offset: 32, target_rva: 0x22450, target_id: Some("?Rotation@CSourceBits@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBits::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DC8, slot: 0, byte_offset: 0, target_rva: 0xEB60, target_id: Some("?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@EEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z"), target_name: Some("private: virtual long __cdecl CDXGKernelEnumeration::DisplayConfigGetDeviceInfo(struct DISPLAYCONFIG_DEVICE_INFO_HEADER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DC8, slot: 1, byte_offset: 8, target_rva: 0xEB70, target_id: Some("?D3DKMTEscape@CDXGKernelEnumeration@@EEAAJPEBU_D3DKMT_ESCAPE@@@Z"), target_name: Some("private: virtual long __cdecl CDXGKernelEnumeration::D3DKMTEscape(struct _D3DKMT_ESCAPE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DD8, slot: 0, byte_offset: 0, target_rva: 0x440B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DD8, slot: 1, byte_offset: 8, target_rva: 0x20EC0, target_id: Some("?what@exception@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6A7C8, slot: 0, byte_offset: 0, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6A7C8, slot: 1, byte_offset: 8, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6AAA0, slot: 0, byte_offset: 0, target_rva: 0xF780, target_id: Some("?TakeLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AAA0, slot: 1, byte_offset: 8, target_rva: 0xF7A0, target_id: Some("?ReleaseLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AD10, slot: 0, byte_offset: 0, target_rva: 0x51BF0, target_id: Some("?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPublicUseCountWatcher::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AD10, slot: 1, byte_offset: 8, target_rva: 0x1AE50, target_id: Some("?AddRef@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AD10, slot: 2, byte_offset: 16, target_rva: 0x1ADC0, target_id: Some("?Release@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AD10, slot: 3, byte_offset: 24, target_rva: 0x1AD70, target_id: Some("?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AD10, slot: 4, byte_offset: 32, target_rva: 0x1AD20, target_id: Some("?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AD10, slot: 5, byte_offset: 40, target_rva: 0x543D0, target_id: Some("?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCBreakCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AD10, slot: 6, byte_offset: 48, target_rva: 0x54410, target_id: Some("?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCEstablishCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AD10, slot: 7, byte_offset: 56, target_rva: 0x93E0, target_id: Some("?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AD10, slot: 8, byte_offset: 64, target_rva: 0x54480, target_id: Some("?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPublicUseCountWatcher::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B528, slot: 0, byte_offset: 0, target_rva: 0x37A80, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B528, slot: 1, byte_offset: 8, target_rva: 0x37A40, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 0, byte_offset: 0, target_rva: 0x42410, target_id: Some("?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 1, byte_offset: 8, target_rva: 0x22490, target_id: Some("?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 2, byte_offset: 16, target_rva: 0x42430, target_id: Some("?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 3, byte_offset: 24, target_rva: 0x5DF70, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 4, byte_offset: 32, target_rva: 0x5E270, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 5, byte_offset: 40, target_rva: 0x4AC50, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 6, byte_offset: 48, target_rva: 0x36B20, target_id: Some("?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 7, byte_offset: 56, target_rva: 0x22370, target_id: Some("?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIOutputDuplication::GetDesc(struct DXGI_OUTDUPL_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 8, byte_offset: 64, target_rva: 0x35AF0, target_id: Some("?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::AcquireNextFrame(unsigned int, struct DXGI_OUTDUPL_FRAME_INFO *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 9, byte_offset: 72, target_rva: 0x366D0, target_id: Some("?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFrameDirtyRects(unsigned int, struct tagRECT *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 10, byte_offset: 80, target_rva: 0x368D0, target_id: Some("?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFrameMoveRects(unsigned int, struct DXGI_OUTDUPL_MOVE_RECT *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 11, byte_offset: 88, target_rva: 0x36920, target_id: Some("?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFramePointerShape(unsigned int, void *, unsigned int *, struct DXGI_OUTDUPL_POINTER_SHAPE_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 12, byte_offset: 96, target_rva: 0x37520, target_id: Some("?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::MapDesktopSurface(struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 13, byte_offset: 104, target_rva: 0x37AC0, target_id: Some("?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::UnMapDesktopSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 14, byte_offset: 112, target_rva: 0x37710, target_id: Some("?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::ReleaseFrame(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B538, slot: 15, byte_offset: 120, target_rva: 0x3DAF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B5B8, slot: 0, byte_offset: 0, target_rva: 0x3DB60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B5B8, slot: 1, byte_offset: 8, target_rva: 0x22430, target_id: Some("?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::Map(unsigned int, struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B5B8, slot: 2, byte_offset: 16, target_rva: 0x93E0, target_id: Some("?Unmap@CSourceBitsDIBSection@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B5B8, slot: 3, byte_offset: 24, target_rva: 0x22420, target_id: Some("?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B5B8, slot: 4, byte_offset: 32, target_rva: 0x22450, target_id: Some("?Rotation@CSourceBits@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBits::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B5E0, slot: 0, byte_offset: 0, target_rva: 0x3DBD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B5E0, slot: 1, byte_offset: 8, target_rva: 0x421B0, target_id: Some("?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::Map(unsigned int, struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B5E0, slot: 2, byte_offset: 16, target_rva: 0x42C70, target_id: Some("?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B5E0, slot: 3, byte_offset: 24, target_rva: 0x405D0, target_id: Some("?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B5E0, slot: 4, byte_offset: 32, target_rva: 0x22460, target_id: Some("?Rotation@CSourceBitsExistingDXGISurface@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBitsExistingDXGISurface::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B608, slot: 0, byte_offset: 0, target_rva: 0x3DD50, target_id: Some("?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<4>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B610, slot: 0, byte_offset: 0, target_rva: 0x3DCC0, target_id: Some("?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<3>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B618, slot: 0, byte_offset: 0, target_rva: 0x3DC30, target_id: Some("?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<2>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B620, slot: 0, byte_offset: 0, target_rva: 0x3DC10, target_id: Some("?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<1>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B628, slot: 0, byte_offset: 0, target_rva: 0x3DDD0, target_id: Some("?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<0>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B628, slot: 1, byte_offset: 8, target_rva: 0x392B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B628, slot: 2, byte_offset: 16, target_rva: 0x39250, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B628, slot: 3, byte_offset: 24, target_rva: 0x39260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B628, slot: 4, byte_offset: 32, target_rva: 0x39270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B628, slot: 5, byte_offset: 40, target_rva: 0x39290, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B658, slot: 0, byte_offset: 0, target_rva: 0x22800, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B658, slot: 1, byte_offset: 8, target_rva: 0x22550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B658, slot: 2, byte_offset: 16, target_rva: 0x22940, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B658, slot: 3, byte_offset: 24, target_rva: 0x22A50, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B658, slot: 4, byte_offset: 32, target_rva: 0x4C340, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B658, slot: 5, byte_offset: 40, target_rva: 0x18050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B658, slot: 6, byte_offset: 48, target_rva: 0x34C00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B658, slot: 7, byte_offset: 56, target_rva: 0x4C330, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B658, slot: 8, byte_offset: 64, target_rva: 0x5E2A0, target_id: Some("?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 0, byte_offset: 0, target_rva: 0x4BE30, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 1, byte_offset: 8, target_rva: 0x47BE0, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 2, byte_offset: 16, target_rva: 0x4BE70, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 3, byte_offset: 24, target_rva: 0x57E60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 4, byte_offset: 32, target_rva: 0x4C1E0, target_id: Some("?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIUseCountedObjectImpl<struct ILockOwner, struct IDXGIIndirectSwapChain>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 5, byte_offset: 40, target_rva: 0x4AD60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 6, byte_offset: 48, target_rva: 0x4A690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 7, byte_offset: 56, target_rva: 0x1FF40, target_id: Some("?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::AcquireBuffer(unsigned int *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 8, byte_offset: 64, target_rva: 0x20020, target_id: Some("?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseBuffer(unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 9, byte_offset: 72, target_rva: 0x5DD10, target_id: Some("?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseAndAcquireBuffer(unsigned int, void *, unsigned int *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 10, byte_offset: 80, target_rva: 0x5D7A0, target_id: Some("?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::GetMetaData(unsigned int, void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 11, byte_offset: 88, target_rva: 0x5D780, target_id: Some("?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::GetGlobalMetaData(unsigned int, void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 12, byte_offset: 96, target_rva: 0x5DEA0, target_id: Some("?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::SetGlobalMetaData(unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 13, byte_offset: 104, target_rva: 0x4A690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 14, byte_offset: 112, target_rva: 0x47B60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 15, byte_offset: 120, target_rva: 0x22C80, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B6A0, slot: 16, byte_offset: 128, target_rva: 0x93E0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 0, byte_offset: 0, target_rva: 0x4BE50, target_id: Some("?QueryInterface@?$TComObject@VCD3D12Device@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl TComObject<class CD3D12Device>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 1, byte_offset: 8, target_rva: 0x22490, target_id: Some("?AddRef@?$TComObject@VCD3D12Device@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl TComObject<class CD3D12Device>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 2, byte_offset: 16, target_rva: 0x4BFA0, target_id: Some("?Release@?$TComObject@VCD3D12Device@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl TComObject<class CD3D12Device>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 3, byte_offset: 24, target_rva: 0x5B820, target_id: Some("?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 4, byte_offset: 32, target_rva: 0x22C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 5, byte_offset: 40, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 6, byte_offset: 48, target_rva: 0x59CD0, target_id: Some("?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, struct IDXGISwapBufferInternal *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 7, byte_offset: 56, target_rva: 0x59400, target_id: Some("?Blt@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBUtagRECT@@1I01PEBUSUBRESOURCE_BLT_MAP@@_KII@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Blt(struct IDXGIResource *, struct tagRECT const *, struct tagRECT const *, unsigned int, struct IDXGIResource *, struct tagRECT const *, struct SUBRESOURCE_BLT_MAP const *, uint64_t, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 8, byte_offset: 64, target_rva: 0x5C470, target_id: Some("?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::SetDisplayMode(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 9, byte_offset: 72, target_rva: 0x4A6F0, target_id: Some("?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 10, byte_offset: 80, target_rva: 0x5B750, target_id: Some("?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource(void *, int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 11, byte_offset: 88, target_rva: 0x5B590, target_id: Some("?IsValidScanoutFormat@CD3D12Device@@UEAAJW4DXGI_FORMAT@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::IsValidScanoutFormat(enum DXGI_FORMAT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 12, byte_offset: 96, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 13, byte_offset: 104, target_rva: 0x4A640, target_id: Some("?GetContentProtection@CD3D12Device@@UEAA?AUDXGI_INTERNAL_CONTENT_PROTECTION@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_CONTENT_PROTECTION __cdecl CD3D12Device::GetContentProtection(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 14, byte_offset: 112, target_rva: 0x5A6F0, target_id: Some("?CreateTrackedFence@CD3D12Device@@UEAAJ_KPEBU_SECURITY_ATTRIBUTES@@KIPEAPEAUDXGI_INTERNAL_TRACKED_FENCE@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateTrackedFence(uint64_t, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned int, struct DXGI_INTERNAL_TRACKED_FENCE * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 15, byte_offset: 120, target_rva: 0x5C6C0, target_id: Some("?WaitTrackedFence@CD3D12Device@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@_KI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::WaitTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *, uint64_t, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 16, byte_offset: 128, target_rva: 0x5A7A0, target_id: Some("?DestroyTrackedFence@CD3D12Device@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::DestroyTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 17, byte_offset: 136, target_rva: 0x5AC90, target_id: Some("?Flush@CD3D12Device@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12Device::Flush(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 18, byte_offset: 144, target_rva: 0x592D0, target_id: Some("?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 19, byte_offset: 152, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 20, byte_offset: 160, target_rva: 0x5AD10, target_id: Some("?GetCaps@CD3D12Device@@UEAA?AUDXGI_INTERNAL_DEVICE_CAPS@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_DEVICE_CAPS __cdecl CD3D12Device::GetCaps(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 21, byte_offset: 168, target_rva: 0x5AD80, target_id: Some("?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 22, byte_offset: 176, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 23, byte_offset: 184, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 24, byte_offset: 192, target_rva: 0x47E40, target_id: Some("?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 25, byte_offset: 200, target_rva: 0x5AF10, target_id: Some("?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 26, byte_offset: 208, target_rva: 0x5AF50, target_id: Some("?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 27, byte_offset: 216, target_rva: 0x22C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 28, byte_offset: 224, target_rva: 0x5A7F0, target_id: Some("?EnsureChildDevice@CD3D12Device@@UEAAJPEAUIDXGIAdapter@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::EnsureChildDevice(struct IDXGIAdapter *, enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 29, byte_offset: 232, target_rva: 0x22C30, target_id: Some("?GetChildDevice@CD3D12Device@@UEAAPEAUIDXGIDeviceInternal3@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual struct IDXGIDeviceInternal3* __cdecl CD3D12Device::GetChildDevice(enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 30, byte_offset: 240, target_rva: 0x4A8C0, target_id: Some("?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 31, byte_offset: 248, target_rva: 0x4A930, target_id: Some("?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 32, byte_offset: 256, target_rva: 0x22600, target_id: Some("?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 33, byte_offset: 264, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 34, byte_offset: 272, target_rva: 0x5B670, target_id: Some("?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 35, byte_offset: 280, target_rva: 0x22CF0, target_id: Some("?SetPresentPreWaitAndPostSignal@CD3D12Device@@UEAAXI_K0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetPresentPreWaitAndPostSignal(unsigned int, uint64_t, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 36, byte_offset: 288, target_rva: 0x47EB0, target_id: Some("?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 37, byte_offset: 296, target_rva: 0x4C000, target_id: Some("?RemoveDevice@CD3D12Device@@UEAAXJ@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::RemoveDevice(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 38, byte_offset: 304, target_rva: 0x4C140, target_id: Some("?SetMarkerIfRenderInstrumentationEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetMarkerIfRenderInstrumentationEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 39, byte_offset: 312, target_rva: 0x4B340, target_id: Some("?LogDroppedAPICallIfEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::LogDroppedAPICallIfEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 40, byte_offset: 320, target_rva: 0x49380, target_id: Some("?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 41, byte_offset: 328, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 42, byte_offset: 336, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 43, byte_offset: 344, target_rva: 0x225E0, target_id: Some("?CheckCompositionColorSpaceSupport@CD3D12Device@@UEAAXW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@01PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckCompositionColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 44, byte_offset: 352, target_rva: 0x225F0, target_id: Some("?CheckMultiPlaneOverlayColorSpaceSupport@CD3D12Device@@UEAAXIW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckMultiPlaneOverlayColorSpaceSupport(unsigned int, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 45, byte_offset: 360, target_rva: 0x4B2A0, target_id: Some("?IsXBOX@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::IsXBOX(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 46, byte_offset: 368, target_rva: 0x226B0, target_id: Some("?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 47, byte_offset: 376, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 48, byte_offset: 384, target_rva: 0x4C130, target_id: Some("?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B728, slot: 49, byte_offset: 392, target_rva: 0x47BA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B908, slot: 0, byte_offset: 0, target_rva: 0x22B60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B908, slot: 1, byte_offset: 8, target_rva: 0x22AB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B908, slot: 2, byte_offset: 16, target_rva: 0x22BA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B908, slot: 3, byte_offset: 24, target_rva: 0x22C80, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapPool>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B908, slot: 4, byte_offset: 32, target_rva: 0x57210, target_id: Some("?GetResourceParent@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::GetResourceParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B908, slot: 5, byte_offset: 40, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B938, slot: 0, byte_offset: 0, target_rva: 0x22B50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B938, slot: 1, byte_offset: 8, target_rva: 0x22AA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B938, slot: 2, byte_offset: 16, target_rva: 0x22B90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B938, slot: 3, byte_offset: 24, target_rva: 0x22BB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B938, slot: 4, byte_offset: 32, target_rva: 0x22BC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B938, slot: 5, byte_offset: 40, target_rva: 0x22B30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B938, slot: 6, byte_offset: 48, target_rva: 0x22B20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B938, slot: 7, byte_offset: 56, target_rva: 0x22B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B938, slot: 8, byte_offset: 64, target_rva: 0x56800, target_id: Some("?CopyFrontBuffer@CDXGISwapPool@@UEAAJPEAUIDXGIResource@@PEAUIDXGISwapBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::CopyFrontBuffer(struct IDXGIResource *, struct IDXGISwapBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B980, slot: 0, byte_offset: 0, target_rva: 0x22B40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B980, slot: 1, byte_offset: 8, target_rva: 0x22550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B980, slot: 2, byte_offset: 16, target_rva: 0x22B80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B980, slot: 3, byte_offset: 24, target_rva: 0x22A50, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B980, slot: 4, byte_offset: 32, target_rva: 0x58350, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B980, slot: 5, byte_offset: 40, target_rva: 0x18050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B980, slot: 6, byte_offset: 48, target_rva: 0x34C00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B980, slot: 7, byte_offset: 56, target_rva: 0x4C330, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapPool>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B980, slot: 8, byte_offset: 64, target_rva: 0x58320, target_id: Some("?UCQueryInterface@CDXGISwapPool@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 0, byte_offset: 0, target_rva: 0x57CC0, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapPool>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 1, byte_offset: 8, target_rva: 0x47BE0, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 2, byte_offset: 16, target_rva: 0x57D10, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 3, byte_offset: 24, target_rva: 0x57E60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 4, byte_offset: 32, target_rva: 0x58160, target_id: Some("?SetPrivateDataInterface@CDXGISwapPool@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 5, byte_offset: 40, target_rva: 0x57200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 6, byte_offset: 48, target_rva: 0x571A0, target_id: Some("?GetParent@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 7, byte_offset: 56, target_rva: 0x4A690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 8, byte_offset: 64, target_rva: 0x569F0, target_id: Some("?CreateSwapBuffer@CDXGISwapPool@@UEAAJPEAXPEBUDXGI_SWAP_BUFFER_DESC@@PEAPEAUIDXGISwapBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::CreateSwapBuffer(void *, struct DXGI_SWAP_BUFFER_DESC const *, struct IDXGISwapBuffer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 9, byte_offset: 72, target_rva: 0x57270, target_id: Some("?Present@CDXGISwapPool@@UEAAJIPEBQEAUIDXGISwapBuffer@@I0PEBUtagPOINT@@0PEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::Present(unsigned int, struct IDXGISwapBuffer * const *, unsigned int, struct IDXGISwapBuffer * const *, struct tagPOINT const *, struct IDXGISwapBuffer * const *, struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 10, byte_offset: 80, target_rva: 0x58190, target_id: Some("?SyncPresent@CDXGISwapPool@@UEAAJIPEBQEAUIDXGISwapBuffer@@I0PEBUtagPOINT@@0PEBUtagRECT@@_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::SyncPresent(unsigned int, struct IDXGISwapBuffer * const *, unsigned int, struct IDXGISwapBuffer * const *, struct tagPOINT const *, struct IDXGISwapBuffer * const *, struct tagRECT const *, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 11, byte_offset: 88, target_rva: 0x22AF0, target_id: Some("?GetDesc@CDXGISwapPool@@UEAAXPEAUDXGI_SWAP_POOL_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapPool::GetDesc(struct DXGI_SWAP_POOL_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 12, byte_offset: 96, target_rva: 0x56740, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 13, byte_offset: 104, target_rva: 0x22C80, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapPool>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 14, byte_offset: 112, target_rva: 0x93E0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapPool>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA40, slot: 0, byte_offset: 0, target_rva: 0x22B70, target_id: Some("?QueryInterface@CSwapBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CSwapBuffer::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA40, slot: 1, byte_offset: 8, target_rva: 0x22C80, target_id: Some("?AddRef@CSwapBuffer@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CSwapBuffer::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA40, slot: 2, byte_offset: 16, target_rva: 0x57E40, target_id: Some("?Release@CSwapBuffer@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CSwapBuffer::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA40, slot: 3, byte_offset: 24, target_rva: 0x22B00, target_id: Some("?GetDesc@CSwapBuffer@@UEAAXPEAUDXGI_SWAP_BUFFER_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSwapBuffer::GetDesc(struct DXGI_SWAP_BUFFER_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA40, slot: 4, byte_offset: 32, target_rva: 0x22AD0, target_id: Some("?GetCompositionSurface@CSwapBuffer@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CSwapBuffer::GetCompositionSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA40, slot: 5, byte_offset: 40, target_rva: 0x22AC0, target_id: Some("?GetBindId@CSwapBuffer@@UEAA_KXZ"), target_name: Some("public: virtual uint64_t __cdecl CSwapBuffer::GetBindId(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 0, byte_offset: 0, target_rva: 0x22CA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 1, byte_offset: 8, target_rva: 0x22C20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 2, byte_offset: 16, target_rva: 0x22CE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 3, byte_offset: 24, target_rva: 0x22D10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 4, byte_offset: 32, target_rva: 0x22D20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 5, byte_offset: 40, target_rva: 0x22C70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 6, byte_offset: 48, target_rva: 0x22C60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 7, byte_offset: 56, target_rva: 0x22C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 8, byte_offset: 64, target_rva: 0x5AE20, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 9, byte_offset: 72, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA70, slot: 10, byte_offset: 80, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 0, byte_offset: 0, target_rva: 0x22C90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 1, byte_offset: 8, target_rva: 0x22C10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 2, byte_offset: 16, target_rva: 0x22CD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 3, byte_offset: 24, target_rva: 0x5C4E0, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 4, byte_offset: 32, target_rva: 0x5C5A0, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 5, byte_offset: 40, target_rva: 0x5B050, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 6, byte_offset: 48, target_rva: 0x5AFE0, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 7, byte_offset: 56, target_rva: 0x5AEB0, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 8, byte_offset: 64, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 9, byte_offset: 72, target_rva: 0x22C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 10, byte_offset: 80, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 11, byte_offset: 88, target_rva: 0x22C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 12, byte_offset: 96, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAC8, slot: 13, byte_offset: 104, target_rva: 0x59C50, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 0, byte_offset: 0, target_rva: 0x5C030, target_id: Some("?QueryInterface@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 1, byte_offset: 8, target_rva: 0x59330, target_id: Some("?AddRef@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 2, byte_offset: 16, target_rva: 0x5C110, target_id: Some("?Release@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 3, byte_offset: 24, target_rva: 0x22D30, target_id: Some("?UCAddUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 4, byte_offset: 32, target_rva: 0x5C680, target_id: Some("?UCReleaseUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 5, byte_offset: 40, target_rva: 0x93E0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 6, byte_offset: 48, target_rva: 0x93E0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 7, byte_offset: 56, target_rva: 0x4C330, target_id: Some("?UCDestroy@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 8, byte_offset: 64, target_rva: 0x59200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 9, byte_offset: 72, target_rva: 0x22C80, target_id: Some("?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BB38, slot: 10, byte_offset: 80, target_rva: 0x93E0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 0, byte_offset: 0, target_rva: 0x22CA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 1, byte_offset: 8, target_rva: 0x22C00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 2, byte_offset: 16, target_rva: 0x22CC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 3, byte_offset: 24, target_rva: 0x22D10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 4, byte_offset: 32, target_rva: 0x22D20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 5, byte_offset: 40, target_rva: 0x22C70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 6, byte_offset: 48, target_rva: 0x22C60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 7, byte_offset: 56, target_rva: 0x22C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 8, byte_offset: 64, target_rva: 0x5AE20, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 9, byte_offset: 72, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC20, slot: 10, byte_offset: 80, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 0, byte_offset: 0, target_rva: 0x22C90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 1, byte_offset: 8, target_rva: 0x22BF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 2, byte_offset: 16, target_rva: 0x22CB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 3, byte_offset: 24, target_rva: 0x5C4E0, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 4, byte_offset: 32, target_rva: 0x5C5A0, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 5, byte_offset: 40, target_rva: 0x5B050, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 6, byte_offset: 48, target_rva: 0x5AFE0, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 7, byte_offset: 56, target_rva: 0x5AEB0, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 8, byte_offset: 64, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 9, byte_offset: 72, target_rva: 0x22C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 10, byte_offset: 80, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 11, byte_offset: 88, target_rva: 0x22C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 12, byte_offset: 96, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BC78, slot: 13, byte_offset: 104, target_rva: 0x59C50, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 0, byte_offset: 0, target_rva: 0x5C030, target_id: Some("?QueryInterface@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 1, byte_offset: 8, target_rva: 0x592F0, target_id: Some("?AddRef@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 2, byte_offset: 16, target_rva: 0x5C0D0, target_id: Some("?Release@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 3, byte_offset: 24, target_rva: 0x5C600, target_id: Some("?UCAddUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 4, byte_offset: 32, target_rva: 0x5C640, target_id: Some("?UCReleaseUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 5, byte_offset: 40, target_rva: 0x93E0, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 6, byte_offset: 48, target_rva: 0x93E0, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 7, byte_offset: 56, target_rva: 0x5A760, target_id: Some("?UCDestroy@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 8, byte_offset: 64, target_rva: 0x591C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 9, byte_offset: 72, target_rva: 0x22C80, target_id: Some("?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCE8, slot: 10, byte_offset: 80, target_rva: 0x93E0, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 0, byte_offset: 0, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 1, byte_offset: 8, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 2, byte_offset: 16, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 3, byte_offset: 24, target_rva: 0x22D10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 4, byte_offset: 32, target_rva: 0x22D20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 5, byte_offset: 40, target_rva: 0x22C70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 6, byte_offset: 48, target_rva: 0x22C60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 7, byte_offset: 56, target_rva: 0x22C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 8, byte_offset: 64, target_rva: 0x5AE20, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 9, byte_offset: 72, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD40, slot: 10, byte_offset: 80, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 0, byte_offset: 0, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 1, byte_offset: 8, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 2, byte_offset: 16, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 3, byte_offset: 24, target_rva: 0x5C4E0, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 4, byte_offset: 32, target_rva: 0x5C5A0, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 5, byte_offset: 40, target_rva: 0x5B050, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 6, byte_offset: 48, target_rva: 0x5AFE0, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 7, byte_offset: 56, target_rva: 0x5AEB0, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 8, byte_offset: 64, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 9, byte_offset: 72, target_rva: 0x22C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 10, byte_offset: 80, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 11, byte_offset: 88, target_rva: 0x22C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 12, byte_offset: 96, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD98, slot: 13, byte_offset: 104, target_rva: 0x59C50, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE08, slot: 0, byte_offset: 0, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE08, slot: 1, byte_offset: 8, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE08, slot: 2, byte_offset: 16, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE08, slot: 3, byte_offset: 24, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE08, slot: 4, byte_offset: 32, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE08, slot: 5, byte_offset: 40, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE08, slot: 6, byte_offset: 48, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE08, slot: 7, byte_offset: 56, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE48, slot: 0, byte_offset: 0, target_rva: 0x5C050, target_id: Some("?QueryInterface@InterfaceAndModuleRef@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl InterfaceAndModuleRef::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE48, slot: 1, byte_offset: 8, target_rva: 0x22540, target_id: Some("?AddRef@InterfaceAndModuleRef@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl InterfaceAndModuleRef::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE48, slot: 2, byte_offset: 16, target_rva: 0x5C210, target_id: Some("?Release@InterfaceAndModuleRef@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl InterfaceAndModuleRef::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE48, slot: 3, byte_offset: 24, target_rva: 0x59240, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 0, byte_offset: 0, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 1, byte_offset: 8, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 2, byte_offset: 16, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 3, byte_offset: 24, target_rva: 0x5B820, target_id: Some("?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 4, byte_offset: 32, target_rva: 0x22C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 5, byte_offset: 40, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 6, byte_offset: 48, target_rva: 0x59CD0, target_id: Some("?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, struct IDXGISwapBufferInternal *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 7, byte_offset: 56, target_rva: 0x59400, target_id: Some("?Blt@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBUtagRECT@@1I01PEBUSUBRESOURCE_BLT_MAP@@_KII@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Blt(struct IDXGIResource *, struct tagRECT const *, struct tagRECT const *, unsigned int, struct IDXGIResource *, struct tagRECT const *, struct SUBRESOURCE_BLT_MAP const *, uint64_t, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 8, byte_offset: 64, target_rva: 0x5C470, target_id: Some("?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::SetDisplayMode(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 9, byte_offset: 72, target_rva: 0x4A6F0, target_id: Some("?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 10, byte_offset: 80, target_rva: 0x5B750, target_id: Some("?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource(void *, int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 11, byte_offset: 88, target_rva: 0x5B590, target_id: Some("?IsValidScanoutFormat@CD3D12Device@@UEAAJW4DXGI_FORMAT@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::IsValidScanoutFormat(enum DXGI_FORMAT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 12, byte_offset: 96, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 13, byte_offset: 104, target_rva: 0x4A640, target_id: Some("?GetContentProtection@CD3D12Device@@UEAA?AUDXGI_INTERNAL_CONTENT_PROTECTION@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_CONTENT_PROTECTION __cdecl CD3D12Device::GetContentProtection(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 14, byte_offset: 112, target_rva: 0x5A6F0, target_id: Some("?CreateTrackedFence@CD3D12Device@@UEAAJ_KPEBU_SECURITY_ATTRIBUTES@@KIPEAPEAUDXGI_INTERNAL_TRACKED_FENCE@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateTrackedFence(uint64_t, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned int, struct DXGI_INTERNAL_TRACKED_FENCE * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 15, byte_offset: 120, target_rva: 0x5C6C0, target_id: Some("?WaitTrackedFence@CD3D12Device@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@_KI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::WaitTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *, uint64_t, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 16, byte_offset: 128, target_rva: 0x5A7A0, target_id: Some("?DestroyTrackedFence@CD3D12Device@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::DestroyTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 17, byte_offset: 136, target_rva: 0x5AC90, target_id: Some("?Flush@CD3D12Device@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12Device::Flush(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 18, byte_offset: 144, target_rva: 0x592D0, target_id: Some("?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 19, byte_offset: 152, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 20, byte_offset: 160, target_rva: 0x5AD10, target_id: Some("?GetCaps@CD3D12Device@@UEAA?AUDXGI_INTERNAL_DEVICE_CAPS@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_DEVICE_CAPS __cdecl CD3D12Device::GetCaps(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 21, byte_offset: 168, target_rva: 0x5AD80, target_id: Some("?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 22, byte_offset: 176, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 23, byte_offset: 184, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 24, byte_offset: 192, target_rva: 0x47E40, target_id: Some("?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 25, byte_offset: 200, target_rva: 0x5AF10, target_id: Some("?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 26, byte_offset: 208, target_rva: 0x5AF50, target_id: Some("?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 27, byte_offset: 216, target_rva: 0x22C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 28, byte_offset: 224, target_rva: 0x5A7F0, target_id: Some("?EnsureChildDevice@CD3D12Device@@UEAAJPEAUIDXGIAdapter@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::EnsureChildDevice(struct IDXGIAdapter *, enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 29, byte_offset: 232, target_rva: 0x22C30, target_id: Some("?GetChildDevice@CD3D12Device@@UEAAPEAUIDXGIDeviceInternal3@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual struct IDXGIDeviceInternal3* __cdecl CD3D12Device::GetChildDevice(enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 30, byte_offset: 240, target_rva: 0x4A8C0, target_id: Some("?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 31, byte_offset: 248, target_rva: 0x4A930, target_id: Some("?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 32, byte_offset: 256, target_rva: 0x22600, target_id: Some("?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 33, byte_offset: 264, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 34, byte_offset: 272, target_rva: 0x5B670, target_id: Some("?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 35, byte_offset: 280, target_rva: 0x22CF0, target_id: Some("?SetPresentPreWaitAndPostSignal@CD3D12Device@@UEAAXI_K0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetPresentPreWaitAndPostSignal(unsigned int, uint64_t, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 36, byte_offset: 288, target_rva: 0x47EB0, target_id: Some("?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 37, byte_offset: 296, target_rva: 0x4C000, target_id: Some("?RemoveDevice@CD3D12Device@@UEAAXJ@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::RemoveDevice(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 38, byte_offset: 304, target_rva: 0x4C140, target_id: Some("?SetMarkerIfRenderInstrumentationEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetMarkerIfRenderInstrumentationEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 39, byte_offset: 312, target_rva: 0x4B340, target_id: Some("?LogDroppedAPICallIfEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::LogDroppedAPICallIfEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 40, byte_offset: 320, target_rva: 0x49380, target_id: Some("?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 41, byte_offset: 328, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 42, byte_offset: 336, target_rva: 0x22AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 43, byte_offset: 344, target_rva: 0x225E0, target_id: Some("?CheckCompositionColorSpaceSupport@CD3D12Device@@UEAAXW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@01PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckCompositionColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 44, byte_offset: 352, target_rva: 0x225F0, target_id: Some("?CheckMultiPlaneOverlayColorSpaceSupport@CD3D12Device@@UEAAXIW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckMultiPlaneOverlayColorSpaceSupport(unsigned int, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 45, byte_offset: 360, target_rva: 0x4B2A0, target_id: Some("?IsXBOX@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::IsXBOX(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 46, byte_offset: 368, target_rva: 0x226B0, target_id: Some("?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 47, byte_offset: 376, target_rva: 0x93E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 48, byte_offset: 384, target_rva: 0x4C130, target_id: Some("?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFF0, slot: 0, byte_offset: 0, target_rva: 0x5DC50, target_id: Some("?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGILightweightDevice>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFF0, slot: 1, byte_offset: 8, target_rva: 0x22490, target_id: Some("?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFF0, slot: 2, byte_offset: 16, target_rva: 0x5DC70, target_id: Some("?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFF0, slot: 3, byte_offset: 24, target_rva: 0x5DF70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFF0, slot: 4, byte_offset: 32, target_rva: 0x5E270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFF0, slot: 5, byte_offset: 40, target_rva: 0x4AC50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFF0, slot: 6, byte_offset: 48, target_rva: 0x226D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFF0, slot: 7, byte_offset: 56, target_rva: 0x5D6D0, target_id: Some("?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFF0, slot: 8, byte_offset: 64, target_rva: 0x22D40, target_id: Some("?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFF0, slot: 9, byte_offset: 72, target_rva: 0x5CE10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C040, slot: 0, byte_offset: 0, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C040, slot: 1, byte_offset: 8, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C040, slot: 2, byte_offset: 16, target_rva: 0x20EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C040, slot: 3, byte_offset: 24, target_rva: 0x5DF70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C040, slot: 4, byte_offset: 32, target_rva: 0x5E270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C040, slot: 5, byte_offset: 40, target_rva: 0x4AC50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C040, slot: 6, byte_offset: 48, target_rva: 0x226D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C040, slot: 7, byte_offset: 56, target_rva: 0x5D6D0, target_id: Some("?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C040, slot: 8, byte_offset: 64, target_rva: 0x22D40, target_id: Some("?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C150, slot: 0, byte_offset: 0, target_rva: 0x5F910, target_id: Some("?QueryInterface@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGI2Factory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C150, slot: 1, byte_offset: 8, target_rva: 0x22490, target_id: Some("?AddRef@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Factory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C150, slot: 2, byte_offset: 16, target_rva: 0x5F9D0, target_id: Some("?Release@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Factory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C150, slot: 3, byte_offset: 24, target_rva: 0x5EC20, target_id: Some("?CreateDisplayEnumeration@CDXGI2Factory@@UEAAJIPEAPEAUIDXGI2PreviewDisplayEnumeration@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Factory::CreateDisplayEnumeration(unsigned int, struct IDXGI2PreviewDisplayEnumeration * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C150, slot: 4, byte_offset: 32, target_rva: 0x5EC90, target_id: Some("?CreateDisplaySwapChain@CDXGI2Factory@@UEAAJPEAUIUnknown@@PEAUIDXGI2PreviewDisplay@@PEBUDXGI2_PREVIEW_SWAPCHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Factory::CreateDisplaySwapChain(struct IUnknown *, struct IDXGI2PreviewDisplay *, struct DXGI2_PREVIEW_SWAPCHAIN_DESC const *, struct IDXGISwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C150, slot: 5, byte_offset: 40, target_rva: 0x5EB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C180, slot: 0, byte_offset: 0, target_rva: 0x5F8D0, target_id: Some("?QueryInterface@?$CComObject@VCDXGI2Display@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGI2Display>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C180, slot: 1, byte_offset: 8, target_rva: 0x22490, target_id: Some("?AddRef@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Display>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C180, slot: 2, byte_offset: 16, target_rva: 0x5F930, target_id: Some("?Release@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Display>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C180, slot: 3, byte_offset: 24, target_rva: 0x22D50, target_id: Some("?GetDesc@CDXGI2Display@@UEAAJPEAUDXGI2_PREVIEW_DISPLAY_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Display::GetDesc(struct DXGI2_PREVIEW_DISPLAY_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C180, slot: 4, byte_offset: 32, target_rva: 0x5FBD0, target_id: Some("?WaitForVBlank@CDXGI2Display@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGI2Display::WaitForVBlank(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C180, slot: 5, byte_offset: 40, target_rva: 0x5F5F0, target_id: Some("?GetPowerState@CDXGI2Display@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGI2Display::GetPowerState(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C180, slot: 6, byte_offset: 48, target_rva: 0x5EB00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1B8, slot: 0, byte_offset: 0, target_rva: 0x5F8F0, target_id: Some("?QueryInterface@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGI2Enumeration>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1B8, slot: 1, byte_offset: 8, target_rva: 0x22490, target_id: Some("?AddRef@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Enumeration>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1B8, slot: 2, byte_offset: 16, target_rva: 0x5F9D0, target_id: Some("?Release@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Enumeration>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1B8, slot: 3, byte_offset: 24, target_rva: 0x5F500, target_id: Some("?GetCount@CDXGI2Enumeration@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGI2Enumeration::GetCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1B8, slot: 4, byte_offset: 32, target_rva: 0x5F530, target_id: Some("?GetItem@CDXGI2Enumeration@@UEAAJIPEAPEAUIDXGI2PreviewDisplay@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Enumeration::GetItem(unsigned int, struct IDXGI2PreviewDisplay * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1B8, slot: 5, byte_offset: 40, target_rva: 0x5EB40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
];

/// Reads a raw function pointer from an object's primary vftable.
///
/// # Safety
/// `object` must point to a live object with a readable primary vftable,
/// and `slot` must be valid for that concrete object. This function does
/// not invent or transmute a callable signature.
pub unsafe fn raw_object_slot(object: *const c_void, slot: usize) -> Option<*const ()> {
if object.is_null() { return None; }
let table = unsafe { *(object.cast::<*const *const ()>()) };
if table.is_null() { return None; }
let target = unsafe { *table.add(slot) };
(!target.is_null()).then_some(target)
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIAdapter>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 13: public: virtual void __cdecl CDXGIAdapter::UnregisterHardwareContentProtectionTeardownStatus(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_13_UnregisterHardwareContentProtectionTeardownStatus(this: *mut c_void, p0: u32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 16: public: virtual long __cdecl CDXGIAdapter::RegisterVideoMemoryBudgetChangeNotificationEvent(void *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_16_RegisterVideoMemoryBudgetChangeNotificationEvent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 17: public: virtual void __cdecl CDXGIAdapter::UnregisterVideoMemoryBudgetChangeNotification(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_17_UnregisterVideoMemoryBudgetChangeNotification(this: *mut c_void, p0: u32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl CDXGIDeviceSubObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::GetDevice(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_18_GetDevice(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 23: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3_vslot_23_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: public: virtual void __cdecl CDXGIBaseAdapter::RetireUsage(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapterInternal2_vslot_6_RetireUsage(this: *mut c_void, p0: u32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual void __cdecl CDXGIBaseAdapter::SetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapterInternal2_vslot_7_SetAdapterCapabilities(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual void __cdecl CDXGIBaseAdapter::GetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapterInternal2_vslot_8_GetAdapterCapabilities(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual bool __cdecl CDXGIBaseAdapter::IsWARP(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapterInternal2_vslot_9_IsWARP(this: *mut c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 10: public: virtual unsigned int __cdecl CDXGIBaseAdapter::GetPrimaryVidPnSourceId(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapterInternal2_vslot_10_GetPrimaryVidPnSourceId(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 12: public: virtual bool __cdecl CDXGIBaseAdapter::MismatchedVendorLda(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapterInternal2_vslot_12_MismatchedVendorLda(this: *mut c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 13: public: virtual bool __cdecl CDXGIBaseAdapter::IsLda(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapterInternal2_vslot_13_IsLda(this: *mut c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl CDXGIAdapter::CloseKernelHandle(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGIAdapter_vslot_4_CloseKernelHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedFactoryChild_vslot_0_TakeLock(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedFactoryChild_vslot_1_ReleaseLock(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CModule_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual long __cdecl ATL::CAtlModule::Lock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CModule_vslot_1_Lock(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual long __cdecl ATL::CAtlModule::Unlock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CModule_vslot_2_Unlock(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl ATL::CAtlModule::GetLockCount(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CModule_vslot_3_GetLockCount(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl ATL::CAtlModule::GetGITPtr(struct IGlobalInterfaceTable * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CModule_vslot_4_GetGITPtr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl ATL::CAtlModuleT<class CModule>::AddCommonRGSReplacements(struct IRegistrarBase *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CModule_vslot_5_AddCommonRGSReplacements(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGIOutput::ModifyGammaControl(struct DXGI_RGB const *, struct DXGI_RGB const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputPartner_vslot_3_ModifyGammaControl(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 3: public: virtual int __cdecl CDXGIOutput::HasDDAClient(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDWM_vslot_3_HasDDAClient(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual long __cdecl CDXGIOutput::WaitForVBlankOrObjects(unsigned int, void * const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDWM_vslot_6_WaitForVBlankOrObjects(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 8: public: virtual long __cdecl CDXGIOutput::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDWM_vslot_8_GetFrameStatisticsDWM(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CDXGIOutput::GetVBlankEvent(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDWM_vslot_9_GetVBlankEvent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual int __cdecl CDXGIOutput::IsIndependentFlipSupported(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDWM_vslot_10_IsIndependentFlipSupported(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::TakeLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_vslot_0_TakeLock(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::ReleaseLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_vslot_1_ReleaseLock(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 6: public: virtual long __cdecl CDXGIOutput::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 9: public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode(struct DXGI_MODE_DESC const *, struct DXGI_MODE_DESC *, struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_9_FindClosestMatchingMode(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl CDXGIOutput::TakeOwnership(struct IUnknown *, int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_11_TakeOwnership(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 12: public: virtual void __cdecl CDXGIOutput::ReleaseOwnership(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_12_ReleaseOwnership(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 13: public: virtual long __cdecl CDXGIOutput::GetGammaControlCapabilities(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_13_GetGammaControlCapabilities(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 14: public: virtual long __cdecl CDXGIOutput::SetGammaControl(struct DXGI_GAMMA_CONTROL const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_14_SetGammaControl(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 15: public: virtual long __cdecl CDXGIOutput::GetGammaControl(struct DXGI_GAMMA_CONTROL *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_15_GetGammaControl(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 16: public: virtual long __cdecl CDXGIOutput::SetDisplaySurface(struct IDXGISurface *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_16_SetDisplaySurface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 17: public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData(struct IDXGISurface *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_17_GetDisplaySurfaceData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl CDXGIOutput::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_18_GetFrameStatistics(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 20: public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode1(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_20_FindClosestMatchingMode1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 21: public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData1(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_21_GetDisplaySurfaceData1(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 22: public: virtual long __cdecl CDXGIOutput::DuplicateOutput(struct IUnknown *, struct IDXGIOutputDuplication * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_22_DuplicateOutput(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 23: public: virtual int __cdecl CDXGIOutput::SupportsOverlays(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_23_SupportsOverlays(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 26: public: virtual long __cdecl CDXGIOutput::DuplicateOutput1(struct IUnknown *, unsigned int, unsigned int, enum DXGI_FORMAT const *, struct IDXGIOutputDuplication * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_26_DuplicateOutput1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 27: public: virtual long __cdecl CDXGIDeviceSubObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::GetDevice(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_27_GetDevice(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 31: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5_vslot_31_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual void __cdecl CDXGIFactory::TakeLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedObject_vslot_0_TakeLock(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual void __cdecl CDXGIFactory::ReleaseLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedObject_vslot_1_ReleaseLock(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual void __cdecl CDXGIFactory::LOEnter(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ILockOwner_vslot_3_LOEnter(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual void __cdecl CDXGIFactory::LOLeave(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ILockOwner_vslot_4_LOLeave(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual int __cdecl CDXGIFactory::LOTryEnter(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ILockOwner_vslot_5_LOTryEnter(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual unsigned int __cdecl CDXGIFactory::GetVidPnSourceId(struct IDXGIOutput *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryTest_vslot_3_GetVidPnSourceId(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: public: virtual long __cdecl CDXGIFactory::ApplicationPresentationMode(struct HWND__*, void *, enum DXGI_APPLICATION_PRESENT_MODE *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryPartner_vslot_6_ApplicationPresentationMode(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 3: public: virtual int __cdecl CDXGIFactory::IsStereoEnabled(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDisplayControl_vslot_3_IsStereoEnabled(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual void __cdecl CDXGIFactory::SetStereoEnabled(int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDisplayControl_vslot_4_SetStereoEnabled(this: *mut c_void, p0: i32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CDXGIFactory::DumpProducer(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDebugProducer_vslot_3_DumpProducer(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl CDXGIFactory::DumpObject(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDebugProducer_vslot_4_DumpObject(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual void __cdecl CDXGIFactory::GetSummaryInfoQueueMessageID(int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDebugProducer_vslot_5_GetSummaryInfoQueueMessageID(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CDXGIFactory::CreateSwapChainDDA(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct IDXGIOutput *, struct IDXGISwapChainDWM1* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryDWM2_vslot_4_CreateSwapChainDDA(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 4: public: virtual long __cdecl CDXGIFactory::CreateDecodeSwapChainForCompositionSurfaceHandle(struct IUnknown *, void *, struct DXGI_DECODE_SWAP_CHAIN_DESC *, struct IDXGIResource *, struct IDXGIOutput *, struct IDXGIDecodeSwapChain * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryMedia_vslot_4_CreateDecodeSwapChainForCompositionSurfaceHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 3: public: virtual long __cdecl CDXGIFactory::CreateSwapPoolInternal(struct IUnknown *, struct DXGI_SWAP_POOL_DESC const *, struct IDXGISwapPool * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryInternal_vslot_3_CreateSwapPoolInternal(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual void __cdecl CDXGIFactory::RegisterStereoStatusWinRTDisplayPropertiesCB(void *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryInternal_vslot_4_RegisterStereoStatusWinRTDisplayPropertiesCB(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatusWinRTDisplayPropertiesCB(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryInternal_vslot_5_UnregisterStereoStatusWinRTDisplayPropertiesCB(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl CDXGIFactory::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CDXGIFactory::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 9: public: virtual long __cdecl CDXGIFactory::GetWindowAssociation(struct HWND__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_9_GetWindowAssociation(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CDXGIFactory::CreateSwapChain(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC *, struct IDXGISwapChain * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_10_CreateSwapChain(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 13: public: virtual int __cdecl CDXGIFactory::IsCurrent(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_13_IsCurrent(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 14: public: virtual int __cdecl CDXGIFactory::IsWindowedStereoEnabled(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_14_IsWindowedStereoEnabled(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 15: public: virtual long __cdecl CDXGIFactory::CreateSwapChainForHwnd(struct IUnknown *, struct HWND__*, struct DXGI_SWAP_CHAIN_DESC1const *, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_15_CreateSwapChainForHwnd(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 16: public: virtual long __cdecl CDXGIFactory::CreateSwapChainForCoreWindow(struct IUnknown *, struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_16_CreateSwapChainForCoreWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 17: public: virtual long __cdecl CDXGIFactory::GetSharedResourceAdapterLuid(void *, struct _LUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_17_GetSharedResourceAdapterLuid(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 18: public: virtual long __cdecl CDXGIFactory::RegisterStereoStatusWindow(struct HWND__*, unsigned int, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_18_RegisterStereoStatusWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 20: public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatus(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_20_UnregisterStereoStatus(this: *mut c_void, p0: u32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual long __cdecl CDXGIFactory::RegisterOcclusionStatusWindow(struct HWND__*, unsigned int, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_21_RegisterOcclusionStatusWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 25: public: virtual unsigned int __cdecl CDXGIFactory::GetCreationFlags(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_25_GetCreationFlags(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 27: public: virtual long __cdecl CDXGIFactory::EnumWarpAdapter(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_27_EnumWarpAdapter(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 28: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory4_vslot_28_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 28) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_3_HasProxyFrontBufferSurface(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDecodeSwapChain_vslot_3_PresentBuffer(this: *mut c_void, p0: u32, p1: u32, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDXGISwapChain::SetSourceRect(struct tagRECT const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDecodeSwapChain_vslot_4_SetSourceRect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CDXGISwapChain::SetTargetRect(struct tagRECT const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDecodeSwapChain_vslot_5_SetTargetRect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: public: virtual long __cdecl CDXGISwapChain::SetDestSize(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDecodeSwapChain_vslot_6_SetDestSize(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CDXGISwapChain::GetSourceRect(struct tagRECT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDecodeSwapChain_vslot_7_GetSourceRect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl CDXGISwapChain::GetTargetRect(struct tagRECT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDecodeSwapChain_vslot_8_GetTargetRect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CDXGISwapChain::GetDestSize(unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDecodeSwapChain_vslot_9_GetDestSize(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainInternal_vslot_5_GetCurrentCommandQueue(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 3: public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsMedia(struct DXGI_FRAME_STATISTICS_MEDIA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainMedia_vslot_3_GetFrameStatisticsMedia(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CDXGISwapChain::SetPresentDuration(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainMedia_vslot_4_SetPresentDuration(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsPartner(struct DXGI_FRAME_STATISTICS_PARTNER *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainPartner_vslot_10_GetFrameStatisticsPartner(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 16: public: virtual long __cdecl CDXGISwapChain::PresentDWM(unsigned int, unsigned int, unsigned int, struct tagRECT const *, unsigned int, struct DXGI_SCROLL_RECT const *, struct IDXGIResource *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_16_PresentDWM(this: *mut c_void, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6, p7) }
}

/// Slot 17: public: virtual long __cdecl CDXGISwapChain::GetLogicalSurfaceHandle(uint64_t *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_17_GetLogicalSurfaceHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 19: public: virtual long __cdecl CDXGISwapChain::GetCompositionSurface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_19_GetCompositionSurface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 22: public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_22_CheckMultiplaneOverlaySupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 23: public: virtual long __cdecl CDXGISwapChain::PresentMultiplaneOverlay(unsigned int, unsigned int, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_23_PresentMultiplaneOverlay(this: *mut c_void, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 25: public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_25_SetPrivateFrameDuration(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 26: public: virtual long __cdecl CDXGISwapChain::SetHardwareProtection(int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_26_SetHardwareProtection(this: *mut c_void, p0: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 27: public: virtual long __cdecl CDXGISwapChain::GetHardwareProtection(int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_27_GetHardwareProtection(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 29: public: virtual long __cdecl CDXGISwapChain::SwapBuffers(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_29_SwapBuffers(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 3: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCAddUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_3_UCAddUse(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCReleaseUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_4_UCReleaseUse(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCDestroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_7_UCDestroy(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_8_UCQueryInterface(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 0: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChain>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 8: public: virtual long __cdecl CDXGISwapChain::Present(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_8_Present(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 14: public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_14_ResizeTarget(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 16: public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_16_GetFrameStatistics(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 19: public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_19_GetFullscreenDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 20: public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_20_GetHwnd(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_21_GetCoreWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 22: public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain3]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_22_Present1(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 23: public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_23_IsTemporaryMonoSupported(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 24: public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_24_GetRestrictToOutput(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 25: public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_25_SetBackgroundColor(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 26: public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_26_GetBackgroundColor(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 28: public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_28_GetRotation(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 28) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 29: public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_29_SetSourceSize(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 30: public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_30_GetSourceSize(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 32: public: virtual long __cdecl CDXGISwapChain::GetMaximumFrameLatency(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_32_GetMaximumFrameLatency(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 35: public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_35_GetMatrixTransform(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 35) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 36: public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_36_GetCurrentBackBufferIndex(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 40: public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupportInternal(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_40_CheckMultiplaneOverlaySupportInternal(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 40) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 41: public: virtual long __cdecl CDXGISwapChain::PresentMultiplaneOverlayInternal(unsigned int, unsigned int, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_41_PresentMultiplaneOverlayInternal(this: *mut c_void, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 41) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 42: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_42_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 42) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 43: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChain>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_43_LUCCompleteLayerConstruction(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 43) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 44: public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChain>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain3_vslot_44_LUCBeginLayerDestruction(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 44) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn com_error_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIIUnknownNotifier_void__class_CDXGIOutput_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__length_error_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl exception::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__length_error_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__error_category_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__error_category_vslot_4_equivalent(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: i32) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, i32) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__error_category_vslot_5_equivalent(this: *const c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, i32, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Generic_error_category_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::_Generic_error_category::name(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Generic_error_category_vslot_1_name(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Generic_error_category_vslot_4_equivalent(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: i32) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, i32) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Generic_error_category_vslot_5_equivalent(this: *const c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, i32, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Iostream_error_category_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::_Iostream_error_category::name(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Iostream_error_category_vslot_1_name(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Iostream_error_category_vslot_4_equivalent(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: i32) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, i32) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Iostream_error_category_vslot_5_equivalent(this: *const c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, i32, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___System_error_category_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::_System_error_category::name(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___System_error_category_vslot_1_name(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___System_error_category_vslot_4_equivalent(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: i32) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, i32) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___System_error_category_vslot_5_equivalent(this: *const c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, i32, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn type_info_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSourceBits_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: private: virtual long __cdecl CDXGKernelEnumeration::DisplayConfigGetDeviceInfo(struct DISPLAYCONFIG_DEVICE_INFO_HEADER *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGKernelEnumeration_vslot_0_DisplayConfigGetDeviceInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: private: virtual long __cdecl CDXGKernelEnumeration::D3DKMTEscape(struct _D3DKMT_ESCAPE const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGKernelEnumeration_vslot_1_D3DKMTEscape(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_alloc_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl exception::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_alloc_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedFactoryChild_vslot_0_TakeLock_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedFactoryChild_vslot_1_ReleaseLock_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPublicUseCountWatcher::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPublicUseCountWatcher_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPublicUseCountWatcher::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPublicUseCountWatcher_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPublicUseCountWatcher::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPublicUseCountWatcher_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCAddUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPublicUseCountWatcher_vslot_3_UCAddUse(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCReleaseUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPublicUseCountWatcher_vslot_4_UCReleaseUse(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual void __cdecl CPublicUseCountWatcher::UCBreakCyclicReferences(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPublicUseCountWatcher_vslot_5_UCBreakCyclicReferences(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual void __cdecl CPublicUseCountWatcher::UCEstablishCyclicReferences(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPublicUseCountWatcher_vslot_6_UCEstablishCyclicReferences(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual void __cdecl CPublicUseCountWatcher::UCDestroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPublicUseCountWatcher_vslot_7_UCDestroy(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CPublicUseCountWatcher::UCQueryInterface(unsigned long, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPublicUseCountWatcher_vslot_8_UCQueryInterface(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 0: public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::TakeLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIOutput_vslot_0_TakeLock(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::ReleaseLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIOutput_vslot_1_ReleaseLock(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 6: public: virtual long __cdecl CDXGIOutputDuplication::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual void __cdecl CDXGIOutputDuplication::GetDesc(struct DXGI_OUTDUPL_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_7_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl CDXGIOutputDuplication::AcquireNextFrame(unsigned int, struct DXGI_OUTDUPL_FRAME_INFO *, struct IDXGIResource * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_8_AcquireNextFrame(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 9: public: virtual long __cdecl CDXGIOutputDuplication::GetFrameDirtyRects(unsigned int, struct tagRECT *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_9_GetFrameDirtyRects(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 10: public: virtual long __cdecl CDXGIOutputDuplication::GetFrameMoveRects(unsigned int, struct DXGI_OUTDUPL_MOVE_RECT *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_10_GetFrameMoveRects(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl CDXGIOutputDuplication::GetFramePointerShape(unsigned int, void *, unsigned int *, struct DXGI_OUTDUPL_POINTER_SHAPE_INFO *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_11_GetFramePointerShape(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 12: public: virtual long __cdecl CDXGIOutputDuplication::MapDesktopSurface(struct DXGI_MAPPED_RECT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_12_MapDesktopSurface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual long __cdecl CDXGIOutputDuplication::UnMapDesktopSurface(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_13_UnMapDesktopSurface(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 14: public: virtual long __cdecl CDXGIOutputDuplication::ReleaseFrame(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_14_ReleaseFrame(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 15: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication_vslot_15_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSourceBitsDIBSection_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl CSourceBitsDIBSection::Map(unsigned int, struct DXGI_MAPPED_RECT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSourceBitsDIBSection_vslot_1_Map(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 2: public: virtual void __cdecl CSourceBitsDIBSection::Unmap(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSourceBitsDIBSection_vslot_2_Unmap(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual void __cdecl CSourceBitsDIBSection::GetDesc(struct DXGI_SURFACE_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSourceBitsDIBSection_vslot_3_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSourceBitsExistingDXGISurface_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl CSourceBitsExistingDXGISurface::Map(unsigned int, struct DXGI_MAPPED_RECT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSourceBitsExistingDXGISurface_vslot_1_Map(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 2: public: virtual void __cdecl CSourceBitsExistingDXGISurface::Unmap(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSourceBitsExistingDXGISurface_vslot_2_Unmap(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual void __cdecl CSourceBitsExistingDXGISurface::GetDesc(struct DXGI_SURFACE_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSourceBitsExistingDXGISurface_vslot_3_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual bool __cdecl CCloserDMF<4>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CCloserDMF_4_vslot_0_CloserDMF(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual bool __cdecl CCloserDMF<3>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CCloserDMF_3_vslot_0_CloserDMF(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual bool __cdecl CCloserDMF<2>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CCloserDMF_2_vslot_0_CloserDMF(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual bool __cdecl CCloserDMF<1>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CCloserDMF_1_vslot_0_CloserDMF(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual bool __cdecl CCloserDMF<0>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CCloserDMF_0_vslot_0_CloserDMF(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 3: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCAddUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_3_UCAddUse_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCReleaseUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_4_UCReleaseUse_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCDestroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_7_UCDestroy_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CDXGIIndirectSwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_8_UCQueryInterface_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 0: public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl CDXGIUseCountedObjectImpl<struct ILockOwner, struct IDXGIIndirectSwapChain>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CDXGIIndirectSwapChain::AcquireBuffer(unsigned int *, struct IDXGIResource * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_7_AcquireBuffer(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 8: public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseBuffer(unsigned int, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_8_ReleaseBuffer(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 9: public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseAndAcquireBuffer(unsigned int, void *, unsigned int *, struct IDXGIResource * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_9_ReleaseAndAcquireBuffer(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 10: public: virtual long __cdecl CDXGIIndirectSwapChain::GetMetaData(unsigned int, void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_10_GetMetaData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl CDXGIIndirectSwapChain::GetGlobalMetaData(unsigned int, void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_11_GetGlobalMetaData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 12: public: virtual long __cdecl CDXGIIndirectSwapChain::SetGlobalMetaData(unsigned int, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_12_SetGlobalMetaData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 14: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_14_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 15: public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_15_LUCCompleteLayerConstruction(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 16: public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_16_LUCBeginLayerDestruction(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl TComObject<class CD3D12Device>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl TComObject<class CD3D12Device>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl TComObject<class CD3D12Device>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_3_Present(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 6: public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, struct IDXGISwapBufferInternal *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_6_CreateSurfaceInternal(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9) }
}

/// Slot 8: public: virtual long __cdecl CD3D12Device::SetDisplayMode(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_8_SetDisplayMode(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_9_GetGammaCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CD3D12Device::OpenSharedResource(void *, int, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_10_OpenSharedResource(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 16: public: virtual long __cdecl CD3D12Device::DestroyTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_16_DestroyTrackedFence(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 17: public: virtual int __cdecl CD3D12Device::Flush(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_17_Flush(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_18_AcquireResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_21_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 24: public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_24_CheckDirectFlipSupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 25: public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_25_GetDeviceRemovedReason(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 26: public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_26_GetFlipExSemaphoreHandle(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 30: public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_30_GetMultiplaneOverlayCaps(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 31: public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_31_GetMultiplaneOverlayGroupCaps(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 32: public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_32_CheckMultiplaneOverlaySupport(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 34: public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_34_OpenSharedResource1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 36: public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_36_CheckPresentDurationSupport(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 37: public: virtual void __cdecl CD3D12Device::RemoveDevice(long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_37_RemoveDevice(this: *mut c_void, p0: i32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 37) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 40: public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_40_DriverSupportsOverlays(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 40) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 45: public: virtual int __cdecl CD3D12Device::IsXBOX(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_45_IsXBOX(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 45) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 46: public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_46_GetHardwareProtectionCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 46) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 48: public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_48_ResolveSharedResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 48) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 49: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12Device_vslot_49_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 49) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapPool>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainInternal_vslot_3_LUCCompleteLayerConstruction(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl CDXGISwapPool::GetResourceParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainInternal_vslot_4_GetResourceParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 8: public: virtual long __cdecl CDXGISwapPool::CopyFrontBuffer(struct IDXGIResource *, struct IDXGISwapBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDebugSwapPool_vslot_8_CopyFrontBuffer(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 3: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::UCAddUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_3_UCAddUse_3(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::UCReleaseUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_4_UCReleaseUse_3(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapPool>::UCDestroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_7_UCDestroy_3(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CDXGISwapPool::UCQueryInterface(unsigned long, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_8_UCQueryInterface_3(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 0: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapPool>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl CDXGISwapPool::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl CDXGISwapPool::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 8: public: virtual long __cdecl CDXGISwapPool::CreateSwapBuffer(void *, struct DXGI_SWAP_BUFFER_DESC const *, struct IDXGISwapBuffer * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_8_CreateSwapBuffer(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 9: public: virtual long __cdecl CDXGISwapPool::Present(unsigned int, struct IDXGISwapBuffer * const *, unsigned int, struct IDXGISwapBuffer * const *, struct tagPOINT const *, struct IDXGISwapBuffer * const *, struct tagRECT const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_9_Present(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 11: public: virtual void __cdecl CDXGISwapPool::GetDesc(struct DXGI_SWAP_POOL_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_11_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 12: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_12_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapPool>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_13_LUCCompleteLayerConstruction(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 14: public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapPool>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapPool_vslot_14_LUCBeginLayerDestruction(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CSwapBuffer::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSwapBuffer_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CSwapBuffer::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSwapBuffer_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CSwapBuffer::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSwapBuffer_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual void __cdecl CSwapBuffer::GetDesc(struct DXGI_SWAP_BUFFER_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSwapBuffer_vslot_3_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void * __cdecl CSwapBuffer::GetCompositionSurface(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CSwapBuffer_vslot_4_GetCompositionSurface(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISurface_vslot_8_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 6: public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_7_GetDevice(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 13: public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_13_CreateSharedHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 0: public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::UCAddUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_3_UCAddUse(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::UCReleaseUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_4_UCReleaseUse(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_5_LUCBeginLayerDestruction(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_6_LUCBeginLayerDestruction(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::UCDestroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_7_UCDestroy(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_8_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_9_LUCCompleteLayerConstruction(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 10: public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_10_LUCBeginLayerDestruction(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISurface_vslot_8_GetDesc_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_3_SetPrivateData_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_4_SetPrivateDataInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_5_GetPrivateData_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 6: public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_6_GetParent_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_7_GetDevice_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 13: public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_13_CreateSharedHandle_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 0: public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_0_QueryInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_1_AddRef_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_2_Release_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCAddUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_3_UCAddUse_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCReleaseUse(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_4_UCReleaseUse_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_5_LUCBeginLayerDestruction_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_6_LUCBeginLayerDestruction_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCDestroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_7_UCDestroy_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_8_abi_equivalent_2(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_9_LUCCompleteLayerConstruction_2(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 10: public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_10_LUCBeginLayerDestruction_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISurface_vslot_8_GetDesc_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_3_SetPrivateData_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_4_SetPrivateDataInterface_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_5_GetPrivateData_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 6: public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_6_GetParent_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_7_GetDevice_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 9: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_9_abi_equivalent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 11: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_11_abi_equivalent(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_13_CreateSharedHandle_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 5: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_5_abi_equivalent(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_6_abi_equivalent(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl InterfaceAndModuleRef::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn InterfaceAndModuleRef_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl InterfaceAndModuleRef::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn InterfaceAndModuleRef_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl InterfaceAndModuleRef::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn InterfaceAndModuleRef_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn InterfaceAndModuleRef_vslot_3_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_3_Present(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 6: public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, struct IDXGISwapBufferInternal *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_6_CreateSurfaceInternal(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9) }
}

/// Slot 8: public: virtual long __cdecl CD3D12Device::SetDisplayMode(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_8_SetDisplayMode(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_9_GetGammaCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CD3D12Device::OpenSharedResource(void *, int, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_10_OpenSharedResource(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 16: public: virtual long __cdecl CD3D12Device::DestroyTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_16_DestroyTrackedFence(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 17: public: virtual int __cdecl CD3D12Device::Flush(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_17_Flush(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_18_AcquireResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_21_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 24: public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_24_CheckDirectFlipSupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 25: public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_25_GetDeviceRemovedReason(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 26: public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_26_GetFlipExSemaphoreHandle(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 30: public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_30_GetMultiplaneOverlayCaps(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 31: public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_31_GetMultiplaneOverlayGroupCaps(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 32: public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_32_CheckMultiplaneOverlaySupport(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 34: public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_34_OpenSharedResource1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 36: public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_36_CheckPresentDurationSupport(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 37: public: virtual void __cdecl CD3D12Device::RemoveDevice(long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_37_RemoveDevice(this: *mut c_void, p0: i32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 37) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 40: public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_40_DriverSupportsOverlays(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 40) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 45: public: virtual int __cdecl CD3D12Device::IsXBOX(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_45_IsXBOX(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 45) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 46: public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_46_GetHardwareProtectionCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 46) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 48: public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12Device_vslot_48_ResolveSharedResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 48) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGILightweightDevice>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGILightweightDevice_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGILightweightDevice_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGILightweightDevice_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGILightweightDevice_vslot_7_GetDeviceRemovedReason(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGILightweightDevice_vslot_8_GetKernelContextHandle(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 9: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGILightweightDevice_vslot_9_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGILightweightDevice_vslot_7_GetDeviceRemovedReason(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGILightweightDevice_vslot_8_GetKernelContextHandle(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGI2Factory>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Factory_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Factory>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Factory_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Factory>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Factory_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGI2Factory::CreateDisplayEnumeration(unsigned int, struct IDXGI2PreviewDisplayEnumeration * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Factory_vslot_3_CreateDisplayEnumeration(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: public: virtual long __cdecl CDXGI2Factory::CreateDisplaySwapChain(struct IUnknown *, struct IDXGI2PreviewDisplay *, struct DXGI2_PREVIEW_SWAPCHAIN_DESC const *, struct IDXGISwapChain * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Factory_vslot_4_CreateDisplaySwapChain(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 5: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Factory_vslot_5_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGI2Display>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Display_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Display>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Display_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Display>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Display_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGI2Display::GetDesc(struct DXGI2_PREVIEW_DISPLAY_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Display_vslot_3_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CDXGI2Display::WaitForVBlank(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Display_vslot_4_WaitForVBlank(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual int __cdecl CDXGI2Display::GetPowerState(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Display_vslot_5_GetPowerState(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Display_vslot_6_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGI2Enumeration>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Enumeration_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Enumeration>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Enumeration_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Enumeration>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Enumeration_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual unsigned int __cdecl CDXGI2Enumeration::GetCount(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Enumeration_vslot_3_GetCount(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl CDXGI2Enumeration::GetItem(unsigned int, struct IDXGI2PreviewDisplay * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Enumeration_vslot_4_GetItem(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGI2Enumeration_vslot_5_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}
