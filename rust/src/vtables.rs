//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::`vftable'", rva: 0x5C000, first_slot: 0, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChain4'}", rva: 0x5C018, first_slot: 3, slot_count: 44, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IUseCounted2'}", rva: 0x5C178, first_slot: 47, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `CDestructionNotifier'}", rva: 0x5C1C0, first_slot: 56, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainDWM1'}", rva: 0x5C1E8, first_slot: 61, slot_count: 30, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainXAML'}", rva: 0x5C2D8, first_slot: 91, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainPartner'}", rva: 0x5C318, first_slot: 99, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainMedia'}", rva: 0x5C370, first_slot: 110, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainInternal'}", rva: 0x5C3A0, first_slot: 116, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGIDecodeSwapChain'}", rva: 0x5C3D0, first_slot: 122, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChain>::`vftable'{for `IDXGISwapChainTest'}", rva: 0x5C430, first_slot: 134, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `CLockedObject'}", rva: 0x5C468, first_slot: 141, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `ILockOwner'}", rva: 0x5C478, first_slot: 143, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryTest'}", rva: 0x5C4A8, first_slot: 149, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryPartner'}", rva: 0x5C4C8, first_slot: 153, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIDisplayControl'}", rva: 0x5C500, first_slot: 160, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIDebugProducer'}", rva: 0x5C528, first_slot: 165, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryDWM'}", rva: 0x5C558, first_slot: 171, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryDWM2'}", rva: 0x5C578, first_slot: 175, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryMedia'}", rva: 0x5C5A0, first_slot: 180, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryInternal'}", rva: 0x5C5C8, first_slot: 185, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `CDestructionNotifier'}", rva: 0x5C5F8, first_slot: 191, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactory5'}", rva: 0x5C620, first_slot: 196, slot_count: 30, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutputPartner'}", rva: 0x5C710, first_slot: 226, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutputDWM'}", rva: 0x5C730, first_slot: 230, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `CLockedIndirectFactoryChild<class CDXGIAdapter>'}", rva: 0x5C790, first_slot: 242, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `CDestructionNotifier'}", rva: 0x5C7A0, first_slot: 244, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutput5'}", rva: 0x5C7C8, first_slot: 249, slot_count: 32, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'", rva: 0x5C8C8, first_slot: 281, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapterInternal2'}", rva: 0x5C8F8, first_slot: 287, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `CLockedFactoryChild'}", rva: 0x5C968, first_slot: 301, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `CDestructionNotifier'}", rva: 0x5C978, first_slot: 303, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapter3'}", rva: 0x5C9A0, first_slot: 308, slot_count: 24, confidence: "likely" },
    VTableInfo { name: "const CModule::`vftable'", rva: 0x5CA60, first_slot: 332, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ThreadAffinitizedWorkerThread<enum ProxyWindowCommands>::`vftable'", rva: 0x5CA90, first_slot: 338, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CDXGIMutexInSeparateThread::`vftable'", rva: 0x5CAA0, first_slot: 340, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ThreadAffinitizedWorkerThread<enum MUTEX_COMMANDS>::`vftable'", rva: 0x5CAB0, first_slot: 342, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CDXGIIUnknownNotifier<void, class CDXGIOutput>::`vftable'", rva: 0x5CAC0, first_slot: 344, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const ProxyWindow::`vftable'", rva: 0x5CAD8, first_slot: 347, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::logic_error::`vftable'", rva: 0x5CAE8, first_slot: 349, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::length_error::`vftable'", rva: 0x5CAF8, first_slot: 351, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::out_of_range::`vftable'", rva: 0x5CB08, first_slot: 353, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::error_category::`vftable'", rva: 0x5CB18, first_slot: 355, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::_Generic_error_category::`vftable'", rva: 0x5CB48, first_slot: 361, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::_Iostream_error_category::`vftable'", rva: 0x5CB78, first_slot: 367, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::_System_error_category::`vftable'", rva: 0x5CBA8, first_slot: 373, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const type_info::`vftable'", rva: 0x5D580, first_slot: 379, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CSourceBits::`vftable'", rva: 0x5D8A0, first_slot: 380, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CDXGKernelEnumeration::`vftable'", rva: 0x5D8C8, first_slot: 385, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::bad_alloc::`vftable'", rva: 0x5D8D8, first_slot: 387, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CLockedFactoryChild::`vftable'", rva: 0x5FDA8, first_slot: 389, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CLockedObject::`vftable'", rva: 0x5FDB8, first_slot: 391, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CPublicUseCountWatcher::`vftable'", rva: 0x5FDC8, first_slot: 393, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const _com_error::`vftable'", rva: 0x5FE10, first_slot: 402, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'", rva: 0x5FE18, first_slot: 403, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'{for `CDestructionNotifier'}", rva: 0x5FE28, first_slot: 405, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'{for `IDXGIOutputDuplication'}", rva: 0x5FE50, first_slot: 410, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const CSourceBitsDIBSection::`vftable'", rva: 0x5FF18, first_slot: 426, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CSourceBitsExistingDXGISurface::`vftable'", rva: 0x5FF40, first_slot: 431, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<4>::`vftable'", rva: 0x5FF68, first_slot: 436, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<3>::`vftable'", rva: 0x5FF70, first_slot: 437, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<2>::`vftable'", rva: 0x5FF78, first_slot: 438, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<1>::`vftable'", rva: 0x5FF80, first_slot: 439, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<0>::`vftable'", rva: 0x5FF88, first_slot: 440, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::`vftable'", rva: 0x5FFE0, first_slot: 451, slot_count: 49, confidence: "likely" },
    VTableInfo { name: "const InterfaceAndModuleRef::`vftable'", rva: 0x60168, first_slot: 500, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::`vftable'{for `IUseCounted'}", rva: 0x60188, first_slot: 504, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::`vftable'{for `IDXGIResource1'}", rva: 0x601E0, first_slot: 515, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::`vftable'{for `IDXGISurface'}", rva: 0x60250, first_slot: 529, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::`vftable'{for `IUseCounted'}", rva: 0x602A8, first_slot: 540, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::`vftable'{for `IDXGIResource1'}", rva: 0x60300, first_slot: 551, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::`vftable'{for `IUseCounted'}", rva: 0x60370, first_slot: 565, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::`vftable'{for `IDXGIResource1'}", rva: 0x603B0, first_slot: 573, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::`vftable'{for `IDXGISurface'}", rva: 0x60420, first_slot: 587, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::`vftable'{for `IDXGISurface'}", rva: 0x60478, first_slot: 598, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const TComObject<class CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::`vftable'", rva: 0x60560, first_slot: 609, slot_count: 50, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `CDestructionNotifier'}", rva: 0x607A0, first_slot: 659, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `IUseCounted2'}", rva: 0x607C8, first_slot: 664, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `IDXGIIndirectSwapChain'}", rva: 0x60810, first_slot: 673, slot_count: 17, confidence: "likely" },
    VTableInfo { name: "const IDXGILightweightDevice::`vftable'", rva: 0x60898, first_slot: 690, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGILightweightDevice>::`vftable'{for `CDestructionNotifier'}", rva: 0x608E0, first_slot: 699, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGILightweightDevice>::`vftable'{for `IDXGILightweightDevice'}", rva: 0x60908, first_slot: 704, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CDXGILightweightDevice::`vftable'{for `CDestructionNotifier'}", rva: 0x60958, first_slot: 714, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CDXGILightweightDevice::`vftable'{for `IDXGILightweightDevice'}", rva: 0x60980, first_slot: 719, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGI2Enumeration>::`vftable'", rva: 0x60A78, first_slot: 728, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGI2Display>::`vftable'", rva: 0x60AA8, first_slot: 734, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGI2Factory>::`vftable'", rva: 0x60AE0, first_slot: 741, slot_count: 6, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0x5C000, slot: 0, byte_offset: 0, target_rva: 0x41100, target_id: Some("?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C000, slot: 1, byte_offset: 8, target_rva: 0x20710, target_id: Some("?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C000, slot: 2, byte_offset: 16, target_rva: 0x5F50, target_id: Some("?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 0, byte_offset: 0, target_rva: 0x72C0, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChain>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 1, byte_offset: 8, target_rva: 0x75A0, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 2, byte_offset: 16, target_rva: 0x74A0, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 3, byte_offset: 24, target_rva: 0x4E6E0, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 4, byte_offset: 32, target_rva: 0x31590, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 5, byte_offset: 40, target_rva: 0x4C3B0, target_id: Some("?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 6, byte_offset: 48, target_rva: 0x53320, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 7, byte_offset: 56, target_rva: 0x4BC10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 8, byte_offset: 64, target_rva: 0x2140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 9, byte_offset: 72, target_rva: 0x17730, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 10, byte_offset: 80, target_rva: 0x1B7E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 11, byte_offset: 88, target_rva: 0x1BA30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 12, byte_offset: 96, target_rva: 0x17870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 13, byte_offset: 104, target_rva: 0x147B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 14, byte_offset: 112, target_rva: 0x54C20, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 15, byte_offset: 120, target_rva: 0x1BB10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 16, byte_offset: 128, target_rva: 0x52DB0, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 17, byte_offset: 136, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 18, byte_offset: 144, target_rva: 0x23F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 19, byte_offset: 152, target_rva: 0x52E60, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 20, byte_offset: 160, target_rva: 0x52F30, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 21, byte_offset: 168, target_rva: 0x52B80, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 22, byte_offset: 176, target_rva: 0x24B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 23, byte_offset: 184, target_rva: 0x53AE0, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 24, byte_offset: 192, target_rva: 0x25B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 25, byte_offset: 200, target_rva: 0x55320, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 26, byte_offset: 208, target_rva: 0x528F0, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 27, byte_offset: 216, target_rva: 0x25E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 28, byte_offset: 224, target_rva: 0x53460, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 29, byte_offset: 232, target_rva: 0x55AA0, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 30, byte_offset: 240, target_rva: 0x535F0, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 31, byte_offset: 248, target_rva: 0x2690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 32, byte_offset: 256, target_rva: 0x53090, target_id: Some("?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMaximumFrameLatency(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 33, byte_offset: 264, target_rva: 0x2750, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 34, byte_offset: 272, target_rva: 0x2810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 35, byte_offset: 280, target_rva: 0x52F80, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 36, byte_offset: 288, target_rva: 0x52BE0, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 37, byte_offset: 296, target_rva: 0x505B0, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 38, byte_offset: 304, target_rva: 0x2930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 39, byte_offset: 312, target_rva: 0x54900, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 40, byte_offset: 320, target_rva: 0x557C0, target_id: Some("?SetHDRMetaData@CDXGISwapChain@@UEAAJW4DXGI_HDR_METADATA_TYPE@@IPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHDRMetaData(enum DXGI_HDR_METADATA_TYPE, unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 41, byte_offset: 328, target_rva: 0x7430, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 42, byte_offset: 336, target_rva: 0x208E0, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChain>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C018, slot: 43, byte_offset: 344, target_rva: 0x1A120, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChain>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C178, slot: 0, byte_offset: 0, target_rva: 0x20A10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C178, slot: 1, byte_offset: 8, target_rva: 0x20660, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C178, slot: 2, byte_offset: 16, target_rva: 0x20BD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C178, slot: 3, byte_offset: 24, target_rva: 0x20D40, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C178, slot: 4, byte_offset: 32, target_rva: 0x7470, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C178, slot: 5, byte_offset: 40, target_rva: 0x14AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C178, slot: 6, byte_offset: 48, target_rva: 0x315C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C178, slot: 7, byte_offset: 56, target_rva: 0x4EEC0, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChain>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C178, slot: 8, byte_offset: 64, target_rva: 0x56670, target_id: Some("?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1C0, slot: 0, byte_offset: 0, target_rva: 0x20A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1C0, slot: 1, byte_offset: 8, target_rva: 0x20670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1C0, slot: 2, byte_offset: 16, target_rva: 0x20BE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1C0, slot: 3, byte_offset: 24, target_rva: 0x353D0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1C0, slot: 4, byte_offset: 32, target_rva: 0x35830, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 0, byte_offset: 0, target_rva: 0x20A30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 1, byte_offset: 8, target_rva: 0x20680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 2, byte_offset: 16, target_rva: 0x20BF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 3, byte_offset: 24, target_rva: 0x20CD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 4, byte_offset: 32, target_rva: 0x20D10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 5, byte_offset: 40, target_rva: 0x208B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 6, byte_offset: 48, target_rva: 0x20870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 7, byte_offset: 56, target_rva: 0x20800, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 8, byte_offset: 64, target_rva: 0x20910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 9, byte_offset: 72, target_rva: 0x20780, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 10, byte_offset: 80, target_rva: 0x207E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 11, byte_offset: 88, target_rva: 0x20C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 12, byte_offset: 96, target_rva: 0x20C90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 13, byte_offset: 104, target_rva: 0x207B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 14, byte_offset: 112, target_rva: 0x20830, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 15, byte_offset: 120, target_rva: 0x20850, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 16, byte_offset: 128, target_rva: 0x17AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 17, byte_offset: 136, target_rva: 0x2980, target_id: Some("?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetLogicalSurfaceHandle(uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 18, byte_offset: 144, target_rva: 0x50680, target_id: Some("?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 19, byte_offset: 152, target_rva: 0x52A70, target_id: Some("?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 20, byte_offset: 160, target_rva: 0x17DD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 21, byte_offset: 168, target_rva: 0x180A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 22, byte_offset: 176, target_rva: 0x50770, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 23, byte_offset: 184, target_rva: 0x1CCF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 24, byte_offset: 192, target_rva: 0x29F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 25, byte_offset: 200, target_rva: 0x20DA0, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 26, byte_offset: 208, target_rva: 0x55850, target_id: Some("?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 27, byte_offset: 216, target_rva: 0x18120, target_id: Some("?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 28, byte_offset: 224, target_rva: 0x55920, target_id: Some("?SetLatencyHint@CDXGISwapChain@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C1E8, slot: 29, byte_offset: 232, target_rva: 0x563F0, target_id: Some("?SwapBuffers@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C2D8, slot: 0, byte_offset: 0, target_rva: 0x20A40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C2D8, slot: 1, byte_offset: 8, target_rva: 0x20690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C2D8, slot: 2, byte_offset: 16, target_rva: 0x20C00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C2D8, slot: 3, byte_offset: 24, target_rva: 0x20CE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C2D8, slot: 4, byte_offset: 32, target_rva: 0x20D20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C2D8, slot: 5, byte_offset: 40, target_rva: 0x208C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C2D8, slot: 6, byte_offset: 48, target_rva: 0x20880, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C2D8, slot: 7, byte_offset: 56, target_rva: 0x20810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 0, byte_offset: 0, target_rva: 0x20A50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 1, byte_offset: 8, target_rva: 0x206A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 2, byte_offset: 16, target_rva: 0x20C10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 3, byte_offset: 24, target_rva: 0x20CF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 4, byte_offset: 32, target_rva: 0x20D30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 5, byte_offset: 40, target_rva: 0x208D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 6, byte_offset: 48, target_rva: 0x20890, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 7, byte_offset: 56, target_rva: 0x20820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 8, byte_offset: 64, target_rva: 0x207A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 9, byte_offset: 72, target_rva: 0x55300, target_id: Some("?SetAlphaMode@CDXGISwapChain@@UEAAXW4DXGI_ALPHA_MODE@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::SetAlphaMode(enum DXGI_ALPHA_MODE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C318, slot: 10, byte_offset: 80, target_rva: 0x52DE0, target_id: Some("?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsPartner(struct DXGI_FRAME_STATISTICS_PARTNER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C370, slot: 0, byte_offset: 0, target_rva: 0x20A60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C370, slot: 1, byte_offset: 8, target_rva: 0x206B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C370, slot: 2, byte_offset: 16, target_rva: 0x20C20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C370, slot: 3, byte_offset: 24, target_rva: 0x2AB0, target_id: Some("?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsMedia(struct DXGI_FRAME_STATISTICS_MEDIA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C370, slot: 4, byte_offset: 32, target_rva: 0x55940, target_id: Some("?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPresentDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C370, slot: 5, byte_offset: 40, target_rva: 0x20760, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3A0, slot: 0, byte_offset: 0, target_rva: 0x20A70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3A0, slot: 1, byte_offset: 8, target_rva: 0x206C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3A0, slot: 2, byte_offset: 16, target_rva: 0x20C30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3A0, slot: 3, byte_offset: 24, target_rva: 0x2AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3A0, slot: 4, byte_offset: 32, target_rva: 0x18150, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3A0, slot: 5, byte_offset: 40, target_rva: 0x52C30, target_id: Some("?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 0, byte_offset: 0, target_rva: 0x20A80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 1, byte_offset: 8, target_rva: 0x206D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 2, byte_offset: 16, target_rva: 0x20C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 3, byte_offset: 24, target_rva: 0x53C70, target_id: Some("?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 4, byte_offset: 32, target_rva: 0x559A0, target_id: Some("?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 5, byte_offset: 40, target_rva: 0x55BF0, target_id: Some("?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetTargetRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 6, byte_offset: 48, target_rva: 0x556E0, target_id: Some("?SetDestSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetDestSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 7, byte_offset: 56, target_rva: 0x53520, target_id: Some("?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 8, byte_offset: 64, target_rva: 0x53710, target_id: Some("?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetTargetRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 9, byte_offset: 72, target_rva: 0x52CD0, target_id: Some("?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDestSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 10, byte_offset: 80, target_rva: 0x554A0, target_id: Some("?SetColorSpace@CDXGISwapChain@@UEAAJW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace(enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C3D0, slot: 11, byte_offset: 88, target_rva: 0x52A00, target_id: Some("?GetColorSpace@CDXGISwapChain@@UEAA?AW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@XZ"), target_name: Some("public: virtual enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS __cdecl CDXGISwapChain::GetColorSpace(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C430, slot: 0, byte_offset: 0, target_rva: 0x20A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C430, slot: 1, byte_offset: 8, target_rva: 0x206E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C430, slot: 2, byte_offset: 16, target_rva: 0x20C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C430, slot: 3, byte_offset: 24, target_rva: 0x537E0, target_id: Some("?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C430, slot: 4, byte_offset: 32, target_rva: 0x52E20, target_id: Some("?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsTest(struct DXGI_FRAME_STATISTICS_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C430, slot: 5, byte_offset: 40, target_rva: 0x51F20, target_id: Some("?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::EmulateXBOXBehavior(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C430, slot: 6, byte_offset: 48, target_rva: 0x20D90, target_id: Some("?GetColorSpace1@CDXGISwapChain@@UEAA?AW4DXGI_COLOR_SPACE_TYPE@@XZ"), target_name: Some("public: virtual enum DXGI_COLOR_SPACE_TYPE __cdecl CDXGISwapChain::GetColorSpace1(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C468, slot: 0, byte_offset: 0, target_rva: 0xF530, target_id: Some("?TakeLock@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C468, slot: 1, byte_offset: 8, target_rva: 0x10560, target_id: Some("?ReleaseLock@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C478, slot: 0, byte_offset: 0, target_rva: 0x209E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C478, slot: 1, byte_offset: 8, target_rva: 0x20610, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C478, slot: 2, byte_offset: 16, target_rva: 0x20B80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C478, slot: 3, byte_offset: 24, target_rva: 0x4CC90, target_id: Some("?LOEnter@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::LOEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C478, slot: 4, byte_offset: 32, target_rva: 0x4CCB0, target_id: Some("?LOLeave@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::LOLeave(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C478, slot: 5, byte_offset: 40, target_rva: 0x4CCD0, target_id: Some("?LOTryEnter@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::LOTryEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4A8, slot: 0, byte_offset: 0, target_rva: 0x209D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4A8, slot: 1, byte_offset: 8, target_rva: 0x20600, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4A8, slot: 2, byte_offset: 16, target_rva: 0x20B70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4A8, slot: 3, byte_offset: 24, target_rva: 0x20900, target_id: Some("?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual unsigned int __cdecl CDXGIFactory::GetVidPnSourceId(struct IDXGIOutput *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4C8, slot: 0, byte_offset: 0, target_rva: 0x209C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4C8, slot: 1, byte_offset: 8, target_rva: 0x205F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4C8, slot: 2, byte_offset: 16, target_rva: 0x20B60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4C8, slot: 3, byte_offset: 24, target_rva: 0x48690, target_id: Some("?CreateIndirectSwapChain@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@KPEAPEAUIDXGIResource@@PEAXW4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@PEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAXPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateIndirectSwapChain(struct IDXGIDevice *, unsigned long, struct IDXGIResource * *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4C8, slot: 4, byte_offset: 32, target_rva: 0x4D470, target_id: Some("?OpenIndirectSwapChainFromHandle@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@PEAX1W4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@KPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::OpenIndirectSwapChainFromHandle(struct IDXGIDevice *, void *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, unsigned long, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4C8, slot: 5, byte_offset: 40, target_rva: 0x4D530, target_id: Some("?OpenIndirectSwapChainFromName@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@KHPEBGPEAXW4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@KPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::OpenIndirectSwapChainFromName(struct IDXGIDevice *, unsigned long, int, unsigned short const *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, unsigned long, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C4C8, slot: 6, byte_offset: 48, target_rva: 0x47AE0, target_id: Some("?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::ApplicationPresentationMode(struct HWND__*, void *, enum DXGI_APPLICATION_PRESENT_MODE *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C500, slot: 0, byte_offset: 0, target_rva: 0x209B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C500, slot: 1, byte_offset: 8, target_rva: 0x205E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C500, slot: 2, byte_offset: 16, target_rva: 0x20B50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C500, slot: 3, byte_offset: 24, target_rva: 0x10510, target_id: Some("?IsStereoEnabled@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsStereoEnabled(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C500, slot: 4, byte_offset: 32, target_rva: 0x57E80, target_id: Some("?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::SetStereoEnabled(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C528, slot: 0, byte_offset: 0, target_rva: 0x209A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C528, slot: 1, byte_offset: 8, target_rva: 0x205D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C528, slot: 2, byte_offset: 16, target_rva: 0x20B40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C528, slot: 3, byte_offset: 24, target_rva: 0x4A740, target_id: Some("?DumpProducer@CDXGIFactory@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIFactory::DumpProducer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C528, slot: 4, byte_offset: 32, target_rva: 0x4A3C0, target_id: Some("?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::DumpObject(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C528, slot: 5, byte_offset: 40, target_rva: 0x4C460, target_id: Some("?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::GetSummaryInfoQueueMessageID(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C558, slot: 0, byte_offset: 0, target_rva: 0x20990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C558, slot: 1, byte_offset: 8, target_rva: 0x205C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C558, slot: 2, byte_offset: 16, target_rva: 0x20B30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C558, slot: 3, byte_offset: 24, target_rva: 0x1C060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C578, slot: 0, byte_offset: 0, target_rva: 0x20980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C578, slot: 1, byte_offset: 8, target_rva: 0x205B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C578, slot: 2, byte_offset: 16, target_rva: 0x20B20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C578, slot: 3, byte_offset: 24, target_rva: 0x1C110, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C578, slot: 4, byte_offset: 32, target_rva: 0x497C0, target_id: Some("?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDDA(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct IDXGIOutput *, struct IDXGISwapChainDWM1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5A0, slot: 0, byte_offset: 0, target_rva: 0x20970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5A0, slot: 1, byte_offset: 8, target_rva: 0x205A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5A0, slot: 2, byte_offset: 16, target_rva: 0x20B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5A0, slot: 3, byte_offset: 24, target_rva: 0x3300, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5A0, slot: 4, byte_offset: 32, target_rva: 0x483E0, target_id: Some("?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateDecodeSwapChainForCompositionSurfaceHandle(struct IUnknown *, void *, struct DXGI_DECODE_SWAP_CHAIN_DESC *, struct IDXGIResource *, struct IDXGIOutput *, struct IDXGIDecodeSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5C8, slot: 0, byte_offset: 0, target_rva: 0x20960, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5C8, slot: 1, byte_offset: 8, target_rva: 0x20590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5C8, slot: 2, byte_offset: 16, target_rva: 0x20B00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5C8, slot: 3, byte_offset: 24, target_rva: 0x20770, target_id: Some("?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_POOL_DESC@@PEAPEAUIDXGISwapPool@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapPoolInternal(struct IUnknown *, struct DXGI_SWAP_POOL_DESC const *, struct IDXGISwapPool * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5C8, slot: 4, byte_offset: 32, target_rva: 0x57B80, target_id: Some("?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::RegisterStereoStatusWinRTDisplayPropertiesCB(void *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5C8, slot: 5, byte_offset: 40, target_rva: 0x58070, target_id: Some("?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatusWinRTDisplayPropertiesCB(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5F8, slot: 0, byte_offset: 0, target_rva: 0x20950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5F8, slot: 1, byte_offset: 8, target_rva: 0x20490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5F8, slot: 2, byte_offset: 16, target_rva: 0x20AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5F8, slot: 3, byte_offset: 24, target_rva: 0x353D0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C5F8, slot: 4, byte_offset: 32, target_rva: 0x35830, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 0, byte_offset: 0, target_rva: 0x7C50, target_id: Some("?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 1, byte_offset: 8, target_rva: 0x20580, target_id: Some("?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 2, byte_offset: 16, target_rva: 0x7960, target_id: Some("?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 3, byte_offset: 24, target_rva: 0x4E6C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 4, byte_offset: 32, target_rva: 0x4ED50, target_id: Some("?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 5, byte_offset: 40, target_rva: 0x4C3A0, target_id: Some("?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 6, byte_offset: 48, target_rva: 0x20DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 7, byte_offset: 56, target_rva: 0xFB20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 8, byte_offset: 64, target_rva: 0x10720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 9, byte_offset: 72, target_rva: 0x4C470, target_id: Some("?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetWindowAssociation(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 10, byte_offset: 80, target_rva: 0x49620, target_id: Some("?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChain(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC *, struct IDXGISwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 11, byte_offset: 88, target_rva: 0xFC50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 12, byte_offset: 96, target_rva: 0x100D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 13, byte_offset: 104, target_rva: 0xFBC0, target_id: Some("?IsCurrent@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsCurrent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 14, byte_offset: 112, target_rva: 0x30F0, target_id: Some("?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsWindowedStereoEnabled(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 15, byte_offset: 120, target_rva: 0x49A90, target_id: Some("?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForHwnd(struct IUnknown *, struct HWND__*, struct DXGI_SWAP_CHAIN_DESC1const *, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 16, byte_offset: 128, target_rva: 0x498F0, target_id: Some("?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForCoreWindow(struct IUnknown *, struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 17, byte_offset: 136, target_rva: 0x4C3C0, target_id: Some("?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetSharedResourceAdapterLuid(void *, struct _LUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 18, byte_offset: 144, target_rva: 0x57BF0, target_id: Some("?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterStereoStatusWindow(struct HWND__*, unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 19, byte_offset: 152, target_rva: 0x3140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 20, byte_offset: 160, target_rva: 0x58010, target_id: Some("?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatus(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 21, byte_offset: 168, target_rva: 0x57AC0, target_id: Some("?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterOcclusionStatusWindow(struct HWND__*, unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 22, byte_offset: 176, target_rva: 0x1BFB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 23, byte_offset: 184, target_rva: 0x1A630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 24, byte_offset: 192, target_rva: 0x31D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 25, byte_offset: 200, target_rva: 0x207D0, target_id: Some("?GetCreationFlags@CDXGIFactory@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGIFactory::GetCreationFlags(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 26, byte_offset: 208, target_rva: 0x4AEB0, target_id: Some("?EnumAdapterByLuid@CDXGIFactory@@UEAAJU_LUID@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumAdapterByLuid(struct _LUID, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 27, byte_offset: 216, target_rva: 0x4AFF0, target_id: Some("?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumWarpAdapter(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 28, byte_offset: 224, target_rva: 0x48000, target_id: Some("?CheckFeatureSupport@CDXGIFactory@@UEAAJW4DXGI_FEATURE@@PEAXI@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CheckFeatureSupport(enum DXGI_FEATURE, void *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C620, slot: 29, byte_offset: 232, target_rva: 0x7B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C710, slot: 0, byte_offset: 0, target_rva: 0x20420, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C710, slot: 1, byte_offset: 8, target_rva: 0x203E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C710, slot: 2, byte_offset: 16, target_rva: 0x20450, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C710, slot: 3, byte_offset: 24, target_rva: 0x40EF0, target_id: Some("?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::ModifyGammaControl(struct DXGI_RGB const *, struct DXGI_RGB const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 0, byte_offset: 0, target_rva: 0x20410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 1, byte_offset: 8, target_rva: 0x20570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 2, byte_offset: 16, target_rva: 0x20440, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 3, byte_offset: 24, target_rva: 0xD950, target_id: Some("?HasDDAClient@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::HasDDAClient(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 4, byte_offset: 32, target_rva: 0xD9F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 5, byte_offset: 40, target_rva: 0x3E4C0, target_id: Some("?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingModeFromDesktop(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 6, byte_offset: 48, target_rva: 0x41A10, target_id: Some("?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::WaitForVBlankOrObjects(unsigned int, void * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 7, byte_offset: 56, target_rva: 0xDCE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 8, byte_offset: 64, target_rva: 0x316E0, target_id: Some("?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 9, byte_offset: 72, target_rva: 0x1AAE0, target_id: Some("?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetVBlankEvent(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 10, byte_offset: 80, target_rva: 0xDD80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C730, slot: 11, byte_offset: 88, target_rva: 0xCB60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C790, slot: 0, byte_offset: 0, target_rva: 0x181A0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C790, slot: 1, byte_offset: 8, target_rva: 0x181F0, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7A0, slot: 0, byte_offset: 0, target_rva: 0x20400, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7A0, slot: 1, byte_offset: 8, target_rva: 0x20490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7A0, slot: 2, byte_offset: 16, target_rva: 0x20430, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7A0, slot: 3, byte_offset: 24, target_rva: 0x353D0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7A0, slot: 4, byte_offset: 32, target_rva: 0x35830, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 0, byte_offset: 0, target_rva: 0x83B0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 1, byte_offset: 8, target_rva: 0x20580, target_id: Some("?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 2, byte_offset: 16, target_rva: 0x80B0, target_id: Some("?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 3, byte_offset: 24, target_rva: 0x35470, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 4, byte_offset: 32, target_rva: 0x35770, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 5, byte_offset: 40, target_rva: 0x350E0, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput5>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 6, byte_offset: 48, target_rva: 0xD750, target_id: Some("?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 7, byte_offset: 56, target_rva: 0xD770, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 8, byte_offset: 64, target_rva: 0x3EF00, target_id: Some("?GetDisplayModeList@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 9, byte_offset: 72, target_rva: 0x3E300, target_id: Some("?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode(struct DXGI_MODE_DESC const *, struct DXGI_MODE_DESC *, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 10, byte_offset: 80, target_rva: 0xD8A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 11, byte_offset: 88, target_rva: 0x41790, target_id: Some("?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::TakeOwnership(struct IUnknown *, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 12, byte_offset: 96, target_rva: 0x41190, target_id: Some("?ReleaseOwnership@CDXGIOutput@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIOutput::ReleaseOwnership(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 13, byte_offset: 104, target_rva: 0x40340, target_id: Some("?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControlCapabilities(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 14, byte_offset: 112, target_rva: 0x41530, target_id: Some("?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetGammaControl(struct DXGI_GAMMA_CONTROL const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 15, byte_offset: 120, target_rva: 0x40180, target_id: Some("?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControl(struct DXGI_GAMMA_CONTROL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 16, byte_offset: 128, target_rva: 0x41390, target_id: Some("?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetDisplaySurface(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 17, byte_offset: 136, target_rva: 0x3EFC0, target_id: Some("?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 18, byte_offset: 144, target_rva: 0x3FF00, target_id: Some("?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 19, byte_offset: 152, target_rva: 0x3EEA0, target_id: Some("?GetDisplayModeList1@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList1(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 20, byte_offset: 160, target_rva: 0x3E250, target_id: Some("?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode1(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 21, byte_offset: 168, target_rva: 0x3EFA0, target_id: Some("?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData1(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 22, byte_offset: 176, target_rva: 0x3DDA0, target_id: Some("?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput(struct IUnknown *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 23, byte_offset: 184, target_rva: 0x4650, target_id: Some("?SupportsOverlays@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::SupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 24, byte_offset: 192, target_rva: 0x3B850, target_id: Some("?CheckOverlaySupport@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@PEAUIUnknown@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::CheckOverlaySupport(enum DXGI_FORMAT, struct IUnknown *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 25, byte_offset: 200, target_rva: 0x4800, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 26, byte_offset: 208, target_rva: 0x3DAD0, target_id: Some("?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput1(struct IUnknown *, unsigned int, unsigned int, enum DXGI_FORMAT const *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 27, byte_offset: 216, target_rva: 0x203F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 28, byte_offset: 224, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 29, byte_offset: 232, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 30, byte_offset: 240, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C7C8, slot: 31, byte_offset: 248, target_rva: 0x8260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8C8, slot: 0, byte_offset: 0, target_rva: 0x20930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8C8, slot: 1, byte_offset: 8, target_rva: 0x20560, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8C8, slot: 2, byte_offset: 16, target_rva: 0x20AD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8C8, slot: 3, byte_offset: 24, target_rva: 0x8950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8C8, slot: 4, byte_offset: 32, target_rva: 0x8900, target_id: Some("?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::CloseKernelHandle(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8C8, slot: 5, byte_offset: 40, target_rva: 0x9620, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 0, byte_offset: 0, target_rva: 0x20940, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 1, byte_offset: 8, target_rva: 0x20570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 2, byte_offset: 16, target_rva: 0x20AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 3, byte_offset: 24, target_rva: 0x351E0, target_id: Some("?GetUMDDeviceSize@CDXGIBaseAdapter@@UEAA_KIII@Z"), target_name: Some("public: virtual uint64_t __cdecl CDXGIBaseAdapter::GetUMDDeviceSize(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 4, byte_offset: 32, target_rva: 0xAA10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 5, byte_offset: 40, target_rva: 0x98A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 6, byte_offset: 48, target_rva: 0x20460, target_id: Some("?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::RetireUsage(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 7, byte_offset: 56, target_rva: 0x9830, target_id: Some("?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::SetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 8, byte_offset: 64, target_rva: 0x97C0, target_id: Some("?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::GetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 9, byte_offset: 72, target_rva: 0xB010, target_id: Some("?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::IsWARP(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 10, byte_offset: 80, target_rva: 0x4590, target_id: Some("?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGIBaseAdapter::GetPrimaryVidPnSourceId(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 11, byte_offset: 88, target_rva: 0x9790, target_id: Some("?WddmVersion@CDXGIBaseAdapter@@UEAA?AW4_QAI_DRIVERVERSION@@XZ"), target_name: Some("public: virtual enum _QAI_DRIVERVERSION __cdecl CDXGIBaseAdapter::WddmVersion(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 12, byte_offset: 96, target_rva: 0x352E0, target_id: Some("?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::MismatchedVendorLda(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C8F8, slot: 13, byte_offset: 104, target_rva: 0x352B0, target_id: Some("?IsLda@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::IsLda(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C968, slot: 0, byte_offset: 0, target_rva: 0xF0F0, target_id: Some("?TakeLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C968, slot: 1, byte_offset: 8, target_rva: 0xF110, target_id: Some("?ReleaseLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C978, slot: 0, byte_offset: 0, target_rva: 0x20920, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C978, slot: 1, byte_offset: 8, target_rva: 0x20490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C978, slot: 2, byte_offset: 16, target_rva: 0x20AC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C978, slot: 3, byte_offset: 24, target_rva: 0x353D0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C978, slot: 4, byte_offset: 32, target_rva: 0x35830, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 0, byte_offset: 0, target_rva: 0x8720, target_id: Some("?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIAdapter>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 1, byte_offset: 8, target_rva: 0x20580, target_id: Some("?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 2, byte_offset: 16, target_rva: 0x8480, target_id: Some("?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 3, byte_offset: 24, target_rva: 0xB7B0, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 4, byte_offset: 32, target_rva: 0x4ECF0, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter3>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 5, byte_offset: 40, target_rva: 0xB6E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 6, byte_offset: 48, target_rva: 0xB040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 7, byte_offset: 56, target_rva: 0x96D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 8, byte_offset: 64, target_rva: 0xB210, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 9, byte_offset: 72, target_rva: 0x8A60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 10, byte_offset: 80, target_rva: 0x9200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 11, byte_offset: 88, target_rva: 0x9000, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 12, byte_offset: 96, target_rva: 0x3600, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 13, byte_offset: 104, target_rva: 0x57F80, target_id: Some("?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIAdapter::UnregisterHardwareContentProtectionTeardownStatus(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 14, byte_offset: 112, target_rva: 0x35310, target_id: Some("?QueryVideoMemoryInfo@CDXGIAdapter@@UEAAJIW4DXGI_MEMORY_SEGMENT_GROUP@@PEAUDXGI_QUERY_VIDEO_MEMORY_INFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::QueryVideoMemoryInfo(unsigned int, enum DXGI_MEMORY_SEGMENT_GROUP, struct DXGI_QUERY_VIDEO_MEMORY_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 15, byte_offset: 120, target_rva: 0x357A0, target_id: Some("?SetVideoMemoryReservation@CDXGIAdapter@@UEAAJIW4DXGI_MEMORY_SEGMENT_GROUP@@_K@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::SetVideoMemoryReservation(unsigned int, enum DXGI_MEMORY_SEGMENT_GROUP, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 16, byte_offset: 128, target_rva: 0x57C90, target_id: Some("?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::RegisterVideoMemoryBudgetChangeNotificationEvent(void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 17, byte_offset: 136, target_rva: 0x580B0, target_id: Some("?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIAdapter::UnregisterVideoMemoryBudgetChangeNotification(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 18, byte_offset: 144, target_rva: 0x203F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 19, byte_offset: 152, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 20, byte_offset: 160, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 21, byte_offset: 168, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 22, byte_offset: 176, target_rva: 0x208E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5C9A0, slot: 23, byte_offset: 184, target_rva: 0x8600, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CA60, slot: 0, byte_offset: 0, target_rva: 0x43100, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CA60, slot: 1, byte_offset: 8, target_rva: 0x8740, target_id: Some("?Lock@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::Lock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CA60, slot: 2, byte_offset: 16, target_rva: 0x8760, target_id: Some("?Unlock@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::Unlock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CA60, slot: 3, byte_offset: 24, target_rva: 0x20510, target_id: Some("?GetLockCount@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::GetLockCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CA60, slot: 4, byte_offset: 32, target_rva: 0x43C70, target_id: Some("?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::GetGITPtr(struct IGlobalInterfaceTable * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CA60, slot: 5, byte_offset: 40, target_rva: 0x432C0, target_id: Some("?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z"), target_name: Some("public: virtual long __cdecl ATL::CAtlModuleT<class CModule>::AddCommonRGSReplacements(struct IRegistrarBase *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CA90, slot: 0, byte_offset: 0, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CA90, slot: 1, byte_offset: 8, target_rva: 0x20520, target_id: Some("?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@MEAA_NXZ"), target_name: Some("protected: virtual bool __cdecl ThreadAffinitizedWorkerThread<enum ProxyWindowCommands>::ShouldExitThread(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAA0, slot: 0, byte_offset: 0, target_rva: 0x34D30, target_id: Some("?ProcessCommand@CDXGIMutexInSeparateThread@@MEAAJW4MUTEX_COMMANDS@@@Z"), target_name: Some("protected: virtual long __cdecl CDXGIMutexInSeparateThread::ProcessCommand(enum MUTEX_COMMANDS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAA0, slot: 1, byte_offset: 8, target_rva: 0x20520, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAB0, slot: 0, byte_offset: 0, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAB0, slot: 1, byte_offset: 8, target_rva: 0x20520, target_id: Some("?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ"), target_name: Some("protected: virtual bool __cdecl ThreadAffinitizedWorkerThread<enum MUTEX_COMMANDS>::ShouldExitThread(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAC0, slot: 0, byte_offset: 0, target_rva: 0x41100, target_id: Some("?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAC0, slot: 1, byte_offset: 8, target_rva: 0x20710, target_id: Some("?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAC0, slot: 2, byte_offset: 16, target_rva: 0x19E00, target_id: Some("?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAD8, slot: 0, byte_offset: 0, target_rva: 0x5B860, target_id: Some("?ProcessCommand@ProxyWindow@@UEAAJW4ProxyWindowCommands@@@Z"), target_name: Some("public: virtual long __cdecl ProxyWindow::ProcessCommand(enum ProxyWindowCommands)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAD8, slot: 1, byte_offset: 8, target_rva: 0x5B8B0, target_id: Some("?ShouldExitThread@ProxyWindow@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl ProxyWindow::ShouldExitThread(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAE8, slot: 0, byte_offset: 0, target_rva: 0x1D5C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAE8, slot: 1, byte_offset: 8, target_rva: 0x1E2E0, target_id: Some("?what@exception@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAF8, slot: 0, byte_offset: 0, target_rva: 0x1D5C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CAF8, slot: 1, byte_offset: 8, target_rva: 0x1E2E0, target_id: Some("?what@exception@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB08, slot: 0, byte_offset: 0, target_rva: 0x1D5C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB08, slot: 1, byte_offset: 8, target_rva: 0x1E2E0, target_id: Some("?what@exception@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB18, slot: 0, byte_offset: 0, target_rva: 0x1D590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB18, slot: 1, byte_offset: 8, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB18, slot: 2, byte_offset: 16, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB18, slot: 3, byte_offset: 24, target_rva: 0x1D900, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB18, slot: 4, byte_offset: 32, target_rva: 0x1D920, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB18, slot: 5, byte_offset: 40, target_rva: 0x1D940, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB48, slot: 0, byte_offset: 0, target_rva: 0x1D590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB48, slot: 1, byte_offset: 8, target_rva: 0x1DB50, target_id: Some("?name@_Generic_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_Generic_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB48, slot: 2, byte_offset: 16, target_rva: 0x1DA20, target_id: Some("?message@_Generic_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_Generic_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB48, slot: 3, byte_offset: 24, target_rva: 0x1D900, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB48, slot: 4, byte_offset: 32, target_rva: 0x1D920, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB48, slot: 5, byte_offset: 40, target_rva: 0x1D940, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB78, slot: 0, byte_offset: 0, target_rva: 0x1D590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB78, slot: 1, byte_offset: 8, target_rva: 0x1DB60, target_id: Some("?name@_Iostream_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_Iostream_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB78, slot: 2, byte_offset: 16, target_rva: 0x1DA90, target_id: Some("?message@_Iostream_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_Iostream_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB78, slot: 3, byte_offset: 24, target_rva: 0x1D900, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB78, slot: 4, byte_offset: 32, target_rva: 0x1D920, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CB78, slot: 5, byte_offset: 40, target_rva: 0x1D940, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CBA8, slot: 0, byte_offset: 0, target_rva: 0x1D590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5CBA8, slot: 1, byte_offset: 8, target_rva: 0x1DB70, target_id: Some("?name@_System_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_System_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CBA8, slot: 2, byte_offset: 16, target_rva: 0x1DAE0, target_id: Some("?message@_System_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_System_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CBA8, slot: 3, byte_offset: 24, target_rva: 0x1D8B0, target_id: Some("?default_error_condition@_System_error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::_System_error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CBA8, slot: 4, byte_offset: 32, target_rva: 0x1D920, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5CBA8, slot: 5, byte_offset: 40, target_rva: 0x1D940, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5D580, slot: 0, byte_offset: 0, target_rva: 0x1E280, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5D8A0, slot: 0, byte_offset: 0, target_rva: 0x3B6F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5D8A0, slot: 1, byte_offset: 8, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5D8A0, slot: 2, byte_offset: 16, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5D8A0, slot: 3, byte_offset: 24, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5D8A0, slot: 4, byte_offset: 32, target_rva: 0x204F0, target_id: Some("?Rotation@CSourceBits@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBits::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5D8C8, slot: 0, byte_offset: 0, target_rva: 0xE4C0, target_id: Some("?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@EEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z"), target_name: Some("private: virtual long __cdecl CDXGKernelEnumeration::DisplayConfigGetDeviceInfo(struct DISPLAYCONFIG_DEVICE_INFO_HEADER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5D8C8, slot: 1, byte_offset: 8, target_rva: 0xE4D0, target_id: Some("?D3DKMTEscape@CDXGKernelEnumeration@@EEAAJPEBU_D3DKMT_ESCAPE@@@Z"), target_name: Some("private: virtual long __cdecl CDXGKernelEnumeration::D3DKMTEscape(struct _D3DKMT_ESCAPE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5D8D8, slot: 0, byte_offset: 0, target_rva: 0x431C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5D8D8, slot: 1, byte_offset: 8, target_rva: 0x1E2E0, target_id: Some("?what@exception@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDA8, slot: 0, byte_offset: 0, target_rva: 0xF0F0, target_id: Some("?TakeLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDA8, slot: 1, byte_offset: 8, target_rva: 0xF110, target_id: Some("?ReleaseLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDB8, slot: 0, byte_offset: 0, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDB8, slot: 1, byte_offset: 8, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDC8, slot: 0, byte_offset: 0, target_rva: 0x540F0, target_id: Some("?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPublicUseCountWatcher::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDC8, slot: 1, byte_offset: 8, target_rva: 0x71A0, target_id: Some("?AddRef@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDC8, slot: 2, byte_offset: 16, target_rva: 0x7140, target_id: Some("?Release@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDC8, slot: 3, byte_offset: 24, target_rva: 0x7110, target_id: Some("?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDC8, slot: 4, byte_offset: 32, target_rva: 0x70D0, target_id: Some("?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDC8, slot: 5, byte_offset: 40, target_rva: 0x56630, target_id: Some("?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCBreakCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDC8, slot: 6, byte_offset: 48, target_rva: 0x56650, target_id: Some("?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCEstablishCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDC8, slot: 7, byte_offset: 56, target_rva: 0x1A120, target_id: Some("?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FDC8, slot: 8, byte_offset: 64, target_rva: 0x566A0, target_id: Some("?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPublicUseCountWatcher::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE10, slot: 0, byte_offset: 0, target_rva: 0x34FA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE18, slot: 0, byte_offset: 0, target_rva: 0x343E0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE18, slot: 1, byte_offset: 8, target_rva: 0x343C0, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE28, slot: 0, byte_offset: 0, target_rva: 0x204D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE28, slot: 1, byte_offset: 8, target_rva: 0x20490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE28, slot: 2, byte_offset: 16, target_rva: 0x204E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE28, slot: 3, byte_offset: 24, target_rva: 0x353D0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE28, slot: 4, byte_offset: 32, target_rva: 0x35830, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 0, byte_offset: 0, target_rva: 0x410E0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 1, byte_offset: 8, target_rva: 0x20580, target_id: Some("?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 2, byte_offset: 16, target_rva: 0x41120, target_id: Some("?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 3, byte_offset: 24, target_rva: 0x4E6C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 4, byte_offset: 32, target_rva: 0x598D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 5, byte_offset: 40, target_rva: 0x40CB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 6, byte_offset: 48, target_rva: 0x33620, target_id: Some("?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 7, byte_offset: 56, target_rva: 0x203C0, target_id: Some("?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIOutputDuplication::GetDesc(struct DXGI_OUTDUPL_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 8, byte_offset: 64, target_rva: 0x32650, target_id: Some("?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::AcquireNextFrame(unsigned int, struct DXGI_OUTDUPL_FRAME_INFO *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 9, byte_offset: 72, target_rva: 0x331F0, target_id: Some("?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFrameDirtyRects(unsigned int, struct tagRECT *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 10, byte_offset: 80, target_rva: 0x333E0, target_id: Some("?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFrameMoveRects(unsigned int, struct DXGI_OUTDUPL_MOVE_RECT *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 11, byte_offset: 88, target_rva: 0x33430, target_id: Some("?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFramePointerShape(unsigned int, void *, unsigned int *, struct DXGI_OUTDUPL_POINTER_SHAPE_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 12, byte_offset: 96, target_rva: 0x33F00, target_id: Some("?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::MapDesktopSurface(struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 13, byte_offset: 104, target_rva: 0x34400, target_id: Some("?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::UnMapDesktopSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 14, byte_offset: 112, target_rva: 0x340D0, target_id: Some("?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::ReleaseFrame(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FE50, slot: 15, byte_offset: 120, target_rva: 0x3B6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF18, slot: 0, byte_offset: 0, target_rva: 0x3B720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF18, slot: 1, byte_offset: 8, target_rva: 0x204B0, target_id: Some("?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::Map(unsigned int, struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF18, slot: 2, byte_offset: 16, target_rva: 0x1A120, target_id: Some("?Unmap@CSourceBitsDIBSection@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF18, slot: 3, byte_offset: 24, target_rva: 0x204A0, target_id: Some("?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF18, slot: 4, byte_offset: 32, target_rva: 0x204F0, target_id: Some("?Rotation@CSourceBits@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBits::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF40, slot: 0, byte_offset: 0, target_rva: 0x3B790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF40, slot: 1, byte_offset: 8, target_rva: 0x40EA0, target_id: Some("?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::Map(unsigned int, struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF40, slot: 2, byte_offset: 16, target_rva: 0x41900, target_id: Some("?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF40, slot: 3, byte_offset: 24, target_rva: 0x3EE70, target_id: Some("?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF40, slot: 4, byte_offset: 32, target_rva: 0x20500, target_id: Some("?Rotation@CSourceBitsExistingDXGISurface@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBitsExistingDXGISurface::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF68, slot: 0, byte_offset: 0, target_rva: 0x3BD00, target_id: Some("?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<4>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF70, slot: 0, byte_offset: 0, target_rva: 0x3BC70, target_id: Some("?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<3>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF78, slot: 0, byte_offset: 0, target_rva: 0x3BBE0, target_id: Some("?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<2>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF80, slot: 0, byte_offset: 0, target_rva: 0x3BBC0, target_id: Some("?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<1>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 0, byte_offset: 0, target_rva: 0x3BD80, target_id: Some("?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<0>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 1, byte_offset: 8, target_rva: 0x389A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 2, byte_offset: 16, target_rva: 0x38960, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 3, byte_offset: 24, target_rva: 0x38970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 4, byte_offset: 32, target_rva: 0x38980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 5, byte_offset: 40, target_rva: 0x38990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 6, byte_offset: 48, target_rva: 0x36040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 7, byte_offset: 56, target_rva: 0x35FE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 8, byte_offset: 64, target_rva: 0x35FF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 9, byte_offset: 72, target_rva: 0x36000, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FF88, slot: 10, byte_offset: 80, target_rva: 0x36020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 0, byte_offset: 0, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 1, byte_offset: 8, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 2, byte_offset: 16, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 3, byte_offset: 24, target_rva: 0x4D760, target_id: Some("?Present@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 4, byte_offset: 32, target_rva: 0x208E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 5, byte_offset: 40, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 6, byte_offset: 48, target_rva: 0x48C40, target_id: Some("?CreateSurfaceInternal@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, struct IDXGISwapBufferInternal *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 7, byte_offset: 56, target_rva: 0x47CF0, target_id: Some("?Blt@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@PEBUtagRECT@@1I01PEBUSUBRESOURCE_BLT_MAP@@_KII@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::Blt(struct IDXGIResource *, struct tagRECT const *, struct tagRECT const *, unsigned int, struct IDXGIResource *, struct tagRECT const *, struct SUBRESOURCE_BLT_MAP const *, uint64_t, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 8, byte_offset: 64, target_rva: 0x4E5B0, target_id: Some("?SetDisplayMode@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetDisplayMode(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 9, byte_offset: 72, target_rva: 0x4BCE0, target_id: Some("?GetGammaCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 10, byte_offset: 80, target_rva: 0x4D6B0, target_id: Some("?OpenSharedResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::OpenSharedResource(void *, int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 11, byte_offset: 88, target_rva: 0x4CAE0, target_id: Some("?IsValidScanoutFormat@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJW4DXGI_FORMAT@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::IsValidScanoutFormat(enum DXGI_FORMAT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 12, byte_offset: 96, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 13, byte_offset: 104, target_rva: 0x4BAD0, target_id: Some("?GetContentProtection@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAA?AUDXGI_INTERNAL_CONTENT_PROTECTION@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_CONTENT_PROTECTION __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetContentProtection(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 14, byte_offset: 112, target_rva: 0x4A310, target_id: Some("?CreateTrackedFence@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJ_KPEBU_SECURITY_ATTRIBUTES@@KIPEAPEAUDXGI_INTERNAL_TRACKED_FENCE@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateTrackedFence(uint64_t, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned int, struct DXGI_INTERNAL_TRACKED_FENCE * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 15, byte_offset: 120, target_rva: 0x4EF60, target_id: Some("?WaitTrackedFence@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@_KI@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::WaitTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *, uint64_t, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 16, byte_offset: 128, target_rva: 0x4A380, target_id: Some("?DestroyTrackedFence@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::DestroyTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 17, byte_offset: 136, target_rva: 0x4B260, target_id: Some("?Flush@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::Flush(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 18, byte_offset: 144, target_rva: 0x47990, target_id: Some("?AcquireResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::AcquireResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 19, byte_offset: 152, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 20, byte_offset: 160, target_rva: 0x4BA80, target_id: Some("?GetCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAA?AUDXGI_INTERNAL_DEVICE_CAPS@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_DEVICE_CAPS __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetCaps(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 21, byte_offset: 168, target_rva: 0x4BB00, target_id: Some("?GetDesc@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 22, byte_offset: 176, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 23, byte_offset: 184, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 24, byte_offset: 192, target_rva: 0x47FD0, target_id: Some("?CheckDirectFlipSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAUIDXGIResource@@0PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 25, byte_offset: 200, target_rva: 0x4BC30, target_id: Some("?GetDeviceRemovedReason@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 26, byte_offset: 208, target_rva: 0x4BC50, target_id: Some("?GetFlipExSemaphoreHandle@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetFlipExSemaphoreHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 27, byte_offset: 216, target_rva: 0x208E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 28, byte_offset: 224, target_rva: 0x4AA60, target_id: Some("?EnsureChildDevice@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIAdapter@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::EnsureChildDevice(struct IDXGIAdapter *, enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 29, byte_offset: 232, target_rva: 0x20790, target_id: Some("?GetChildDevice@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAPEAUIDXGIDeviceInternal3@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual struct IDXGIDeviceInternal3* __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetChildDevice(enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 30, byte_offset: 240, target_rva: 0x4BE40, target_id: Some("?GetMultiplaneOverlayCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 31, byte_offset: 248, target_rva: 0x4BE70, target_id: Some("?GetMultiplaneOverlayGroupCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 32, byte_offset: 256, target_rva: 0x20740, target_id: Some("?CheckMultiplaneOverlaySupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 33, byte_offset: 264, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 34, byte_offset: 272, target_rva: 0x4D600, target_id: Some("?OpenSharedResource1@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::OpenSharedResource1(void *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 35, byte_offset: 280, target_rva: 0x20CA0, target_id: Some("?SetPresentPreWaitAndPostSignal@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXI_K0@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPresentPreWaitAndPostSignal(unsigned int, uint64_t, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 36, byte_offset: 288, target_rva: 0x48040, target_id: Some("?CheckPresentDurationSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 37, byte_offset: 296, target_rva: 0x4E380, target_id: Some("?RemoveDevice@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXJ@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::RemoveDevice(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 38, byte_offset: 304, target_rva: 0x4E5F0, target_id: Some("?SetMarkerIfRenderInstrumentationEnabled@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetMarkerIfRenderInstrumentationEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 39, byte_offset: 312, target_rva: 0x4CCF0, target_id: Some("?LogDroppedAPICallIfEnabled@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::LogDroppedAPICallIfEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 40, byte_offset: 320, target_rva: 0x4A3A0, target_id: Some("?DriverSupportsOverlays@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::DriverSupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 41, byte_offset: 328, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 42, byte_offset: 336, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 43, byte_offset: 344, target_rva: 0x20720, target_id: Some("?CheckCompositionColorSpaceSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@01PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckCompositionColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 44, byte_offset: 352, target_rva: 0x20730, target_id: Some("?CheckMultiPlaneOverlayColorSpaceSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXIW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckMultiPlaneOverlayColorSpaceSupport(unsigned int, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 45, byte_offset: 360, target_rva: 0x4CC70, target_id: Some("?IsXBOX@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::IsXBOX(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 46, byte_offset: 368, target_rva: 0x20840, target_id: Some("?GetHardwareProtectionCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAH0@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetHardwareProtectionCaps(int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 47, byte_offset: 376, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x5FFE0, slot: 48, byte_offset: 384, target_rva: 0x4E490, target_id: Some("?ResolveSharedResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::ResolveSharedResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60168, slot: 0, byte_offset: 0, target_rva: 0x4E000, target_id: Some("?QueryInterface@InterfaceAndModuleRef@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl InterfaceAndModuleRef::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60168, slot: 1, byte_offset: 8, target_rva: 0x20710, target_id: Some("?AddRef@InterfaceAndModuleRef@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl InterfaceAndModuleRef::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60168, slot: 2, byte_offset: 16, target_rva: 0x4E280, target_id: Some("?Release@InterfaceAndModuleRef@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl InterfaceAndModuleRef::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60168, slot: 3, byte_offset: 24, target_rva: 0x47950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 0, byte_offset: 0, target_rva: 0x4DFC0, target_id: Some("?QueryInterface@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 1, byte_offset: 8, target_rva: 0x479C0, target_id: Some("?AddRef@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 2, byte_offset: 16, target_rva: 0x4E040, target_id: Some("?Release@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 3, byte_offset: 24, target_rva: 0x4EE70, target_id: Some("?UCAddUse@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 4, byte_offset: 32, target_rva: 0x4EED0, target_id: Some("?UCReleaseUse@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 5, byte_offset: 40, target_rva: 0x1A120, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 6, byte_offset: 48, target_rva: 0x1A120, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 7, byte_offset: 56, target_rva: 0x4EE90, target_id: Some("?UCDestroy@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 8, byte_offset: 64, target_rva: 0x47850, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 9, byte_offset: 72, target_rva: 0x208E0, target_id: Some("?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60188, slot: 10, byte_offset: 80, target_rva: 0x1A120, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 0, byte_offset: 0, target_rva: 0x20AA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 1, byte_offset: 8, target_rva: 0x20620, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 2, byte_offset: 16, target_rva: 0x20B90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 3, byte_offset: 24, target_rva: 0x4E610, target_id: Some("?SetPrivateData@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 4, byte_offset: 32, target_rva: 0x4ECD0, target_id: Some("?SetPrivateDataInterface@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 5, byte_offset: 40, target_rva: 0x4C200, target_id: Some("?GetPrivateData@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 6, byte_offset: 48, target_rva: 0x4C1D0, target_id: Some("?GetParent@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 7, byte_offset: 56, target_rva: 0x4BBF0, target_id: Some("?GetDevice@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 8, byte_offset: 64, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 9, byte_offset: 72, target_rva: 0x208F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 10, byte_offset: 80, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 11, byte_offset: 88, target_rva: 0x208F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 12, byte_offset: 96, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x601E0, slot: 13, byte_offset: 104, target_rva: 0x48BF0, target_id: Some("?CreateSharedHandle@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 0, byte_offset: 0, target_rva: 0x20AB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 1, byte_offset: 8, target_rva: 0x20630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 2, byte_offset: 16, target_rva: 0x20BA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 3, byte_offset: 24, target_rva: 0x20CC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 4, byte_offset: 32, target_rva: 0x20D00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 5, byte_offset: 40, target_rva: 0x208A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 6, byte_offset: 48, target_rva: 0x20860, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 7, byte_offset: 56, target_rva: 0x207F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 8, byte_offset: 64, target_rva: 0x4BB80, target_id: Some("?GetDesc@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 9, byte_offset: 72, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60250, slot: 10, byte_offset: 80, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 0, byte_offset: 0, target_rva: 0x4DFC0, target_id: Some("?QueryInterface@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 1, byte_offset: 8, target_rva: 0x47A30, target_id: Some("?AddRef@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 2, byte_offset: 16, target_rva: 0x4E160, target_id: Some("?Release@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 3, byte_offset: 24, target_rva: 0x20D50, target_id: Some("?UCAddUse@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 4, byte_offset: 32, target_rva: 0x4EF20, target_id: Some("?UCReleaseUse@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 5, byte_offset: 40, target_rva: 0x1A120, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 6, byte_offset: 48, target_rva: 0x1A120, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 7, byte_offset: 56, target_rva: 0x4EEC0, target_id: Some("?UCDestroy@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 8, byte_offset: 64, target_rva: 0x478D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 9, byte_offset: 72, target_rva: 0x208E0, target_id: Some("?LUCCompleteLayerConstruction@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x602A8, slot: 10, byte_offset: 80, target_rva: 0x1A120, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 0, byte_offset: 0, target_rva: 0x20AA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 1, byte_offset: 8, target_rva: 0x206F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 2, byte_offset: 16, target_rva: 0x20C60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 3, byte_offset: 24, target_rva: 0x4E610, target_id: Some("?SetPrivateData@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 4, byte_offset: 32, target_rva: 0x4ECD0, target_id: Some("?SetPrivateDataInterface@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 5, byte_offset: 40, target_rva: 0x4C200, target_id: Some("?GetPrivateData@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 6, byte_offset: 48, target_rva: 0x4C1D0, target_id: Some("?GetParent@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 7, byte_offset: 56, target_rva: 0x4BBF0, target_id: Some("?GetDevice@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 8, byte_offset: 64, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 9, byte_offset: 72, target_rva: 0x208F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 10, byte_offset: 80, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 11, byte_offset: 88, target_rva: 0x208F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 12, byte_offset: 96, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60300, slot: 13, byte_offset: 104, target_rva: 0x48BF0, target_id: Some("?CreateSharedHandle@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60370, slot: 0, byte_offset: 0, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60370, slot: 1, byte_offset: 8, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60370, slot: 2, byte_offset: 16, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60370, slot: 3, byte_offset: 24, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60370, slot: 4, byte_offset: 32, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60370, slot: 5, byte_offset: 40, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60370, slot: 6, byte_offset: 48, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60370, slot: 7, byte_offset: 56, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 0, byte_offset: 0, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 1, byte_offset: 8, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 2, byte_offset: 16, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 3, byte_offset: 24, target_rva: 0x4E610, target_id: Some("?SetPrivateData@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 4, byte_offset: 32, target_rva: 0x4ECD0, target_id: Some("?SetPrivateDataInterface@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 5, byte_offset: 40, target_rva: 0x4C200, target_id: Some("?GetPrivateData@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 6, byte_offset: 48, target_rva: 0x4C1D0, target_id: Some("?GetParent@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 7, byte_offset: 56, target_rva: 0x4BBF0, target_id: Some("?GetDevice@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 8, byte_offset: 64, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 9, byte_offset: 72, target_rva: 0x208F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 10, byte_offset: 80, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 11, byte_offset: 88, target_rva: 0x208F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 12, byte_offset: 96, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x603B0, slot: 13, byte_offset: 104, target_rva: 0x48BF0, target_id: Some("?CreateSharedHandle@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 0, byte_offset: 0, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 1, byte_offset: 8, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 2, byte_offset: 16, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 3, byte_offset: 24, target_rva: 0x20CC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 4, byte_offset: 32, target_rva: 0x20D00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 5, byte_offset: 40, target_rva: 0x208A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 6, byte_offset: 48, target_rva: 0x20860, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 7, byte_offset: 56, target_rva: 0x207F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 8, byte_offset: 64, target_rva: 0x4BB80, target_id: Some("?GetDesc@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 9, byte_offset: 72, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60420, slot: 10, byte_offset: 80, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 0, byte_offset: 0, target_rva: 0x20AB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 1, byte_offset: 8, target_rva: 0x20700, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 2, byte_offset: 16, target_rva: 0x20C70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 3, byte_offset: 24, target_rva: 0x20CC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 4, byte_offset: 32, target_rva: 0x20D00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 5, byte_offset: 40, target_rva: 0x208A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 6, byte_offset: 48, target_rva: 0x20860, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 7, byte_offset: 56, target_rva: 0x207F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 8, byte_offset: 64, target_rva: 0x4BB80, target_id: Some("?GetDesc@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 9, byte_offset: 72, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60478, slot: 10, byte_offset: 80, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 0, byte_offset: 0, target_rva: 0x4DFE0, target_id: Some("?QueryInterface@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl TComObject<class CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 1, byte_offset: 8, target_rva: 0x20DF0, target_id: Some("?AddRef@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl TComObject<class CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 2, byte_offset: 16, target_rva: 0x4E230, target_id: Some("?Release@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl TComObject<class CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 3, byte_offset: 24, target_rva: 0x4D760, target_id: Some("?Present@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 4, byte_offset: 32, target_rva: 0x208E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 5, byte_offset: 40, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 6, byte_offset: 48, target_rva: 0x48C40, target_id: Some("?CreateSurfaceInternal@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, struct IDXGISwapBufferInternal *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 7, byte_offset: 56, target_rva: 0x47CF0, target_id: Some("?Blt@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@PEBUtagRECT@@1I01PEBUSUBRESOURCE_BLT_MAP@@_KII@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::Blt(struct IDXGIResource *, struct tagRECT const *, struct tagRECT const *, unsigned int, struct IDXGIResource *, struct tagRECT const *, struct SUBRESOURCE_BLT_MAP const *, uint64_t, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 8, byte_offset: 64, target_rva: 0x4E5B0, target_id: Some("?SetDisplayMode@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetDisplayMode(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 9, byte_offset: 72, target_rva: 0x4BCE0, target_id: Some("?GetGammaCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 10, byte_offset: 80, target_rva: 0x4D6B0, target_id: Some("?OpenSharedResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::OpenSharedResource(void *, int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 11, byte_offset: 88, target_rva: 0x4CAE0, target_id: Some("?IsValidScanoutFormat@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJW4DXGI_FORMAT@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::IsValidScanoutFormat(enum DXGI_FORMAT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 12, byte_offset: 96, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 13, byte_offset: 104, target_rva: 0x4BAD0, target_id: Some("?GetContentProtection@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAA?AUDXGI_INTERNAL_CONTENT_PROTECTION@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_CONTENT_PROTECTION __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetContentProtection(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 14, byte_offset: 112, target_rva: 0x4A310, target_id: Some("?CreateTrackedFence@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJ_KPEBU_SECURITY_ATTRIBUTES@@KIPEAPEAUDXGI_INTERNAL_TRACKED_FENCE@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateTrackedFence(uint64_t, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned int, struct DXGI_INTERNAL_TRACKED_FENCE * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 15, byte_offset: 120, target_rva: 0x4EF60, target_id: Some("?WaitTrackedFence@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@_KI@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::WaitTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *, uint64_t, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 16, byte_offset: 128, target_rva: 0x4A380, target_id: Some("?DestroyTrackedFence@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::DestroyTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 17, byte_offset: 136, target_rva: 0x4B260, target_id: Some("?Flush@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::Flush(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 18, byte_offset: 144, target_rva: 0x47990, target_id: Some("?AcquireResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::AcquireResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 19, byte_offset: 152, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 20, byte_offset: 160, target_rva: 0x4BA80, target_id: Some("?GetCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAA?AUDXGI_INTERNAL_DEVICE_CAPS@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_DEVICE_CAPS __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetCaps(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 21, byte_offset: 168, target_rva: 0x4BB00, target_id: Some("?GetDesc@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 22, byte_offset: 176, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 23, byte_offset: 184, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 24, byte_offset: 192, target_rva: 0x47FD0, target_id: Some("?CheckDirectFlipSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAUIDXGIResource@@0PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 25, byte_offset: 200, target_rva: 0x4BC30, target_id: Some("?GetDeviceRemovedReason@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 26, byte_offset: 208, target_rva: 0x4BC50, target_id: Some("?GetFlipExSemaphoreHandle@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetFlipExSemaphoreHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 27, byte_offset: 216, target_rva: 0x208E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 28, byte_offset: 224, target_rva: 0x4AA60, target_id: Some("?EnsureChildDevice@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIAdapter@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::EnsureChildDevice(struct IDXGIAdapter *, enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 29, byte_offset: 232, target_rva: 0x20790, target_id: Some("?GetChildDevice@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAPEAUIDXGIDeviceInternal3@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual struct IDXGIDeviceInternal3* __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetChildDevice(enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 30, byte_offset: 240, target_rva: 0x4BE40, target_id: Some("?GetMultiplaneOverlayCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 31, byte_offset: 248, target_rva: 0x4BE70, target_id: Some("?GetMultiplaneOverlayGroupCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 32, byte_offset: 256, target_rva: 0x20740, target_id: Some("?CheckMultiplaneOverlaySupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 33, byte_offset: 264, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 34, byte_offset: 272, target_rva: 0x4D600, target_id: Some("?OpenSharedResource1@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::OpenSharedResource1(void *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 35, byte_offset: 280, target_rva: 0x20CA0, target_id: Some("?SetPresentPreWaitAndPostSignal@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXI_K0@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPresentPreWaitAndPostSignal(unsigned int, uint64_t, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 36, byte_offset: 288, target_rva: 0x48040, target_id: Some("?CheckPresentDurationSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 37, byte_offset: 296, target_rva: 0x4E380, target_id: Some("?RemoveDevice@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXJ@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::RemoveDevice(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 38, byte_offset: 304, target_rva: 0x4E5F0, target_id: Some("?SetMarkerIfRenderInstrumentationEnabled@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetMarkerIfRenderInstrumentationEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 39, byte_offset: 312, target_rva: 0x4CCF0, target_id: Some("?LogDroppedAPICallIfEnabled@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::LogDroppedAPICallIfEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 40, byte_offset: 320, target_rva: 0x4A3A0, target_id: Some("?DriverSupportsOverlays@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::DriverSupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 41, byte_offset: 328, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 42, byte_offset: 336, target_rva: 0x207C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 43, byte_offset: 344, target_rva: 0x20720, target_id: Some("?CheckCompositionColorSpaceSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@01PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckCompositionColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 44, byte_offset: 352, target_rva: 0x20730, target_id: Some("?CheckMultiPlaneOverlayColorSpaceSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXIW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckMultiPlaneOverlayColorSpaceSupport(unsigned int, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 45, byte_offset: 360, target_rva: 0x4CC70, target_id: Some("?IsXBOX@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::IsXBOX(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 46, byte_offset: 368, target_rva: 0x20840, target_id: Some("?GetHardwareProtectionCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAH0@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetHardwareProtectionCaps(int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 47, byte_offset: 376, target_rva: 0x1A120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 48, byte_offset: 384, target_rva: 0x4E490, target_id: Some("?ResolveSharedResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::ResolveSharedResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60560, slot: 49, byte_offset: 392, target_rva: 0x47910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x607A0, slot: 0, byte_offset: 0, target_rva: 0x20A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x607A0, slot: 1, byte_offset: 8, target_rva: 0x20650, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x607A0, slot: 2, byte_offset: 16, target_rva: 0x20BC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x607A0, slot: 3, byte_offset: 24, target_rva: 0x353D0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x607A0, slot: 4, byte_offset: 32, target_rva: 0x35830, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x607C8, slot: 0, byte_offset: 0, target_rva: 0x209F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x607C8, slot: 1, byte_offset: 8, target_rva: 0x20640, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x607C8, slot: 2, byte_offset: 16, target_rva: 0x20BB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x607C8, slot: 3, byte_offset: 24, target_rva: 0x20D40, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x607C8, slot: 4, byte_offset: 32, target_rva: 0x4EEF0, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x607C8, slot: 5, byte_offset: 40, target_rva: 0x14AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x607C8, slot: 6, byte_offset: 48, target_rva: 0x315C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x607C8, slot: 7, byte_offset: 56, target_rva: 0x4EEC0, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x607C8, slot: 8, byte_offset: 64, target_rva: 0x59980, target_id: Some("?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 0, byte_offset: 0, target_rva: 0x4DFA0, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 1, byte_offset: 8, target_rva: 0x479E0, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 2, byte_offset: 16, target_rva: 0x4E060, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 3, byte_offset: 24, target_rva: 0x4E6A0, target_id: Some("?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIUseCountedObjectImpl<struct ILockOwner, struct IDXGIIndirectSwapChain>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 4, byte_offset: 32, target_rva: 0x4ED20, target_id: Some("?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIUseCountedObjectImpl<struct ILockOwner, struct IDXGIIndirectSwapChain>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 5, byte_offset: 40, target_rva: 0x4C2A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 6, byte_offset: 48, target_rva: 0x4BC10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 7, byte_offset: 56, target_rva: 0x1D3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 8, byte_offset: 64, target_rva: 0x1D330, target_id: Some("?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseBuffer(unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 9, byte_offset: 72, target_rva: 0x59650, target_id: Some("?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseAndAcquireBuffer(unsigned int, void *, unsigned int *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 10, byte_offset: 80, target_rva: 0x59120, target_id: Some("?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::GetMetaData(unsigned int, void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 11, byte_offset: 88, target_rva: 0x59100, target_id: Some("?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::GetGlobalMetaData(unsigned int, void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 12, byte_offset: 96, target_rva: 0x59800, target_id: Some("?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::SetGlobalMetaData(unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 13, byte_offset: 104, target_rva: 0x4BC10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 14, byte_offset: 112, target_rva: 0x47890, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 15, byte_offset: 120, target_rva: 0x208E0, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60810, slot: 16, byte_offset: 128, target_rva: 0x1A120, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60898, slot: 0, byte_offset: 0, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60898, slot: 1, byte_offset: 8, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60898, slot: 2, byte_offset: 16, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60898, slot: 3, byte_offset: 24, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60898, slot: 4, byte_offset: 32, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60898, slot: 5, byte_offset: 40, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60898, slot: 6, byte_offset: 48, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60898, slot: 7, byte_offset: 56, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60898, slot: 8, byte_offset: 64, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x608E0, slot: 0, byte_offset: 0, target_rva: 0x20DD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x608E0, slot: 1, byte_offset: 8, target_rva: 0x20490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x608E0, slot: 2, byte_offset: 16, target_rva: 0x20DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x608E0, slot: 3, byte_offset: 24, target_rva: 0x353D0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x608E0, slot: 4, byte_offset: 32, target_rva: 0x35830, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60908, slot: 0, byte_offset: 0, target_rva: 0x595C0, target_id: Some("?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGILightweightDevice>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60908, slot: 1, byte_offset: 8, target_rva: 0x20580, target_id: Some("?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60908, slot: 2, byte_offset: 16, target_rva: 0x595E0, target_id: Some("?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60908, slot: 3, byte_offset: 24, target_rva: 0x4E6C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60908, slot: 4, byte_offset: 32, target_rva: 0x598D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60908, slot: 5, byte_offset: 40, target_rva: 0x40CB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60908, slot: 6, byte_offset: 48, target_rva: 0x20DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60908, slot: 7, byte_offset: 56, target_rva: 0x59050, target_id: Some("?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60908, slot: 8, byte_offset: 64, target_rva: 0x20DB0, target_id: Some("?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60908, slot: 9, byte_offset: 72, target_rva: 0x587D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60958, slot: 0, byte_offset: 0, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60958, slot: 1, byte_offset: 8, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60958, slot: 2, byte_offset: 16, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60958, slot: 3, byte_offset: 24, target_rva: 0x353D0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60958, slot: 4, byte_offset: 32, target_rva: 0x35830, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60980, slot: 0, byte_offset: 0, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60980, slot: 1, byte_offset: 8, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60980, slot: 2, byte_offset: 16, target_rva: 0x1E2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60980, slot: 3, byte_offset: 24, target_rva: 0x4E6C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60980, slot: 4, byte_offset: 32, target_rva: 0x598D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60980, slot: 5, byte_offset: 40, target_rva: 0x40CB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60980, slot: 6, byte_offset: 48, target_rva: 0x20DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60980, slot: 7, byte_offset: 56, target_rva: 0x59050, target_id: Some("?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60980, slot: 8, byte_offset: 64, target_rva: 0x20DB0, target_id: Some("?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60A78, slot: 0, byte_offset: 0, target_rva: 0x5AF90, target_id: Some("?QueryInterface@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGI2Enumeration>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60A78, slot: 1, byte_offset: 8, target_rva: 0x20DF0, target_id: Some("?AddRef@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Enumeration>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60A78, slot: 2, byte_offset: 16, target_rva: 0x5B040, target_id: Some("?Release@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Enumeration>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60A78, slot: 3, byte_offset: 24, target_rva: 0x5ABB0, target_id: Some("?GetCount@CDXGI2Enumeration@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGI2Enumeration::GetCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60A78, slot: 4, byte_offset: 32, target_rva: 0x5ABE0, target_id: Some("?GetItem@CDXGI2Enumeration@@UEAAJIPEAPEAUIDXGI2PreviewDisplay@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Enumeration::GetItem(unsigned int, struct IDXGI2PreviewDisplay * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60A78, slot: 5, byte_offset: 40, target_rva: 0x5A240, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60AA8, slot: 0, byte_offset: 0, target_rva: 0x5AF70, target_id: Some("?QueryInterface@?$CComObject@VCDXGI2Display@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGI2Display>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AA8, slot: 1, byte_offset: 8, target_rva: 0x20DF0, target_id: Some("?AddRef@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Display>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AA8, slot: 2, byte_offset: 16, target_rva: 0x5AFD0, target_id: Some("?Release@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Display>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AA8, slot: 3, byte_offset: 24, target_rva: 0x20E00, target_id: Some("?GetDesc@CDXGI2Display@@UEAAJPEAUDXGI2_PREVIEW_DISPLAY_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Display::GetDesc(struct DXGI2_PREVIEW_DISPLAY_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AA8, slot: 4, byte_offset: 32, target_rva: 0x5B210, target_id: Some("?WaitForVBlank@CDXGI2Display@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGI2Display::WaitForVBlank(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AA8, slot: 5, byte_offset: 40, target_rva: 0x5AC90, target_id: Some("?GetPowerState@CDXGI2Display@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGI2Display::GetPowerState(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AA8, slot: 6, byte_offset: 48, target_rva: 0x5A200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x60AE0, slot: 0, byte_offset: 0, target_rva: 0x5AFB0, target_id: Some("?QueryInterface@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGI2Factory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AE0, slot: 1, byte_offset: 8, target_rva: 0x20DF0, target_id: Some("?AddRef@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Factory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AE0, slot: 2, byte_offset: 16, target_rva: 0x5B040, target_id: Some("?Release@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGI2Factory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AE0, slot: 3, byte_offset: 24, target_rva: 0x5A310, target_id: Some("?CreateDisplayEnumeration@CDXGI2Factory@@UEAAJIPEAPEAUIDXGI2PreviewDisplayEnumeration@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Factory::CreateDisplayEnumeration(unsigned int, struct IDXGI2PreviewDisplayEnumeration * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AE0, slot: 4, byte_offset: 32, target_rva: 0x5A370, target_id: Some("?CreateDisplaySwapChain@CDXGI2Factory@@UEAAJPEAUIUnknown@@PEAUIDXGI2PreviewDisplay@@PEBUDXGI2_PREVIEW_SWAPCHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGI2Factory::CreateDisplaySwapChain(struct IUnknown *, struct IDXGI2PreviewDisplay *, struct DXGI2_PREVIEW_SWAPCHAIN_DESC const *, struct IDXGISwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x60AE0, slot: 5, byte_offset: 40, target_rva: 0x5A280, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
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

/// Slot 0: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChain>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGISwapChain4_vslot_2_Release(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGISwapChain4_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CDXGISwapChain::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 6: public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 14: public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_14_ResizeTarget(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_16_GetFrameStatistics(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_19_GetFullscreenDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_20_GetHwnd(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_21_GetCoreWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 23: public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_23_IsTemporaryMonoSupported(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 25: public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_25_SetBackgroundColor(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_26_GetBackgroundColor(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_28_GetRotation(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_29_SetSourceSize(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_30_GetSourceSize(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_32_GetMaximumFrameLatency(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_35_GetMatrixTransform(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_36_GetCurrentBackBufferIndex(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 41: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_41_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 41) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 42: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChain>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_42_LUCCompleteLayerConstruction(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 42) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 43: public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChain>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_43_LUCBeginLayerDestruction(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 43) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 3: public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 18: public: virtual long __cdecl CDXGISwapChain::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_18_CheckDirectFlipSupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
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

/// Slot 4: public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsTest(struct DXGI_FRAME_STATISTICS_TEST *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_4_GetFrameStatisticsTest(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual void __cdecl CDXGISwapChain::EmulateXBOXBehavior(int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_5_EmulateXBOXBehavior(this: *mut c_void, p0: i32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> () = unsafe { core::mem::transmute(target) };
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

/// Slot 3: public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback_2(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactory5_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIFactory5_vslot_2_Release(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIFactory5_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_9_GetWindowAssociation(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_10_CreateSwapChain(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_13_IsCurrent(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_14_IsWindowedStereoEnabled(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_15_CreateSwapChainForHwnd(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_16_CreateSwapChainForCoreWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_17_GetSharedResourceAdapterLuid(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_18_RegisterStereoStatusWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_20_UnregisterStereoStatus(this: *mut c_void, p0: u32) -> () {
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
pub unsafe fn IDXGIFactory5_vslot_21_RegisterOcclusionStatusWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_25_GetCreationFlags(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIFactory5_vslot_27_EnumWarpAdapter(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory5_vslot_29_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 5: public: virtual long __cdecl CDXGIOutput::FindClosestMatchingModeFromDesktop(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDWM_vslot_5_FindClosestMatchingModeFromDesktop(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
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

/// Slot 3: public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback_3(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput5_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIOutput5_vslot_2_Release(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIOutput5_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_9_FindClosestMatchingMode(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_11_TakeOwnership(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_12_ReleaseOwnership(this: *mut c_void) -> () {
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
pub unsafe fn IDXGIOutput5_vslot_13_GetGammaControlCapabilities(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_14_SetGammaControl(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_15_GetGammaControl(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_16_SetDisplaySurface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_17_GetDisplaySurfaceData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_18_GetFrameStatistics(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_20_FindClosestMatchingMode1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_21_GetDisplaySurfaceData1(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_22_DuplicateOutput(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_23_SupportsOverlays(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGIOutput5_vslot_26_DuplicateOutput1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 31: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput5_vslot_31_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 3: public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback_4(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback_4(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIAdapter>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter3_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIAdapter3_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIAdapter3_vslot_2_Release(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIAdapter3_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIAdapter3_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 13: public: virtual void __cdecl CDXGIAdapter::UnregisterHardwareContentProtectionTeardownStatus(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter3_vslot_13_UnregisterHardwareContentProtectionTeardownStatus(this: *mut c_void, p0: u32) -> () {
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
pub unsafe fn IDXGIAdapter3_vslot_16_RegisterVideoMemoryBudgetChangeNotificationEvent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIAdapter3_vslot_17_UnregisterVideoMemoryBudgetChangeNotification(this: *mut c_void, p0: u32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 23: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter3_vslot_23_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 1: protected: virtual bool __cdecl ThreadAffinitizedWorkerThread<enum ProxyWindowCommands>::ShouldExitThread(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands_vslot_1_ShouldExitThread(this: *mut c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: protected: virtual bool __cdecl ThreadAffinitizedWorkerThread<enum MUTEX_COMMANDS>::ShouldExitThread(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_vslot_1_ShouldExitThread(this: *mut c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 1: public: virtual bool __cdecl ProxyWindow::ShouldExitThread(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ProxyWindow_vslot_1_ShouldExitThread(this: *mut c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__logic_error_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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
pub unsafe fn std__logic_error_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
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
pub unsafe fn std__out_of_range_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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
pub unsafe fn std__out_of_range_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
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

/// Slot 0: public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::TakeLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComObject_class_CDXGIOutputDuplication_vslot_0_TakeLock(this: *mut c_void) -> () {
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
pub unsafe fn ATL__CComObject_class_CDXGIOutputDuplication_vslot_1_ReleaseLock(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback_5(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback_5(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDuplication_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDuplication_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIOutputDuplication_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual long __cdecl CDXGIOutputDuplication::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDuplication_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDuplication_vslot_7_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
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
pub unsafe fn IDXGIOutputDuplication_vslot_8_AcquireNextFrame(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDuplication_vslot_9_GetFrameDirtyRects(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDuplication_vslot_10_GetFrameMoveRects(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDuplication_vslot_11_GetFramePointerShape(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDuplication_vslot_12_MapDesktopSurface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDuplication_vslot_13_UnMapDesktopSurface(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDuplication_vslot_14_ReleaseFrame(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDuplication_vslot_15_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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

/// Slot 3: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_3_Present(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 6: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, struct IDXGISwapBufferInternal *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_6_CreateSurfaceInternal(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9) }
}

/// Slot 8: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetDisplayMode(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_8_SetDisplayMode(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_9_GetGammaCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::OpenSharedResource(void *, int, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_10_OpenSharedResource(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 16: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::DestroyTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_16_DestroyTrackedFence(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 17: public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::Flush(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_17_Flush(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::AcquireResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_18_AcquireResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_21_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 24: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_24_CheckDirectFlipSupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 25: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDeviceRemovedReason(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_25_GetDeviceRemovedReason(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 26: public: virtual void * __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetFlipExSemaphoreHandle(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_26_GetFlipExSemaphoreHandle(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 30: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_30_GetMultiplaneOverlayCaps(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 31: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_31_GetMultiplaneOverlayGroupCaps(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 32: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_32_CheckMultiplaneOverlaySupport(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 34: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::OpenSharedResource1(void *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_34_OpenSharedResource1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 36: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_36_CheckPresentDurationSupport(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 37: public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::RemoveDevice(long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_37_RemoveDevice(this: *mut c_void, p0: i32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 37) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 40: public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::DriverSupportsOverlays(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_40_DriverSupportsOverlays(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 40) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 45: public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::IsXBOX(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_45_IsXBOX(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 45) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 46: public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetHardwareProtectionCaps(int *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_46_GetHardwareProtectionCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 46) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 48: public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::ResolveSharedResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_48_ResolveSharedResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 48) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 0: public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::QueryInterface(struct _GUID const &, void * *)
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

/// Slot 1: public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::AddRef(void)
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

/// Slot 2: public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::Release(void)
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

/// Slot 3: public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCAddUse(void)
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

/// Slot 4: public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCReleaseUse(void)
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

/// Slot 5: public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)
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

/// Slot 6: public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)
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

/// Slot 7: public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCDestroy(void)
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

/// Slot 9: public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCCompleteLayerConstruction(void)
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

/// Slot 10: public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)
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

/// Slot 3: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateData(struct _GUID const &, unsigned int, void const *)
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

/// Slot 4: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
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

/// Slot 5: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetPrivateData(struct _GUID const &, unsigned int *, void *)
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

/// Slot 6: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetParent(struct _GUID const &, void * *)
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

/// Slot 7: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDevice(struct _GUID const &, void * *)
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

/// Slot 13: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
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

/// Slot 8: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDesc(struct DXGI_SURFACE_DESC *)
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

/// Slot 0: public: virtual long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::QueryInterface(struct _GUID const &, void * *)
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

/// Slot 1: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::AddRef(void)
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

/// Slot 2: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::Release(void)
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

/// Slot 3: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCAddUse(void)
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

/// Slot 4: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCReleaseUse(void)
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

/// Slot 5: public: virtual void __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)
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

/// Slot 6: public: virtual void __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)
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

/// Slot 7: public: virtual void __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::UCDestroy(void)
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

/// Slot 9: public: virtual long __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCCompleteLayerConstruction(void)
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

/// Slot 10: public: virtual void __cdecl CUseCountedObject<class CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::LUCBeginLayerDestruction(void)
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

/// Slot 3: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateData(struct _GUID const &, unsigned int, void const *)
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

/// Slot 4: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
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

/// Slot 5: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetPrivateData(struct _GUID const &, unsigned int *, void *)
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

/// Slot 6: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetParent(struct _GUID const &, void * *)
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

/// Slot 7: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDevice(struct _GUID const &, void * *)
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

/// Slot 13: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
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

/// Slot 3: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateData(struct _GUID const &, unsigned int, void const *)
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

/// Slot 4: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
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

/// Slot 5: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetPrivateData(struct _GUID const &, unsigned int *, void *)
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

/// Slot 6: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetParent(struct _GUID const &, void * *)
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

/// Slot 7: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDevice(struct _GUID const &, void * *)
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

/// Slot 13: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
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

/// Slot 8: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDesc(struct DXGI_SURFACE_DESC *)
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

/// Slot 8: public: virtual long __cdecl CD3D12ResourceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDesc(struct DXGI_SURFACE_DESC *)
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

/// Slot 0: public: virtual long __cdecl TComObject<class CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl TComObject<class CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl TComObject<class CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList> >::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_3_Present(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 6: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, struct IDXGISwapBufferInternal *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_6_CreateSurfaceInternal(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9) }
}

/// Slot 8: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::SetDisplayMode(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_8_SetDisplayMode(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_9_GetGammaCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::OpenSharedResource(void *, int, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_10_OpenSharedResource(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 16: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::DestroyTrackedFence(struct DXGI_INTERNAL_TRACKED_FENCE *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_16_DestroyTrackedFence(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 17: public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::Flush(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_17_Flush(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::AcquireResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_18_AcquireResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_21_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 24: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_24_CheckDirectFlipSupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 25: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetDeviceRemovedReason(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_25_GetDeviceRemovedReason(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 26: public: virtual void * __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetFlipExSemaphoreHandle(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_26_GetFlipExSemaphoreHandle(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 30: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_30_GetMultiplaneOverlayCaps(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 31: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_31_GetMultiplaneOverlayGroupCaps(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 32: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_32_CheckMultiplaneOverlaySupport(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 34: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::OpenSharedResource1(void *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_34_OpenSharedResource1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 36: public: virtual long __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_36_CheckPresentDurationSupport(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 37: public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::RemoveDevice(long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_37_RemoveDevice(this: *mut c_void, p0: i32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 37) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 40: public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::DriverSupportsOverlays(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_40_DriverSupportsOverlays(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 40) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 45: public: virtual int __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::IsXBOX(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_45_IsXBOX(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 45) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 46: public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::GetHardwareProtectionCaps(int *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_46_GetHardwareProtectionCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 46) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 48: public: virtual void __cdecl CD3D12DeviceTemplate<struct ID3D12Device, struct ID3D12DeviceTest, struct ID3D12GraphicsCommandList>::ResolveSharedResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_48_ResolveSharedResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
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
pub unsafe fn TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D12GraphicsCommandList_vslot_49_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 49) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback_6(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback_6(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 3: public: virtual long __cdecl CDXGIUseCountedObjectImpl<struct ILockOwner, struct IDXGIIndirectSwapChain>::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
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

/// Slot 3: public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback_7(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback_7(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGILightweightDevice>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGILightweightDevice_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGILightweightDevice_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGILightweightDevice_vslot_2_Release(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGILightweightDevice_vslot_7_GetDeviceRemovedReason(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGILightweightDevice_vslot_8_GetKernelContextHandle(this: *mut c_void) -> *mut ::core::ffi::c_void {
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
pub unsafe fn IDXGILightweightDevice_vslot_9_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback_8(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback_8(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGILightweightDevice_vslot_7_GetDeviceRemovedReason_2(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGILightweightDevice_vslot_8_GetKernelContextHandle_2(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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
