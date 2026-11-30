//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `CDXGIResourceImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>'}", rva: 0x613F0, first_slot: 0, slot_count: 24, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapterInternal2'}", rva: 0x614B0, first_slot: 24, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'", rva: 0x61520, first_slot: 38, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `CLockedFactoryChild'}", rva: 0x61550, first_slot: 44, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CModule::`vftable'", rva: 0x62028, first_slot: 46, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::`vftable'", rva: 0x62188, first_slot: 52, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutputPartner'}", rva: 0x62290, first_slot: 55, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutputDWM'}", rva: 0x622B0, first_slot: 59, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `CLockedIndirectFactoryChild<class CDXGIAdapter>'}", rva: 0x62308, first_slot: 70, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `CDXGIResourceImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>'}", rva: 0x62318, first_slot: 72, slot_count: 32, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `CLockedObject'}", rva: 0x62418, first_slot: 104, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `ILockOwner'}", rva: 0x62428, first_slot: 106, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryTest'}", rva: 0x62458, first_slot: 112, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryPartner'}", rva: 0x62478, first_slot: 116, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIDisplayControl'}", rva: 0x624B0, first_slot: 123, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIDebugProducer'}", rva: 0x624D8, first_slot: 128, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryDWM'}", rva: 0x62508, first_slot: 134, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryDWM2'}", rva: 0x62528, first_slot: 138, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryMedia'}", rva: 0x62550, first_slot: 143, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryInternal'}", rva: 0x62578, first_slot: 148, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIFactory5>'}", rva: 0x625A8, first_slot: 154, slot_count: 30, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainTest'}", rva: 0x62AB8, first_slot: 184, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGIDecodeSwapChain'}", rva: 0x62AD8, first_slot: 188, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainInternal'}", rva: 0x62B38, first_slot: 200, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainMedia'}", rva: 0x62B68, first_slot: 206, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainPartner'}", rva: 0x62B98, first_slot: 212, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainXAML'}", rva: 0x62BF0, first_slot: 223, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainDWM1'}", rva: 0x62C30, first_slot: 231, slot_count: 30, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IUseCounted2'}", rva: 0x62D20, first_slot: 261, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChain3'}", rva: 0x62D68, first_slot: 270, slot_count: 45, confidence: "likely" },
    VTableInfo { name: "const _com_error::`vftable'", rva: 0x63158, first_slot: 315, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CDXGIIUnknownNotifier<void, class CDXGIOutput>::`vftable'", rva: 0x63160, first_slot: 316, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const std::length_error::`vftable'", rva: 0x63178, first_slot: 319, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::error_category::`vftable'", rva: 0x63188, first_slot: 321, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::_Generic_error_category::`vftable'", rva: 0x631B8, first_slot: 327, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::_Iostream_error_category::`vftable'", rva: 0x63200, first_slot: 333, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::_System_error_category::`vftable'", rva: 0x63258, first_slot: 339, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const type_info::`vftable'", rva: 0x645A0, first_slot: 345, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CSourceBits::`vftable'", rva: 0x64DA0, first_slot: 346, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CDXGKernelEnumeration::`vftable'", rva: 0x64DC8, first_slot: 351, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::bad_alloc::`vftable'", rva: 0x64DD8, first_slot: 353, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CD3D12Device::`vftable'", rva: 0x64DE8, first_slot: 355, slot_count: 49, confidence: "likely" },
    VTableInfo { name: "const CPublicUseCountWatcher::`vftable'", rva: 0x6AB78, first_slot: 404, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CLockedFactoryChild::`vftable'", rva: 0x6AE98, first_slot: 413, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CLockedObject::`vftable'", rva: 0x6B8C0, first_slot: 415, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'{for `CLockedIndirectFactoryChild<class CDXGIOutput>'}", rva: 0x6B8D0, first_slot: 417, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'{for `CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>'}", rva: 0x6B8E0, first_slot: 419, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const CSourceBitsDIBSection::`vftable'", rva: 0x6B960, first_slot: 435, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CSourceBitsExistingDXGISurface::`vftable'", rva: 0x6B988, first_slot: 440, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<4>::`vftable'", rva: 0x6B9B0, first_slot: 445, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<3>::`vftable'", rva: 0x6B9B8, first_slot: 446, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<2>::`vftable'", rva: 0x6B9C0, first_slot: 447, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<1>::`vftable'", rva: 0x6B9C8, first_slot: 448, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<0>::`vftable'", rva: 0x6B9D0, first_slot: 449, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `IUseCounted2'}", rva: 0x6BA00, first_slot: 455, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `IDXGIIndirectSwapChain'}", rva: 0x6BA48, first_slot: 464, slot_count: 17, confidence: "likely" },
    VTableInfo { name: "const TComObject<class CD3D12Device>::`vftable'", rva: 0x6BAD0, first_slot: 481, slot_count: 50, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapPool>::`vftable'{for `IDXGISwapChainInternal'}", rva: 0x6BCA8, first_slot: 531, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapPool>::`vftable'{for `IDXGIDebugSwapPool'}", rva: 0x6BCD8, first_slot: 537, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapPool>::`vftable'{for `IUseCounted2'}", rva: 0x6BD20, first_slot: 546, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapPool>::`vftable'{for `IDXGISwapPool'}", rva: 0x6BD68, first_slot: 555, slot_count: 15, confidence: "likely" },
    VTableInfo { name: "const CSwapBuffer::`vftable'", rva: 0x6BDE0, first_slot: 570, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGISurface'}", rva: 0x6BE10, first_slot: 576, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResource1'}", rva: 0x6BE68, first_slot: 587, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IUseCounted'}", rva: 0x6BED8, first_slot: 601, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGISurface'}", rva: 0x6BFC0, first_slot: 612, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResource1'}", rva: 0x6C018, first_slot: 623, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IUseCounted'}", rva: 0x6C088, first_slot: 637, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IDXGISurface'}", rva: 0x6C0E0, first_slot: 648, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IDXGIResource1'}", rva: 0x6C138, first_slot: 659, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IUseCounted'}", rva: 0x6C1A8, first_slot: 673, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const InterfaceAndModuleRef::`vftable'", rva: 0x6C1E8, first_slot: 681, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGILightweightDevice>::`vftable'", rva: 0x6C208, first_slot: 685, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CDXGILightweightDevice::`vftable'", rva: 0x6C258, first_slot: 695, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGI2Factory>::`vftable'", rva: 0x6C360, first_slot: 704, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGI2Display>::`vftable'", rva: 0x6C390, first_slot: 710, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGI2Enumeration>::`vftable'", rva: 0x6C3C8, first_slot: 717, slot_count: 6, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0x613F0, slot: 0, byte_offset: 0, target_rva: 0x12790, target_id: Some("?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIAdapter>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 1, byte_offset: 8, target_rva: 0x24E10, target_id: Some("?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 2, byte_offset: 16, target_rva: 0x125D0, target_id: Some("?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 3, byte_offset: 24, target_rva: 0xA9F0, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 4, byte_offset: 32, target_rva: 0x4B6C0, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 5, byte_offset: 40, target_rva: 0xABC0, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 6, byte_offset: 48, target_rva: 0xD580, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 7, byte_offset: 56, target_rva: 0xBD80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 8, byte_offset: 64, target_rva: 0xD750, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 9, byte_offset: 72, target_rva: 0xB1C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 10, byte_offset: 80, target_rva: 0xB960, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 11, byte_offset: 88, target_rva: 0xB760, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 12, byte_offset: 96, target_rva: 0x4310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 13, byte_offset: 104, target_rva: 0x55280, target_id: Some("?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIAdapter::UnregisterHardwareContentProtectionTeardownStatus(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 14, byte_offset: 112, target_rva: 0x37750, target_id: Some("?QueryVideoMemoryInfo@CDXGIAdapter@@UEAAJIW4DXGI_MEMORY_SEGMENT_GROUP@@PEAUDXGI_QUERY_VIDEO_MEMORY_INFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::QueryVideoMemoryInfo(unsigned int, enum DXGI_MEMORY_SEGMENT_GROUP, struct DXGI_QUERY_VIDEO_MEMORY_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 15, byte_offset: 120, target_rva: 0x37B40, target_id: Some("?SetVideoMemoryReservation@CDXGIAdapter@@UEAAJIW4DXGI_MEMORY_SEGMENT_GROUP@@_K@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::SetVideoMemoryReservation(unsigned int, enum DXGI_MEMORY_SEGMENT_GROUP, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 16, byte_offset: 128, target_rva: 0x54F90, target_id: Some("?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::RegisterVideoMemoryBudgetChangeNotificationEvent(void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 17, byte_offset: 136, target_rva: 0x553A0, target_id: Some("?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIAdapter::UnregisterVideoMemoryBudgetChangeNotification(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 18, byte_offset: 144, target_rva: 0x25080, target_id: Some("?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIDeviceSubObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 19, byte_offset: 152, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 20, byte_offset: 160, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 21, byte_offset: 168, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 22, byte_offset: 176, target_rva: 0x254C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x613F0, slot: 23, byte_offset: 184, target_rva: 0x12750, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 0, byte_offset: 0, target_rva: 0x25180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 1, byte_offset: 8, target_rva: 0x24E90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 2, byte_offset: 16, target_rva: 0x252C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 3, byte_offset: 24, target_rva: 0x37630, target_id: Some("?GetUMDDeviceSize@CDXGIBaseAdapter@@UEAA_KIII@Z"), target_name: Some("public: virtual uint64_t __cdecl CDXGIBaseAdapter::GetUMDDeviceSize(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 4, byte_offset: 32, target_rva: 0xCF50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 5, byte_offset: 40, target_rva: 0xBF10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 6, byte_offset: 48, target_rva: 0x24DF0, target_id: Some("?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::RetireUsage(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 7, byte_offset: 56, target_rva: 0xBEA0, target_id: Some("?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::SetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 8, byte_offset: 64, target_rva: 0xBE30, target_id: Some("?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::GetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 9, byte_offset: 72, target_rva: 0xD550, target_id: Some("?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::IsWARP(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 10, byte_offset: 80, target_rva: 0x55C0, target_id: Some("?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGIBaseAdapter::GetPrimaryVidPnSourceId(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 11, byte_offset: 88, target_rva: 0xBE10, target_id: Some("?WddmVersion@CDXGIBaseAdapter@@UEAA?AW4_QAI_DRIVERVERSION@@XZ"), target_name: Some("public: virtual enum _QAI_DRIVERVERSION __cdecl CDXGIBaseAdapter::WddmVersion(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 12, byte_offset: 96, target_rva: 0x37730, target_id: Some("?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::MismatchedVendorLda(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x614B0, slot: 13, byte_offset: 104, target_rva: 0x37710, target_id: Some("?IsLda@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::IsLda(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61520, slot: 0, byte_offset: 0, target_rva: 0x25190, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61520, slot: 1, byte_offset: 8, target_rva: 0x24EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61520, slot: 2, byte_offset: 16, target_rva: 0x252D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61520, slot: 3, byte_offset: 24, target_rva: 0xB090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61520, slot: 4, byte_offset: 32, target_rva: 0xB030, target_id: Some("?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::CloseKernelHandle(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61520, slot: 5, byte_offset: 40, target_rva: 0x21240, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x61550, slot: 0, byte_offset: 0, target_rva: 0x10190, target_id: Some("?TakeLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x61550, slot: 1, byte_offset: 8, target_rva: 0x101B0, target_id: Some("?ReleaseLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62028, slot: 0, byte_offset: 0, target_rva: 0x43200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62028, slot: 1, byte_offset: 8, target_rva: 0xA7F0, target_id: Some("?Lock@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::Lock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62028, slot: 2, byte_offset: 16, target_rva: 0xA810, target_id: Some("?Unlock@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::Unlock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62028, slot: 3, byte_offset: 24, target_rva: 0x24E70, target_id: Some("?GetLockCount@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::GetLockCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62028, slot: 4, byte_offset: 32, target_rva: 0x43D90, target_id: Some("?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::GetGITPtr(struct IGlobalInterfaceTable * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62028, slot: 5, byte_offset: 40, target_rva: 0x43320, target_id: Some("?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z"), target_name: Some("public: virtual long __cdecl ATL::CAtlModuleT<class CModule>::AddCommonRGSReplacements(struct IRegistrarBase *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62188, slot: 0, byte_offset: 0, target_rva: 0x4B040, target_id: Some("?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62188, slot: 1, byte_offset: 8, target_rva: 0x24F40, target_id: Some("?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62188, slot: 2, byte_offset: 16, target_rva: 0x5E70, target_id: Some("?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62290, slot: 0, byte_offset: 0, target_rva: 0x24DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62290, slot: 1, byte_offset: 8, target_rva: 0x24DA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62290, slot: 2, byte_offset: 16, target_rva: 0x24DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62290, slot: 3, byte_offset: 24, target_rva: 0x41090, target_id: Some("?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::ModifyGammaControl(struct DXGI_RGB const *, struct DXGI_RGB const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 0, byte_offset: 0, target_rva: 0x24DB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 1, byte_offset: 8, target_rva: 0x24E90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 2, byte_offset: 16, target_rva: 0x24DD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 3, byte_offset: 24, target_rva: 0x8EF0, target_id: Some("?HasDDAClient@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::HasDDAClient(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 4, byte_offset: 32, target_rva: 0x8FA0, target_id: Some("?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDesc(struct DXGI_OUTPUT_DWM_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 5, byte_offset: 40, target_rva: 0x9230, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 6, byte_offset: 48, target_rva: 0x41E50, target_id: Some("?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::WaitForVBlankOrObjects(unsigned int, void * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 7, byte_offset: 56, target_rva: 0x92B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 8, byte_offset: 64, target_rva: 0x33D40, target_id: Some("?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 9, byte_offset: 72, target_rva: 0x21B00, target_id: Some("?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetVBlankEvent(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x622B0, slot: 10, byte_offset: 80, target_rva: 0x9350, target_id: Some("?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::IsIndependentFlipSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62308, slot: 0, byte_offset: 0, target_rva: 0x101D0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62308, slot: 1, byte_offset: 8, target_rva: 0x10220, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 0, byte_offset: 0, target_rva: 0x7310, target_id: Some("?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 1, byte_offset: 8, target_rva: 0x24E10, target_id: Some("?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 2, byte_offset: 16, target_rva: 0x7150, target_id: Some("?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 3, byte_offset: 24, target_rva: 0x37810, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 4, byte_offset: 32, target_rva: 0x37B10, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 5, byte_offset: 40, target_rva: 0x37520, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 6, byte_offset: 48, target_rva: 0x8CA0, target_id: Some("?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 7, byte_offset: 56, target_rva: 0x8D00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 8, byte_offset: 64, target_rva: 0x3F4F0, target_id: Some("?GetDisplayModeList@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 9, byte_offset: 72, target_rva: 0x3F270, target_id: Some("?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode(struct DXGI_MODE_DESC const *, struct DXGI_MODE_DESC *, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 10, byte_offset: 80, target_rva: 0x8E40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 11, byte_offset: 88, target_rva: 0x41C90, target_id: Some("?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::TakeOwnership(struct IUnknown *, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 12, byte_offset: 96, target_rva: 0x41330, target_id: Some("?ReleaseOwnership@CDXGIOutput@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIOutput::ReleaseOwnership(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 13, byte_offset: 104, target_rva: 0x409E0, target_id: Some("?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControlCapabilities(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 14, byte_offset: 112, target_rva: 0x416F0, target_id: Some("?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetGammaControl(struct DXGI_GAMMA_CONTROL const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 15, byte_offset: 120, target_rva: 0x40810, target_id: Some("?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControl(struct DXGI_GAMMA_CONTROL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 16, byte_offset: 128, target_rva: 0x41560, target_id: Some("?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetDisplaySurface(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 17, byte_offset: 136, target_rva: 0x3F5B0, target_id: Some("?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 18, byte_offset: 144, target_rva: 0x40580, target_id: Some("?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 19, byte_offset: 152, target_rva: 0x3F490, target_id: Some("?GetDisplayModeList1@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList1(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 20, byte_offset: 160, target_rva: 0x3F1C0, target_id: Some("?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode1(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 21, byte_offset: 168, target_rva: 0x3F590, target_id: Some("?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData1(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 22, byte_offset: 176, target_rva: 0x3EDC0, target_id: Some("?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput(struct IUnknown *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 23, byte_offset: 184, target_rva: 0x5800, target_id: Some("?SupportsOverlays@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::SupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 24, byte_offset: 192, target_rva: 0x59C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 25, byte_offset: 200, target_rva: 0x5B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 26, byte_offset: 208, target_rva: 0x3EAD0, target_id: Some("?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput1(struct IUnknown *, unsigned int, unsigned int, enum DXGI_FORMAT const *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 27, byte_offset: 216, target_rva: 0x25080, target_id: Some("?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIDeviceSubObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 28, byte_offset: 224, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 29, byte_offset: 232, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 30, byte_offset: 240, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62318, slot: 31, byte_offset: 248, target_rva: 0x72D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62418, slot: 0, byte_offset: 0, target_rva: 0x10240, target_id: Some("?TakeLock@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62418, slot: 1, byte_offset: 8, target_rva: 0x102B0, target_id: Some("?ReleaseLock@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62428, slot: 0, byte_offset: 0, target_rva: 0x25220, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62428, slot: 1, byte_offset: 8, target_rva: 0x24F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62428, slot: 2, byte_offset: 16, target_rva: 0x25360, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62428, slot: 3, byte_offset: 24, target_rva: 0x4A510, target_id: Some("?LOEnter@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::LOEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62428, slot: 4, byte_offset: 32, target_rva: 0x4A530, target_id: Some("?LOLeave@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::LOLeave(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62428, slot: 5, byte_offset: 40, target_rva: 0x4A550, target_id: Some("?LOTryEnter@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::LOTryEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62458, slot: 0, byte_offset: 0, target_rva: 0x25210, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62458, slot: 1, byte_offset: 8, target_rva: 0x24F20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62458, slot: 2, byte_offset: 16, target_rva: 0x25350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62458, slot: 3, byte_offset: 24, target_rva: 0x25150, target_id: Some("?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual unsigned int __cdecl CDXGIFactory::GetVidPnSourceId(struct IDXGIOutput *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62478, slot: 0, byte_offset: 0, target_rva: 0x25200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62478, slot: 1, byte_offset: 8, target_rva: 0x24F10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62478, slot: 2, byte_offset: 16, target_rva: 0x25340, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62478, slot: 3, byte_offset: 24, target_rva: 0x474D0, target_id: Some("?CreateIndirectSwapChain@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@KPEAPEAUIDXGIResource@@PEAXW4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@PEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAXPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateIndirectSwapChain(struct IDXGIDevice *, unsigned long, struct IDXGIResource * *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62478, slot: 4, byte_offset: 32, target_rva: 0x4ADE0, target_id: Some("?OpenIndirectSwapChainFromHandle@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@PEAX1W4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@KPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::OpenIndirectSwapChainFromHandle(struct IDXGIDevice *, void *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, unsigned long, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62478, slot: 5, byte_offset: 40, target_rva: 0x4AEB0, target_id: Some("?OpenIndirectSwapChainFromName@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@KHPEBGPEAXW4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@KPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::OpenIndirectSwapChainFromName(struct IDXGIDevice *, unsigned long, int, unsigned short const *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, unsigned long, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62478, slot: 6, byte_offset: 48, target_rva: 0x46E80, target_id: Some("?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::ApplicationPresentationMode(struct HWND__*, void *, enum DXGI_APPLICATION_PRESENT_MODE *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x624B0, slot: 0, byte_offset: 0, target_rva: 0x251F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624B0, slot: 1, byte_offset: 8, target_rva: 0x24F00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624B0, slot: 2, byte_offset: 16, target_rva: 0x25330, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624B0, slot: 3, byte_offset: 24, target_rva: 0x10260, target_id: Some("?IsStereoEnabled@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsStereoEnabled(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x624B0, slot: 4, byte_offset: 32, target_rva: 0x55170, target_id: Some("?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::SetStereoEnabled(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x624D8, slot: 0, byte_offset: 0, target_rva: 0x251E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624D8, slot: 1, byte_offset: 8, target_rva: 0x24EF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624D8, slot: 2, byte_offset: 16, target_rva: 0x25320, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x624D8, slot: 3, byte_offset: 24, target_rva: 0x48A30, target_id: Some("?DumpProducer@CDXGIFactory@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIFactory::DumpProducer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x624D8, slot: 4, byte_offset: 32, target_rva: 0x48620, target_id: Some("?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::DumpObject(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x624D8, slot: 5, byte_offset: 40, target_rva: 0x4A150, target_id: Some("?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::GetSummaryInfoQueueMessageID(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62508, slot: 0, byte_offset: 0, target_rva: 0x251D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62508, slot: 1, byte_offset: 8, target_rva: 0x24EE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62508, slot: 2, byte_offset: 16, target_rva: 0x25310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62508, slot: 3, byte_offset: 24, target_rva: 0x21410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62528, slot: 0, byte_offset: 0, target_rva: 0x251C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62528, slot: 1, byte_offset: 8, target_rva: 0x24ED0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62528, slot: 2, byte_offset: 16, target_rva: 0x25300, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62528, slot: 3, byte_offset: 24, target_rva: 0x10690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62528, slot: 4, byte_offset: 32, target_rva: 0x47A20, target_id: Some("?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDDA(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct IDXGIOutput *, struct IDXGISwapChainDWM1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62550, slot: 0, byte_offset: 0, target_rva: 0x251B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62550, slot: 1, byte_offset: 8, target_rva: 0x24EC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62550, slot: 2, byte_offset: 16, target_rva: 0x252F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62550, slot: 3, byte_offset: 24, target_rva: 0x3DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62550, slot: 4, byte_offset: 32, target_rva: 0x471F0, target_id: Some("?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateDecodeSwapChainForCompositionSurfaceHandle(struct IUnknown *, void *, struct DXGI_DECODE_SWAP_CHAIN_DESC *, struct IDXGIResource *, struct IDXGIOutput *, struct IDXGIDecodeSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62578, slot: 0, byte_offset: 0, target_rva: 0x251A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62578, slot: 1, byte_offset: 8, target_rva: 0x24EB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62578, slot: 2, byte_offset: 16, target_rva: 0x252E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62578, slot: 3, byte_offset: 24, target_rva: 0x56230, target_id: Some("?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_POOL_DESC@@PEAPEAUIDXGISwapPool@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapPoolInternal(struct IUnknown *, struct DXGI_SWAP_POOL_DESC const *, struct IDXGISwapPool * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62578, slot: 4, byte_offset: 32, target_rva: 0x54E80, target_id: Some("?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::RegisterStereoStatusWinRTDisplayPropertiesCB(void *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62578, slot: 5, byte_offset: 40, target_rva: 0x55360, target_id: Some("?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatusWinRTDisplayPropertiesCB(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 0, byte_offset: 0, target_rva: 0xA6E0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 1, byte_offset: 8, target_rva: 0x24E10, target_id: Some("?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 2, byte_offset: 16, target_rva: 0xA4F0, target_id: Some("?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 3, byte_offset: 24, target_rva: 0x4B3C0, target_id: Some("?SetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 4, byte_offset: 32, target_rva: 0x4B720, target_id: Some("?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 5, byte_offset: 40, target_rva: 0x4A090, target_id: Some("?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 6, byte_offset: 48, target_rva: 0x250F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 7, byte_offset: 56, target_rva: 0x11C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 8, byte_offset: 64, target_rva: 0x10470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 9, byte_offset: 72, target_rva: 0x4A160, target_id: Some("?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetWindowAssociation(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 10, byte_offset: 80, target_rva: 0x478A0, target_id: Some("?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChain(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC *, struct IDXGISwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 11, byte_offset: 88, target_rva: 0x3FC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 12, byte_offset: 96, target_rva: 0x121A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 13, byte_offset: 104, target_rva: 0x11D70, target_id: Some("?IsCurrent@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsCurrent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 14, byte_offset: 112, target_rva: 0x11D20, target_id: Some("?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsWindowedStereoEnabled(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 15, byte_offset: 120, target_rva: 0x47CD0, target_id: Some("?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForHwnd(struct IUnknown *, struct HWND__*, struct DXGI_SWAP_CHAIN_DESC1const *, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 16, byte_offset: 128, target_rva: 0x47B40, target_id: Some("?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForCoreWindow(struct IUnknown *, struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 17, byte_offset: 136, target_rva: 0x4A0B0, target_id: Some("?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetSharedResourceAdapterLuid(void *, struct _LUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 18, byte_offset: 144, target_rva: 0x54EF0, target_id: Some("?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterStereoStatusWindow(struct HWND__*, unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 19, byte_offset: 152, target_rva: 0x3C00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 20, byte_offset: 160, target_rva: 0x55300, target_id: Some("?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatus(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 21, byte_offset: 168, target_rva: 0x54DC0, target_id: Some("?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterOcclusionStatusWindow(struct HWND__*, unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 22, byte_offset: 176, target_rva: 0x21360, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 23, byte_offset: 184, target_rva: 0x21180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 24, byte_offset: 192, target_rva: 0x3C90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 25, byte_offset: 200, target_rva: 0x25060, target_id: Some("?GetCreationFlags@CDXGIFactory@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGIFactory::GetCreationFlags(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 26, byte_offset: 208, target_rva: 0x48DA0, target_id: Some("?EnumAdapterByLuid@CDXGIFactory@@UEAAJU_LUID@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumAdapterByLuid(struct _LUID, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 27, byte_offset: 216, target_rva: 0x48EF0, target_id: Some("?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumWarpAdapter(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 28, byte_offset: 224, target_rva: 0x470F0, target_id: Some("?CheckFeatureSupport@CDXGIFactory@@UEAAJW4DXGI_FEATURE@@PEAXI@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CheckFeatureSupport(enum DXGI_FEATURE, void *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x625A8, slot: 29, byte_offset: 232, target_rva: 0xA6A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AB8, slot: 0, byte_offset: 0, target_rva: 0x252B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AB8, slot: 1, byte_offset: 8, target_rva: 0x24FD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AB8, slot: 2, byte_offset: 16, target_rva: 0x253F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AB8, slot: 3, byte_offset: 24, target_rva: 0x507E0, target_id: Some("?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 0, byte_offset: 0, target_rva: 0x252A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 1, byte_offset: 8, target_rva: 0x24FC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 2, byte_offset: 16, target_rva: 0x253E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 3, byte_offset: 24, target_rva: 0x50C70, target_id: Some("?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 4, byte_offset: 32, target_rva: 0x52AA0, target_id: Some("?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 5, byte_offset: 40, target_rva: 0x52D20, target_id: Some("?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetTargetRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 6, byte_offset: 48, target_rva: 0x52850, target_id: Some("?SetDestSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetDestSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 7, byte_offset: 56, target_rva: 0x504F0, target_id: Some("?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 8, byte_offset: 64, target_rva: 0x50710, target_id: Some("?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetTargetRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 9, byte_offset: 72, target_rva: 0x4FAC0, target_id: Some("?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDestSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 10, byte_offset: 80, target_rva: 0x525E0, target_id: Some("?SetColorSpace@CDXGISwapChain@@UEAAJW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace(enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62AD8, slot: 11, byte_offset: 88, target_rva: 0x4F720, target_id: Some("?GetColorSpace@CDXGISwapChain@@UEAA?AW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@XZ"), target_name: Some("public: virtual enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS __cdecl CDXGISwapChain::GetColorSpace(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62B38, slot: 0, byte_offset: 0, target_rva: 0x25290, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B38, slot: 1, byte_offset: 8, target_rva: 0x24FB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B38, slot: 2, byte_offset: 16, target_rva: 0x253D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B38, slot: 3, byte_offset: 24, target_rva: 0x1D40, target_id: Some("?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::AcquireBuffer(struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62B38, slot: 4, byte_offset: 32, target_rva: 0x13D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B38, slot: 5, byte_offset: 40, target_rva: 0x4FA00, target_id: Some("?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62B68, slot: 0, byte_offset: 0, target_rva: 0x25280, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B68, slot: 1, byte_offset: 8, target_rva: 0x24FA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B68, slot: 2, byte_offset: 16, target_rva: 0x253C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B68, slot: 3, byte_offset: 24, target_rva: 0x1D10, target_id: Some("?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsMedia(struct DXGI_FRAME_STATISTICS_MEDIA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62B68, slot: 4, byte_offset: 32, target_rva: 0x52A40, target_id: Some("?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPresentDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62B68, slot: 5, byte_offset: 40, target_rva: 0x25020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 0, byte_offset: 0, target_rva: 0x25270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 1, byte_offset: 8, target_rva: 0x24F90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 2, byte_offset: 16, target_rva: 0x253B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 3, byte_offset: 24, target_rva: 0x25440, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 4, byte_offset: 32, target_rva: 0x25470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 5, byte_offset: 40, target_rva: 0x25140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 6, byte_offset: 48, target_rva: 0x25120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 7, byte_offset: 56, target_rva: 0x250B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 8, byte_offset: 64, target_rva: 0x25040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 9, byte_offset: 72, target_rva: 0x523C0, target_id: Some("?SetAlphaMode@CDXGISwapChain@@UEAAXW4DXGI_ALPHA_MODE@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::SetAlphaMode(enum DXGI_ALPHA_MODE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62B98, slot: 10, byte_offset: 80, target_rva: 0x4FBC0, target_id: Some("?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsPartner(struct DXGI_FRAME_STATISTICS_PARTNER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62BF0, slot: 0, byte_offset: 0, target_rva: 0x25260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BF0, slot: 1, byte_offset: 8, target_rva: 0x24F80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BF0, slot: 2, byte_offset: 16, target_rva: 0x253A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BF0, slot: 3, byte_offset: 24, target_rva: 0x25430, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BF0, slot: 4, byte_offset: 32, target_rva: 0x25460, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BF0, slot: 5, byte_offset: 40, target_rva: 0x25130, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BF0, slot: 6, byte_offset: 48, target_rva: 0x25110, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62BF0, slot: 7, byte_offset: 56, target_rva: 0x250A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 0, byte_offset: 0, target_rva: 0x25250, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 1, byte_offset: 8, target_rva: 0x24F70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 2, byte_offset: 16, target_rva: 0x25390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 3, byte_offset: 24, target_rva: 0x25420, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 4, byte_offset: 32, target_rva: 0x25450, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 5, byte_offset: 40, target_rva: 0x25540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 6, byte_offset: 48, target_rva: 0x25100, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 7, byte_offset: 56, target_rva: 0x25090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 8, byte_offset: 64, target_rva: 0x25160, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 9, byte_offset: 72, target_rva: 0x25030, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 10, byte_offset: 80, target_rva: 0x25070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 11, byte_offset: 88, target_rva: 0x25400, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 12, byte_offset: 96, target_rva: 0x25410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 13, byte_offset: 104, target_rva: 0x25050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 14, byte_offset: 112, target_rva: 0x250C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 15, byte_offset: 120, target_rva: 0x250E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 16, byte_offset: 128, target_rva: 0x13570, target_id: Some("?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentDWM(unsigned int, unsigned int, unsigned int, struct tagRECT const *, unsigned int, struct DXGI_SCROLL_RECT const *, struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 17, byte_offset: 136, target_rva: 0x1AC0, target_id: Some("?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetLogicalSurfaceHandle(uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 18, byte_offset: 144, target_rva: 0x1B60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 19, byte_offset: 152, target_rva: 0x4F790, target_id: Some("?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 20, byte_offset: 160, target_rva: 0x13910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 21, byte_offset: 168, target_rva: 0x13BA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 22, byte_offset: 176, target_rva: 0x4D030, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 23, byte_offset: 184, target_rva: 0x21B80, target_id: Some("?PresentMultiplaneOverlay@CDXGISwapChain@@UEAAJIIIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentMultiplaneOverlay(unsigned int, unsigned int, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 24, byte_offset: 192, target_rva: 0x1C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 25, byte_offset: 200, target_rva: 0x254B0, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 26, byte_offset: 208, target_rva: 0x52920, target_id: Some("?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 27, byte_offset: 216, target_rva: 0x13D20, target_id: Some("?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 28, byte_offset: 224, target_rva: 0x52A20, target_id: Some("?SetLatencyHint@CDXGISwapChain@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62C30, slot: 29, byte_offset: 232, target_rva: 0x53550, target_id: Some("?SwapBuffers@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D20, slot: 0, byte_offset: 0, target_rva: 0x25240, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D20, slot: 1, byte_offset: 8, target_rva: 0x24F60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D20, slot: 2, byte_offset: 16, target_rva: 0x25380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D20, slot: 3, byte_offset: 24, target_rva: 0x255E0, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D20, slot: 4, byte_offset: 32, target_rva: 0x1DCD0, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D20, slot: 5, byte_offset: 40, target_rva: 0x19C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D20, slot: 6, byte_offset: 48, target_rva: 0x33AA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D20, slot: 7, byte_offset: 56, target_rva: 0x5BA40, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D20, slot: 8, byte_offset: 64, target_rva: 0x53860, target_id: Some("?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 0, byte_offset: 0, target_rva: 0x1DE80, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChain>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 1, byte_offset: 8, target_rva: 0x1DFD0, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 2, byte_offset: 16, target_rva: 0x1DEA0, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 3, byte_offset: 24, target_rva: 0x4B3E0, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 4, byte_offset: 32, target_rva: 0x33A70, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 5, byte_offset: 40, target_rva: 0x4A0A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 6, byte_offset: 48, target_rva: 0x50260, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 7, byte_offset: 56, target_rva: 0x5CCD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 8, byte_offset: 64, target_rva: 0x11A0, target_id: Some("?Present@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::Present(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 9, byte_offset: 72, target_rva: 0x13060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 10, byte_offset: 80, target_rva: 0x194F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 11, byte_offset: 88, target_rva: 0x19790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 12, byte_offset: 96, target_rva: 0x131E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 13, byte_offset: 104, target_rva: 0x19880, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 14, byte_offset: 112, target_rva: 0x51CA0, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 15, byte_offset: 120, target_rva: 0x21760, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 16, byte_offset: 128, target_rva: 0x4FBA0, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 17, byte_offset: 136, target_rva: 0x13350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 18, byte_offset: 144, target_rva: 0x15E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 19, byte_offset: 152, target_rva: 0x4FBF0, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 20, byte_offset: 160, target_rva: 0x4FCF0, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 21, byte_offset: 168, target_rva: 0x4F8F0, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 22, byte_offset: 176, target_rva: 0x13400, target_id: Some("?Present1@?QIDXGISwapChain3@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain3]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 23, byte_offset: 184, target_rva: 0x50A90, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 24, byte_offset: 192, target_rva: 0x1130, target_id: Some("?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 25, byte_offset: 200, target_rva: 0x523E0, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 26, byte_offset: 208, target_rva: 0x4F5C0, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 27, byte_offset: 216, target_rva: 0x16D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 28, byte_offset: 224, target_rva: 0x50400, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 29, byte_offset: 232, target_rva: 0x52BA0, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 30, byte_offset: 240, target_rva: 0x505C0, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 31, byte_offset: 248, target_rva: 0x17C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 32, byte_offset: 256, target_rva: 0x4FF20, target_id: Some("?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMaximumFrameLatency(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 33, byte_offset: 264, target_rva: 0x18A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 34, byte_offset: 272, target_rva: 0x1980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 35, byte_offset: 280, target_rva: 0x4FDE0, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 36, byte_offset: 288, target_rva: 0x4F980, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 37, byte_offset: 296, target_rva: 0x4CF50, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 38, byte_offset: 304, target_rva: 0x52590, target_id: Some("?SetColorSpace1@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace1(enum DXGI_COLOR_SPACE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 39, byte_offset: 312, target_rva: 0x51960, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 40, byte_offset: 320, target_rva: 0x4D250, target_id: Some("?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH11@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupportInternal(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 41, byte_offset: 328, target_rva: 0x21D80, target_id: Some("?PresentMultiplaneOverlayInternal@CDXGISwapChain@@UEAAJIIIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentMultiplaneOverlayInternal(unsigned int, unsigned int, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 42, byte_offset: 336, target_rva: 0x1DE40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 43, byte_offset: 344, target_rva: 0x254C0, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChain>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x62D68, slot: 44, byte_offset: 352, target_rva: 0x9DF0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChain>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63158, slot: 0, byte_offset: 0, target_rva: 0x373C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63160, slot: 0, byte_offset: 0, target_rva: 0x4B040, target_id: Some("?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63160, slot: 1, byte_offset: 8, target_rva: 0x24F40, target_id: Some("?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63160, slot: 2, byte_offset: 16, target_rva: 0x21940, target_id: Some("?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63178, slot: 0, byte_offset: 0, target_rva: 0x22B60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63178, slot: 1, byte_offset: 8, target_rva: 0x238D0, target_id: Some("?what@exception@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63188, slot: 0, byte_offset: 0, target_rva: 0x22B30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63188, slot: 1, byte_offset: 8, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63188, slot: 2, byte_offset: 16, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63188, slot: 3, byte_offset: 24, target_rva: 0x22EA0, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63188, slot: 4, byte_offset: 32, target_rva: 0x22EC0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63188, slot: 5, byte_offset: 40, target_rva: 0x22EE0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631B8, slot: 0, byte_offset: 0, target_rva: 0x22B30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x631B8, slot: 1, byte_offset: 8, target_rva: 0x23120, target_id: Some("?name@_Generic_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_Generic_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631B8, slot: 2, byte_offset: 16, target_rva: 0x22FF0, target_id: Some("?message@_Generic_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_Generic_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631B8, slot: 3, byte_offset: 24, target_rva: 0x22EA0, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631B8, slot: 4, byte_offset: 32, target_rva: 0x22EC0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x631B8, slot: 5, byte_offset: 40, target_rva: 0x22EE0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63200, slot: 0, byte_offset: 0, target_rva: 0x22B30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63200, slot: 1, byte_offset: 8, target_rva: 0x23130, target_id: Some("?name@_Iostream_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_Iostream_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63200, slot: 2, byte_offset: 16, target_rva: 0x23060, target_id: Some("?message@_Iostream_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_Iostream_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63200, slot: 3, byte_offset: 24, target_rva: 0x22EA0, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63200, slot: 4, byte_offset: 32, target_rva: 0x22EC0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63200, slot: 5, byte_offset: 40, target_rva: 0x22EE0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63258, slot: 0, byte_offset: 0, target_rva: 0x22B30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x63258, slot: 1, byte_offset: 8, target_rva: 0x23140, target_id: Some("?name@_System_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_System_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63258, slot: 2, byte_offset: 16, target_rva: 0x230B0, target_id: Some("?message@_System_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_System_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63258, slot: 3, byte_offset: 24, target_rva: 0x22E50, target_id: Some("?default_error_condition@_System_error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::_System_error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63258, slot: 4, byte_offset: 32, target_rva: 0x22EC0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x63258, slot: 5, byte_offset: 40, target_rva: 0x22EE0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x645A0, slot: 0, byte_offset: 0, target_rva: 0x23870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DA0, slot: 0, byte_offset: 0, target_rva: 0x3C990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DA0, slot: 1, byte_offset: 8, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DA0, slot: 2, byte_offset: 16, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DA0, slot: 3, byte_offset: 24, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DA0, slot: 4, byte_offset: 32, target_rva: 0x24E50, target_id: Some("?Rotation@CSourceBits@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBits::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DC8, slot: 0, byte_offset: 0, target_rva: 0xF570, target_id: Some("?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@EEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z"), target_name: Some("private: virtual long __cdecl CDXGKernelEnumeration::DisplayConfigGetDeviceInfo(struct DISPLAYCONFIG_DEVICE_INFO_HEADER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DC8, slot: 1, byte_offset: 8, target_rva: 0xF580, target_id: Some("?D3DKMTEscape@CDXGKernelEnumeration@@EEAAJPEBU_D3DKMT_ESCAPE@@@Z"), target_name: Some("private: virtual long __cdecl CDXGKernelEnumeration::D3DKMTEscape(struct _D3DKMT_ESCAPE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DD8, slot: 0, byte_offset: 0, target_rva: 0x43240, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DD8, slot: 1, byte_offset: 8, target_rva: 0x238D0, target_id: Some("?what@exception@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 0, byte_offset: 0, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 1, byte_offset: 8, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 2, byte_offset: 16, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 3, byte_offset: 24, target_rva: 0x5AC60, target_id: Some("?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 4, byte_offset: 32, target_rva: 0x254C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 5, byte_offset: 40, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 6, byte_offset: 48, target_rva: 0x59160, target_id: Some("?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, struct IDXGISwapBufferInternal *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 7, byte_offset: 56, target_rva: 0x587E0, target_id: Some("?Blt@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBUtagRECT@@1I01PEBUSUBRESOURCE_BLT_MAP@@_KII@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Blt(struct IDXGIResource *, struct tagRECT const *, struct tagRECT const *, unsigned int, struct IDXGIResource *, struct tagRECT const *, struct SUBRESOURCE_BLT_MAP const *, uint64_t, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 8, byte_offset: 64, target_rva: 0x5B870, target_id: Some("?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::SetDisplayMode(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 9, byte_offset: 72, target_rva: 0x498F0, target_id: Some("?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 10, byte_offset: 80, target_rva: 0x5AB90, target_id: Some("?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource(void *, int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 11, byte_offset: 88, target_rva: 0x5A9D0, target_id: Some("?IsValidScanoutFormat@CD3D12Device@@UEAAJW4DXGI_FORMAT@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::IsValidScanoutFormat(enum DXGI_FORMAT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 12, byte_offset: 96, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 13, byte_offset: 104, target_rva: 0x498A0, target_id: Some("?GetContentProtection@CD3D12Device@@UEAA?AUDXGI_INTERNAL_CONTENT_PROTECTION@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_CONTENT_PROTECTION __cdecl CD3D12Device::GetContentProtection(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 14, byte_offset: 112, target_rva: 0x59B80, target_id: Some("?CreateTrackedFence@CD3D12Device@@UEAAJ_KPEBU_SECURITY_ATTRIBUTES@@KIPEAPEAUDXGI_INTERNAL_TRACKED_FENCE@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateTrackedFence(uint64_t, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned int, struct DXGI_INTERNAL_TRACKED_FENCE * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 15, byte_offset: 120, target_rva: 0x5BAD0, target_id: Some("?WaitTrackedFence@CD3D12Device@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@_KI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::WaitTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *, uint64_t, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 16, byte_offset: 128, target_rva: 0x59C30, target_id: Some("?DestroyTrackedFence@CD3D12Device@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::DestroyTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 17, byte_offset: 136, target_rva: 0x5A0E0, target_id: Some("?Flush@CD3D12Device@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12Device::Flush(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 18, byte_offset: 144, target_rva: 0x586B0, target_id: Some("?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 19, byte_offset: 152, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 20, byte_offset: 160, target_rva: 0x5A160, target_id: Some("?GetCaps@CD3D12Device@@UEAA?AUDXGI_INTERNAL_DEVICE_CAPS@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_DEVICE_CAPS __cdecl CD3D12Device::GetCaps(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 21, byte_offset: 168, target_rva: 0x5A1D0, target_id: Some("?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 22, byte_offset: 176, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 23, byte_offset: 184, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 24, byte_offset: 192, target_rva: 0x47080, target_id: Some("?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 25, byte_offset: 200, target_rva: 0x5A360, target_id: Some("?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 26, byte_offset: 208, target_rva: 0x5A3A0, target_id: Some("?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 27, byte_offset: 216, target_rva: 0x254C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 28, byte_offset: 224, target_rva: 0x59C80, target_id: Some("?EnsureChildDevice@CD3D12Device@@UEAAJPEAUIDXGIAdapter@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::EnsureChildDevice(struct IDXGIAdapter *, enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 29, byte_offset: 232, target_rva: 0x25650, target_id: Some("?GetChildDevice@CD3D12Device@@UEAAPEAUIDXGIDeviceInternal3@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual struct IDXGIDeviceInternal3* __cdecl CD3D12Device::GetChildDevice(enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 30, byte_offset: 240, target_rva: 0x49AF0, target_id: Some("?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 31, byte_offset: 248, target_rva: 0x49B60, target_id: Some("?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 32, byte_offset: 256, target_rva: 0x25000, target_id: Some("?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 33, byte_offset: 264, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 34, byte_offset: 272, target_rva: 0x5AAB0, target_id: Some("?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 35, byte_offset: 280, target_rva: 0x25700, target_id: Some("?SetPresentPreWaitAndPostSignal@CD3D12Device@@UEAAXI_K0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetPresentPreWaitAndPostSignal(unsigned int, uint64_t, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 36, byte_offset: 288, target_rva: 0x47110, target_id: Some("?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 37, byte_offset: 296, target_rva: 0x4B230, target_id: Some("?RemoveDevice@CD3D12Device@@UEAAXJ@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::RemoveDevice(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 38, byte_offset: 304, target_rva: 0x4B370, target_id: Some("?SetMarkerIfRenderInstrumentationEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetMarkerIfRenderInstrumentationEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 39, byte_offset: 312, target_rva: 0x4A570, target_id: Some("?LogDroppedAPICallIfEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::LogDroppedAPICallIfEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 40, byte_offset: 320, target_rva: 0x485E0, target_id: Some("?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 41, byte_offset: 328, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 42, byte_offset: 336, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 43, byte_offset: 344, target_rva: 0x24FE0, target_id: Some("?CheckCompositionColorSpaceSupport@CD3D12Device@@UEAAXW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@01PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckCompositionColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 44, byte_offset: 352, target_rva: 0x24FF0, target_id: Some("?CheckMultiPlaneOverlayColorSpaceSupport@CD3D12Device@@UEAAXIW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckMultiPlaneOverlayColorSpaceSupport(unsigned int, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 45, byte_offset: 360, target_rva: 0x4A4D0, target_id: Some("?IsXBOX@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::IsXBOX(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 46, byte_offset: 368, target_rva: 0x250D0, target_id: Some("?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 47, byte_offset: 376, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x64DE8, slot: 48, byte_offset: 384, target_rva: 0x4B360, target_id: Some("?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AB78, slot: 0, byte_offset: 0, target_rva: 0x51030, target_id: Some("?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPublicUseCountWatcher::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AB78, slot: 1, byte_offset: 8, target_rva: 0x1DC50, target_id: Some("?AddRef@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AB78, slot: 2, byte_offset: 16, target_rva: 0x1DBC0, target_id: Some("?Release@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AB78, slot: 3, byte_offset: 24, target_rva: 0x1DB70, target_id: Some("?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AB78, slot: 4, byte_offset: 32, target_rva: 0x1DB20, target_id: Some("?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AB78, slot: 5, byte_offset: 40, target_rva: 0x537E0, target_id: Some("?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCBreakCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AB78, slot: 6, byte_offset: 48, target_rva: 0x53820, target_id: Some("?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCEstablishCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AB78, slot: 7, byte_offset: 56, target_rva: 0x9DF0, target_id: Some("?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AB78, slot: 8, byte_offset: 64, target_rva: 0x53890, target_id: Some("?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPublicUseCountWatcher::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AE98, slot: 0, byte_offset: 0, target_rva: 0x10190, target_id: Some("?TakeLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6AE98, slot: 1, byte_offset: 8, target_rva: 0x101B0, target_id: Some("?ReleaseLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8C0, slot: 0, byte_offset: 0, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8C0, slot: 1, byte_offset: 8, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8D0, slot: 0, byte_offset: 0, target_rva: 0x368F0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8D0, slot: 1, byte_offset: 8, target_rva: 0x368B0, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 0, byte_offset: 0, target_rva: 0x41270, target_id: Some("?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 1, byte_offset: 8, target_rva: 0x24E10, target_id: Some("?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 2, byte_offset: 16, target_rva: 0x41290, target_id: Some("?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 3, byte_offset: 24, target_rva: 0x41960, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 4, byte_offset: 32, target_rva: 0x41C60, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 5, byte_offset: 40, target_rva: 0x5CD30, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class CComMultiThreadModelDxgi, struct IDXGIOutputDuplication>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 6, byte_offset: 48, target_rva: 0x35990, target_id: Some("?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 7, byte_offset: 56, target_rva: 0x24D80, target_id: Some("?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIOutputDuplication::GetDesc(struct DXGI_OUTDUPL_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 8, byte_offset: 64, target_rva: 0x34960, target_id: Some("?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::AcquireNextFrame(unsigned int, struct DXGI_OUTDUPL_FRAME_INFO *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 9, byte_offset: 72, target_rva: 0x35540, target_id: Some("?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFrameDirtyRects(unsigned int, struct tagRECT *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 10, byte_offset: 80, target_rva: 0x35740, target_id: Some("?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFrameMoveRects(unsigned int, struct DXGI_OUTDUPL_MOVE_RECT *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 11, byte_offset: 88, target_rva: 0x35790, target_id: Some("?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFramePointerShape(unsigned int, void *, unsigned int *, struct DXGI_OUTDUPL_POINTER_SHAPE_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 12, byte_offset: 96, target_rva: 0x36390, target_id: Some("?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::MapDesktopSurface(struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 13, byte_offset: 104, target_rva: 0x36930, target_id: Some("?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::UnMapDesktopSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 14, byte_offset: 112, target_rva: 0x36580, target_id: Some("?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::ReleaseFrame(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B8E0, slot: 15, byte_offset: 120, target_rva: 0x3C950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B960, slot: 0, byte_offset: 0, target_rva: 0x3C9C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B960, slot: 1, byte_offset: 8, target_rva: 0x24E30, target_id: Some("?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::Map(unsigned int, struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B960, slot: 2, byte_offset: 16, target_rva: 0x9DF0, target_id: Some("?Unmap@CSourceBitsDIBSection@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B960, slot: 3, byte_offset: 24, target_rva: 0x24E20, target_id: Some("?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B960, slot: 4, byte_offset: 32, target_rva: 0x24E50, target_id: Some("?Rotation@CSourceBits@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBits::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B988, slot: 0, byte_offset: 0, target_rva: 0x3CA30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B988, slot: 1, byte_offset: 8, target_rva: 0x41010, target_id: Some("?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::Map(unsigned int, struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B988, slot: 2, byte_offset: 16, target_rva: 0x41E00, target_id: Some("?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B988, slot: 3, byte_offset: 24, target_rva: 0x3F430, target_id: Some("?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B988, slot: 4, byte_offset: 32, target_rva: 0x24E60, target_id: Some("?Rotation@CSourceBitsExistingDXGISurface@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBitsExistingDXGISurface::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9B0, slot: 0, byte_offset: 0, target_rva: 0x3CBB0, target_id: Some("?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<4>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9B8, slot: 0, byte_offset: 0, target_rva: 0x3CB20, target_id: Some("?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<3>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C0, slot: 0, byte_offset: 0, target_rva: 0x3CA90, target_id: Some("?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<2>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9C8, slot: 0, byte_offset: 0, target_rva: 0x3CA70, target_id: Some("?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<1>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9D0, slot: 0, byte_offset: 0, target_rva: 0x3CC30, target_id: Some("?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<0>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9D0, slot: 1, byte_offset: 8, target_rva: 0x38120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9D0, slot: 2, byte_offset: 16, target_rva: 0x380C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9D0, slot: 3, byte_offset: 24, target_rva: 0x380D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9D0, slot: 4, byte_offset: 32, target_rva: 0x380E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6B9D0, slot: 5, byte_offset: 40, target_rva: 0x38100, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA00, slot: 0, byte_offset: 0, target_rva: 0x25230, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA00, slot: 1, byte_offset: 8, target_rva: 0x24F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA00, slot: 2, byte_offset: 16, target_rva: 0x25370, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA00, slot: 3, byte_offset: 24, target_rva: 0x255E0, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA00, slot: 4, byte_offset: 32, target_rva: 0x4B820, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA00, slot: 5, byte_offset: 40, target_rva: 0x19C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA00, slot: 6, byte_offset: 48, target_rva: 0x33AA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA00, slot: 7, byte_offset: 56, target_rva: 0x5BA40, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA00, slot: 8, byte_offset: 64, target_rva: 0x5D520, target_id: Some("?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 0, byte_offset: 0, target_rva: 0x4B060, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 1, byte_offset: 8, target_rva: 0x46E20, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 2, byte_offset: 16, target_rva: 0x4B0A0, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 3, byte_offset: 24, target_rva: 0x57260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 4, byte_offset: 32, target_rva: 0x4B6F0, target_id: Some("?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIUseCountedObjectImpl<struct ILockOwner, struct IDXGIIndirectSwapChain>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 5, byte_offset: 40, target_rva: 0x49F80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 6, byte_offset: 48, target_rva: 0x5CCD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 7, byte_offset: 56, target_rva: 0x22950, target_id: Some("?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::AcquireBuffer(unsigned int *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 8, byte_offset: 64, target_rva: 0x22A30, target_id: Some("?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseBuffer(unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 9, byte_offset: 72, target_rva: 0x5D2C0, target_id: Some("?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseAndAcquireBuffer(unsigned int, void *, unsigned int *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 10, byte_offset: 80, target_rva: 0x5CBE0, target_id: Some("?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::GetMetaData(unsigned int, void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 11, byte_offset: 88, target_rva: 0x5CBC0, target_id: Some("?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::GetGlobalMetaData(unsigned int, void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 12, byte_offset: 96, target_rva: 0x5D450, target_id: Some("?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::SetGlobalMetaData(unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 13, byte_offset: 104, target_rva: 0x5CCD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 14, byte_offset: 112, target_rva: 0x46DA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 15, byte_offset: 120, target_rva: 0x254C0, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BA48, slot: 16, byte_offset: 128, target_rva: 0x9DF0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 0, byte_offset: 0, target_rva: 0x4B080, target_id: Some("?QueryInterface@?$TComObject@VCD3D12Device@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl TComObject<class CD3D12Device>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 1, byte_offset: 8, target_rva: 0x24E10, target_id: Some("?AddRef@?$TComObject@VCD3D12Device@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl TComObject<class CD3D12Device>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 2, byte_offset: 16, target_rva: 0x4B1D0, target_id: Some("?Release@?$TComObject@VCD3D12Device@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl TComObject<class CD3D12Device>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 3, byte_offset: 24, target_rva: 0x5AC60, target_id: Some("?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 4, byte_offset: 32, target_rva: 0x254C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 5, byte_offset: 40, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 6, byte_offset: 48, target_rva: 0x59160, target_id: Some("?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, struct IDXGISwapBufferInternal *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 7, byte_offset: 56, target_rva: 0x587E0, target_id: Some("?Blt@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBUtagRECT@@1I01PEBUSUBRESOURCE_BLT_MAP@@_KII@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Blt(struct IDXGIResource *, struct tagRECT const *, struct tagRECT const *, unsigned int, struct IDXGIResource *, struct tagRECT const *, struct SUBRESOURCE_BLT_MAP const *, uint64_t, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 8, byte_offset: 64, target_rva: 0x5B870, target_id: Some("?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::SetDisplayMode(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 9, byte_offset: 72, target_rva: 0x498F0, target_id: Some("?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 10, byte_offset: 80, target_rva: 0x5AB90, target_id: Some("?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource(void *, int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 11, byte_offset: 88, target_rva: 0x5A9D0, target_id: Some("?IsValidScanoutFormat@CD3D12Device@@UEAAJW4DXGI_FORMAT@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::IsValidScanoutFormat(enum DXGI_FORMAT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 12, byte_offset: 96, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 13, byte_offset: 104, target_rva: 0x498A0, target_id: Some("?GetContentProtection@CD3D12Device@@UEAA?AUDXGI_INTERNAL_CONTENT_PROTECTION@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_CONTENT_PROTECTION __cdecl CD3D12Device::GetContentProtection(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 14, byte_offset: 112, target_rva: 0x59B80, target_id: Some("?CreateTrackedFence@CD3D12Device@@UEAAJ_KPEBU_SECURITY_ATTRIBUTES@@KIPEAPEAUDXGI_INTERNAL_TRACKED_FENCE@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateTrackedFence(uint64_t, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned int, struct DXGI_INTERNAL_TRACKED_FENCE * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 15, byte_offset: 120, target_rva: 0x5BAD0, target_id: Some("?WaitTrackedFence@CD3D12Device@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@_KI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::WaitTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *, uint64_t, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 16, byte_offset: 128, target_rva: 0x59C30, target_id: Some("?DestroyTrackedFence@CD3D12Device@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::DestroyTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 17, byte_offset: 136, target_rva: 0x5A0E0, target_id: Some("?Flush@CD3D12Device@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12Device::Flush(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 18, byte_offset: 144, target_rva: 0x586B0, target_id: Some("?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 19, byte_offset: 152, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 20, byte_offset: 160, target_rva: 0x5A160, target_id: Some("?GetCaps@CD3D12Device@@UEAA?AUDXGI_INTERNAL_DEVICE_CAPS@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_DEVICE_CAPS __cdecl CD3D12Device::GetCaps(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 21, byte_offset: 168, target_rva: 0x5A1D0, target_id: Some("?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 22, byte_offset: 176, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 23, byte_offset: 184, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 24, byte_offset: 192, target_rva: 0x47080, target_id: Some("?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 25, byte_offset: 200, target_rva: 0x5A360, target_id: Some("?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 26, byte_offset: 208, target_rva: 0x5A3A0, target_id: Some("?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 27, byte_offset: 216, target_rva: 0x254C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 28, byte_offset: 224, target_rva: 0x59C80, target_id: Some("?EnsureChildDevice@CD3D12Device@@UEAAJPEAUIDXGIAdapter@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::EnsureChildDevice(struct IDXGIAdapter *, enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 29, byte_offset: 232, target_rva: 0x25650, target_id: Some("?GetChildDevice@CD3D12Device@@UEAAPEAUIDXGIDeviceInternal3@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual struct IDXGIDeviceInternal3* __cdecl CD3D12Device::GetChildDevice(enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 30, byte_offset: 240, target_rva: 0x49AF0, target_id: Some("?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 31, byte_offset: 248, target_rva: 0x49B60, target_id: Some("?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 32, byte_offset: 256, target_rva: 0x25000, target_id: Some("?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 33, byte_offset: 264, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 34, byte_offset: 272, target_rva: 0x5AAB0, target_id: Some("?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 35, byte_offset: 280, target_rva: 0x25700, target_id: Some("?SetPresentPreWaitAndPostSignal@CD3D12Device@@UEAAXI_K0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetPresentPreWaitAndPostSignal(unsigned int, uint64_t, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 36, byte_offset: 288, target_rva: 0x47110, target_id: Some("?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 37, byte_offset: 296, target_rva: 0x4B230, target_id: Some("?RemoveDevice@CD3D12Device@@UEAAXJ@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::RemoveDevice(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 38, byte_offset: 304, target_rva: 0x4B370, target_id: Some("?SetMarkerIfRenderInstrumentationEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetMarkerIfRenderInstrumentationEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 39, byte_offset: 312, target_rva: 0x4A570, target_id: Some("?LogDroppedAPICallIfEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::LogDroppedAPICallIfEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 40, byte_offset: 320, target_rva: 0x485E0, target_id: Some("?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 41, byte_offset: 328, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 42, byte_offset: 336, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 43, byte_offset: 344, target_rva: 0x24FE0, target_id: Some("?CheckCompositionColorSpaceSupport@CD3D12Device@@UEAAXW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@01PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckCompositionColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 44, byte_offset: 352, target_rva: 0x24FF0, target_id: Some("?CheckMultiPlaneOverlayColorSpaceSupport@CD3D12Device@@UEAAXIW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckMultiPlaneOverlayColorSpaceSupport(unsigned int, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 45, byte_offset: 360, target_rva: 0x4A4D0, target_id: Some("?IsXBOX@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::IsXBOX(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 46, byte_offset: 368, target_rva: 0x250D0, target_id: Some("?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 47, byte_offset: 376, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 48, byte_offset: 384, target_rva: 0x4B360, target_id: Some("?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BAD0, slot: 49, byte_offset: 392, target_rva: 0x46DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCA8, slot: 0, byte_offset: 0, target_rva: 0x25570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCA8, slot: 1, byte_offset: 8, target_rva: 0x254E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCA8, slot: 2, byte_offset: 16, target_rva: 0x255B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCA8, slot: 3, byte_offset: 24, target_rva: 0x254C0, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapPool>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCA8, slot: 4, byte_offset: 32, target_rva: 0x56610, target_id: Some("?GetResourceParent@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::GetResourceParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCA8, slot: 5, byte_offset: 40, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCD8, slot: 0, byte_offset: 0, target_rva: 0x25560, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCD8, slot: 1, byte_offset: 8, target_rva: 0x254D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCD8, slot: 2, byte_offset: 16, target_rva: 0x255A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCD8, slot: 3, byte_offset: 24, target_rva: 0x255C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCD8, slot: 4, byte_offset: 32, target_rva: 0x255D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCD8, slot: 5, byte_offset: 40, target_rva: 0x25540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCD8, slot: 6, byte_offset: 48, target_rva: 0x25530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCD8, slot: 7, byte_offset: 56, target_rva: 0x25090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BCD8, slot: 8, byte_offset: 64, target_rva: 0x55C10, target_id: Some("?CopyFrontBuffer@CDXGISwapPool@@UEAAJPEAUIDXGIResource@@PEAUIDXGISwapBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::CopyFrontBuffer(struct IDXGIResource *, struct IDXGISwapBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD20, slot: 0, byte_offset: 0, target_rva: 0x25550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD20, slot: 1, byte_offset: 8, target_rva: 0x24F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD20, slot: 2, byte_offset: 16, target_rva: 0x25590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD20, slot: 3, byte_offset: 24, target_rva: 0x255E0, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD20, slot: 4, byte_offset: 32, target_rva: 0x57750, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD20, slot: 5, byte_offset: 40, target_rva: 0x19C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD20, slot: 6, byte_offset: 48, target_rva: 0x33AA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD20, slot: 7, byte_offset: 56, target_rva: 0x5BA40, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapPool>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD20, slot: 8, byte_offset: 64, target_rva: 0x57720, target_id: Some("?UCQueryInterface@CDXGISwapPool@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 0, byte_offset: 0, target_rva: 0x570C0, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapPool>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 1, byte_offset: 8, target_rva: 0x46E20, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 2, byte_offset: 16, target_rva: 0x57110, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapPool>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 3, byte_offset: 24, target_rva: 0x57260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 4, byte_offset: 32, target_rva: 0x57560, target_id: Some("?SetPrivateDataInterface@CDXGISwapPool@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 5, byte_offset: 40, target_rva: 0x4A0A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 6, byte_offset: 48, target_rva: 0x565B0, target_id: Some("?GetParent@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 7, byte_offset: 56, target_rva: 0x5CCD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 8, byte_offset: 64, target_rva: 0x55E00, target_id: Some("?CreateSwapBuffer@CDXGISwapPool@@UEAAJPEAXPEBUDXGI_SWAP_BUFFER_DESC@@PEAPEAUIDXGISwapBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::CreateSwapBuffer(void *, struct DXGI_SWAP_BUFFER_DESC const *, struct IDXGISwapBuffer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 9, byte_offset: 72, target_rva: 0x56670, target_id: Some("?Present@CDXGISwapPool@@UEAAJIPEBQEAUIDXGISwapBuffer@@I0PEBUtagPOINT@@0PEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::Present(unsigned int, struct IDXGISwapBuffer * const *, unsigned int, struct IDXGISwapBuffer * const *, struct tagPOINT const *, struct IDXGISwapBuffer * const *, struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 10, byte_offset: 80, target_rva: 0x57590, target_id: Some("?SyncPresent@CDXGISwapPool@@UEAAJIPEBQEAUIDXGISwapBuffer@@I0PEBUtagPOINT@@0PEBUtagRECT@@_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapPool::SyncPresent(unsigned int, struct IDXGISwapBuffer * const *, unsigned int, struct IDXGISwapBuffer * const *, struct tagPOINT const *, struct IDXGISwapBuffer * const *, struct tagRECT const *, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 11, byte_offset: 88, target_rva: 0x25510, target_id: Some("?GetDesc@CDXGISwapPool@@UEAAXPEAUDXGI_SWAP_POOL_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapPool::GetDesc(struct DXGI_SWAP_POOL_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 12, byte_offset: 96, target_rva: 0x55B50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 13, byte_offset: 104, target_rva: 0x254C0, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapPool>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BD68, slot: 14, byte_offset: 112, target_rva: 0x9DF0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapPool@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapPool>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BDE0, slot: 0, byte_offset: 0, target_rva: 0x25580, target_id: Some("?QueryInterface@CSwapBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CSwapBuffer::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BDE0, slot: 1, byte_offset: 8, target_rva: 0x254C0, target_id: Some("?AddRef@CSwapBuffer@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CSwapBuffer::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BDE0, slot: 2, byte_offset: 16, target_rva: 0x57240, target_id: Some("?Release@CSwapBuffer@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CSwapBuffer::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BDE0, slot: 3, byte_offset: 24, target_rva: 0x25520, target_id: Some("?GetDesc@CSwapBuffer@@UEAAXPEAUDXGI_SWAP_BUFFER_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSwapBuffer::GetDesc(struct DXGI_SWAP_BUFFER_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BDE0, slot: 4, byte_offset: 32, target_rva: 0x25500, target_id: Some("?GetCompositionSurface@CSwapBuffer@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CSwapBuffer::GetCompositionSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BDE0, slot: 5, byte_offset: 40, target_rva: 0x254F0, target_id: Some("?GetBindId@CSwapBuffer@@UEAA_KXZ"), target_name: Some("public: virtual uint64_t __cdecl CSwapBuffer::GetBindId(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 0, byte_offset: 0, target_rva: 0x256B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 1, byte_offset: 8, target_rva: 0x25640, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 2, byte_offset: 16, target_rva: 0x256F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 3, byte_offset: 24, target_rva: 0x25720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 4, byte_offset: 32, target_rva: 0x25730, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 5, byte_offset: 40, target_rva: 0x25690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 6, byte_offset: 48, target_rva: 0x25680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 7, byte_offset: 56, target_rva: 0x25660, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 8, byte_offset: 64, target_rva: 0x5A270, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 9, byte_offset: 72, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE10, slot: 10, byte_offset: 80, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 0, byte_offset: 0, target_rva: 0x256A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 1, byte_offset: 8, target_rva: 0x25630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 2, byte_offset: 16, target_rva: 0x256E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 3, byte_offset: 24, target_rva: 0x5B8E0, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 4, byte_offset: 32, target_rva: 0x5B9A0, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 5, byte_offset: 40, target_rva: 0x5A4C0, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 6, byte_offset: 48, target_rva: 0x5A430, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 7, byte_offset: 56, target_rva: 0x5A300, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 8, byte_offset: 64, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 9, byte_offset: 72, target_rva: 0x25670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 10, byte_offset: 80, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 11, byte_offset: 88, target_rva: 0x25670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 12, byte_offset: 96, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BE68, slot: 13, byte_offset: 104, target_rva: 0x590E0, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 0, byte_offset: 0, target_rva: 0x5B470, target_id: Some("?QueryInterface@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 1, byte_offset: 8, target_rva: 0x58710, target_id: Some("?AddRef@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 2, byte_offset: 16, target_rva: 0x5B510, target_id: Some("?Release@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 3, byte_offset: 24, target_rva: 0x25740, target_id: Some("?UCAddUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 4, byte_offset: 32, target_rva: 0x5BA90, target_id: Some("?UCReleaseUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 5, byte_offset: 40, target_rva: 0x9DF0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 6, byte_offset: 48, target_rva: 0x9DF0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 7, byte_offset: 56, target_rva: 0x5BA40, target_id: Some("?UCDestroy@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 8, byte_offset: 64, target_rva: 0x585E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 9, byte_offset: 72, target_rva: 0x254C0, target_id: Some("?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BED8, slot: 10, byte_offset: 80, target_rva: 0x9DF0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 0, byte_offset: 0, target_rva: 0x256B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 1, byte_offset: 8, target_rva: 0x25620, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 2, byte_offset: 16, target_rva: 0x256D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 3, byte_offset: 24, target_rva: 0x25720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 4, byte_offset: 32, target_rva: 0x25730, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 5, byte_offset: 40, target_rva: 0x25690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 6, byte_offset: 48, target_rva: 0x25680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 7, byte_offset: 56, target_rva: 0x25660, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 8, byte_offset: 64, target_rva: 0x5A270, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 9, byte_offset: 72, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6BFC0, slot: 10, byte_offset: 80, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 0, byte_offset: 0, target_rva: 0x256A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 1, byte_offset: 8, target_rva: 0x25610, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 2, byte_offset: 16, target_rva: 0x256C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 3, byte_offset: 24, target_rva: 0x5B8E0, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 4, byte_offset: 32, target_rva: 0x5B9A0, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 5, byte_offset: 40, target_rva: 0x5A4C0, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 6, byte_offset: 48, target_rva: 0x5A430, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 7, byte_offset: 56, target_rva: 0x5A300, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 8, byte_offset: 64, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 9, byte_offset: 72, target_rva: 0x25670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 10, byte_offset: 80, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 11, byte_offset: 88, target_rva: 0x25670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 12, byte_offset: 96, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C018, slot: 13, byte_offset: 104, target_rva: 0x590E0, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 0, byte_offset: 0, target_rva: 0x5B470, target_id: Some("?QueryInterface@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 1, byte_offset: 8, target_rva: 0x586D0, target_id: Some("?AddRef@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 2, byte_offset: 16, target_rva: 0x5B4D0, target_id: Some("?Release@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 3, byte_offset: 24, target_rva: 0x5BA00, target_id: Some("?UCAddUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 4, byte_offset: 32, target_rva: 0x5BA50, target_id: Some("?UCReleaseUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 5, byte_offset: 40, target_rva: 0x9DF0, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 6, byte_offset: 48, target_rva: 0x9DF0, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 7, byte_offset: 56, target_rva: 0x59BF0, target_id: Some("?UCDestroy@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 8, byte_offset: 64, target_rva: 0x585A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 9, byte_offset: 72, target_rva: 0x254C0, target_id: Some("?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C088, slot: 10, byte_offset: 80, target_rva: 0x9DF0, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 0, byte_offset: 0, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 1, byte_offset: 8, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 2, byte_offset: 16, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 3, byte_offset: 24, target_rva: 0x25720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 4, byte_offset: 32, target_rva: 0x25730, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 5, byte_offset: 40, target_rva: 0x25690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 6, byte_offset: 48, target_rva: 0x25680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 7, byte_offset: 56, target_rva: 0x25660, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 8, byte_offset: 64, target_rva: 0x5A270, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 9, byte_offset: 72, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C0E0, slot: 10, byte_offset: 80, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 0, byte_offset: 0, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 1, byte_offset: 8, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 2, byte_offset: 16, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 3, byte_offset: 24, target_rva: 0x5B8E0, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 4, byte_offset: 32, target_rva: 0x5B9A0, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 5, byte_offset: 40, target_rva: 0x5A4C0, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 6, byte_offset: 48, target_rva: 0x5A430, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 7, byte_offset: 56, target_rva: 0x5A300, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 8, byte_offset: 64, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 9, byte_offset: 72, target_rva: 0x25670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 10, byte_offset: 80, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 11, byte_offset: 88, target_rva: 0x25670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 12, byte_offset: 96, target_rva: 0x25170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C138, slot: 13, byte_offset: 104, target_rva: 0x590E0, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1A8, slot: 0, byte_offset: 0, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1A8, slot: 1, byte_offset: 8, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1A8, slot: 2, byte_offset: 16, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1A8, slot: 3, byte_offset: 24, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1A8, slot: 4, byte_offset: 32, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1A8, slot: 5, byte_offset: 40, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1A8, slot: 6, byte_offset: 48, target_rva: 0x9DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1A8, slot: 7, byte_offset: 56, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1E8, slot: 0, byte_offset: 0, target_rva: 0x5B490, target_id: Some("?QueryInterface@InterfaceAndModuleRef@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl InterfaceAndModuleRef::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1E8, slot: 1, byte_offset: 8, target_rva: 0x24F40, target_id: Some("?AddRef@InterfaceAndModuleRef@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl InterfaceAndModuleRef::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1E8, slot: 2, byte_offset: 16, target_rva: 0x5B610, target_id: Some("?Release@InterfaceAndModuleRef@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl InterfaceAndModuleRef::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C1E8, slot: 3, byte_offset: 24, target_rva: 0x58620, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C208, slot: 0, byte_offset: 0, target_rva: 0x5D200, target_id: Some("?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGILightweightDevice>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C208, slot: 1, byte_offset: 8, target_rva: 0x24E10, target_id: Some("?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C208, slot: 2, byte_offset: 16, target_rva: 0x5D220, target_id: Some("?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C208, slot: 3, byte_offset: 24, target_rva: 0x41960, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C208, slot: 4, byte_offset: 32, target_rva: 0x41C60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C208, slot: 5, byte_offset: 40, target_rva: 0x5CD30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C208, slot: 6, byte_offset: 48, target_rva: 0x250F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C208, slot: 7, byte_offset: 56, target_rva: 0x5CB10, target_id: Some("?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C208, slot: 8, byte_offset: 64, target_rva: 0x25750, target_id: Some("?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C208, slot: 9, byte_offset: 72, target_rva: 0x5C250, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C258, slot: 0, byte_offset: 0, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C258, slot: 1, byte_offset: 8, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C258, slot: 2, byte_offset: 16, target_rva: 0x238B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C258, slot: 3, byte_offset: 24, target_rva: 0x41960, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C258, slot: 4, byte_offset: 32, target_rva: 0x41C60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C258, slot: 5, byte_offset: 40, target_rva: 0x5CD30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C258, slot: 6, byte_offset: 48, target_rva: 0x250F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C258, slot: 7, byte_offset: 56, target_rva: 0x5CB10, target_id: Some("?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C258, slot: 8, byte_offset: 64, target_rva: 0x25750, target_id: Some("?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C360, slot: 0, byte_offset: 0, target_rva: 0x5EB90, target_id: Some("?QueryInterface@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGI2Factory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C360, slot: 1, byte_offset: 8, target_rva: 0x24E10, target_id: Some("?AddRef@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Factory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C360, slot: 2, byte_offset: 16, target_rva: 0x5EC50, target_id: Some("?Release@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Factory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C360, slot: 3, byte_offset: 24, target_rva: 0x5DEA0, target_id: Some("?CreateDisplayEnumeration@CDXGI2Factory@@UEAAJIPEAPEAUIDXGI2PreviewDisplayEnumeration@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Factory::CreateDisplayEnumeration(unsigned int, struct IDXGI2PreviewDisplayEnumeration * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C360, slot: 4, byte_offset: 32, target_rva: 0x5DF10, target_id: Some("?CreateDisplaySwapChain@CDXGI2Factory@@UEAAJPEAUIUnknown@@PEAUIDXGI2PreviewDisplay@@PEBUDXGI2_PREVIEW_SWAPCHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Factory::CreateDisplaySwapChain(struct IUnknown *, struct IDXGI2PreviewDisplay *, struct DXGI2_PREVIEW_SWAPCHAIN_DESC const *, struct IDXGISwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C360, slot: 5, byte_offset: 40, target_rva: 0x5DE00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C390, slot: 0, byte_offset: 0, target_rva: 0x5EB50, target_id: Some("?QueryInterface@?$CComObject@VCDXGI2Display@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGI2Display>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C390, slot: 1, byte_offset: 8, target_rva: 0x24E10, target_id: Some("?AddRef@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Display>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C390, slot: 2, byte_offset: 16, target_rva: 0x5EBB0, target_id: Some("?Release@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Display>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C390, slot: 3, byte_offset: 24, target_rva: 0x25760, target_id: Some("?GetDesc@CDXGI2Display@@UEAAJPEAUDXGI2_PREVIEW_DISPLAY_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Display::GetDesc(struct DXGI2_PREVIEW_DISPLAY_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C390, slot: 4, byte_offset: 32, target_rva: 0x5EE50, target_id: Some("?WaitForVBlank@CDXGI2Display@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGI2Display::WaitForVBlank(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C390, slot: 5, byte_offset: 40, target_rva: 0x5E870, target_id: Some("?GetPowerState@CDXGI2Display@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGI2Display::GetPowerState(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C390, slot: 6, byte_offset: 48, target_rva: 0x5DD80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x6C3C8, slot: 0, byte_offset: 0, target_rva: 0x5EB70, target_id: Some("?QueryInterface@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGI2Enumeration>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C3C8, slot: 1, byte_offset: 8, target_rva: 0x24E10, target_id: Some("?AddRef@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Enumeration>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C3C8, slot: 2, byte_offset: 16, target_rva: 0x5EC50, target_id: Some("?Release@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Enumeration>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C3C8, slot: 3, byte_offset: 24, target_rva: 0x5E780, target_id: Some("?GetCount@CDXGI2Enumeration@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGI2Enumeration::GetCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C3C8, slot: 4, byte_offset: 32, target_rva: 0x5E7B0, target_id: Some("?GetItem@CDXGI2Enumeration@@UEAAJIPEAPEAUIDXGI2PreviewDisplay@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Enumeration::GetItem(unsigned int, struct IDXGI2PreviewDisplay * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x6C3C8, slot: 5, byte_offset: 40, target_rva: 0x5DDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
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

/// Slot 4: public: virtual long __cdecl CDXGIOutput::GetDesc(struct DXGI_OUTPUT_DWM_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDWM_vslot_4_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGIFactory::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDXGIFactory::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_9_GetWindowAssociation(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_10_CreateSwapChain(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_13_IsCurrent(this: *mut c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_14_IsWindowedStereoEnabled(this: *mut c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_15_CreateSwapChainForHwnd(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_16_CreateSwapChainForCoreWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_17_GetSharedResourceAdapterLuid(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_18_RegisterStereoStatusWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_20_UnregisterStereoStatus(this: *mut c_void, p0: u32) -> () {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_21_RegisterOcclusionStatusWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_25_GetCreationFlags(this: *mut c_void) -> u32 {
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
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_27_EnumWarpAdapter(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 29: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5_vslot_29_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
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

/// Slot 3: public: virtual long __cdecl CDXGISwapChain::AcquireBuffer(struct IDXGIResource *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainInternal_vslot_3_AcquireBuffer(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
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
