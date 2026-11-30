//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const std::_System_error_category::`vftable'", rva: 0x74030, first_slot: 0, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::_Iostream_error_category::`vftable'", rva: 0x74060, first_slot: 6, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDXGITelemetryHelper::`vftable'", rva: 0x74090, first_slot: 12, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const std::_Generic_error_category::`vftable'", rva: 0x74098, first_slot: 13, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const std::error_category::`vftable'", rva: 0x741D8, first_slot: 19, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CTelemetryHelper::`vftable'", rva: 0x74208, first_slot: 25, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const wistd::_Func_base<bool, void *, uint64_t, void *, uint64_t, unsigned int, struct wistd::_Nil, struct wistd::_Nil>::`vftable'", rva: 0x74210, first_slot: 26, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainTest'}", rva: 0x74240, first_slot: 32, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGIDecodeSwapChain'}", rva: 0x74290, first_slot: 42, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainInternal'}", rva: 0x742F0, first_slot: 54, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainMedia'}", rva: 0x74320, first_slot: 60, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainPartner'}", rva: 0x74350, first_slot: 66, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainXAML'}", rva: 0x743B0, first_slot: 78, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainDWM1'}", rva: 0x743F0, first_slot: 86, slot_count: 33, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `CDestructionNotifier'}", rva: 0x744F8, first_slot: 119, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IUseCounted2'}", rva: 0x74520, first_slot: 124, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChain4'}", rva: 0x74568, first_slot: 133, slot_count: 46, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainTest'}", rva: 0x746D8, first_slot: 179, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGIDecodeSwapChain'}", rva: 0x74728, first_slot: 189, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainInternal'}", rva: 0x74788, first_slot: 201, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainMedia'}", rva: 0x747B8, first_slot: 207, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainPartner'}", rva: 0x747E8, first_slot: 213, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainXAML'}", rva: 0x74848, first_slot: 225, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainDWM1'}", rva: 0x74888, first_slot: 233, slot_count: 33, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `CDestructionNotifier'}", rva: 0x74990, first_slot: 266, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IUseCounted2'}", rva: 0x749B8, first_slot: 271, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChainApplicationClass::`vftable'{for `IDXGISwapChain4'}", rva: 0x74A00, first_slot: 280, slot_count: 43, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainTest'}", rva: 0x74B58, first_slot: 323, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGIDecodeSwapChain'}", rva: 0x74BA8, first_slot: 333, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainInternal'}", rva: 0x74C08, first_slot: 345, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainMedia'}", rva: 0x74C38, first_slot: 351, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainPartner'}", rva: 0x74C68, first_slot: 357, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainXAML'}", rva: 0x74CC8, first_slot: 369, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainDWM1'}", rva: 0x74D08, first_slot: 377, slot_count: 33, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `CDestructionNotifier'}", rva: 0x74E10, first_slot: 410, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IUseCounted2'}", rva: 0x74E38, first_slot: 415, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChain4'}", rva: 0x74E80, first_slot: 424, slot_count: 46, confidence: "likely" },
    VTableInfo { name: "const ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::`vftable'", rva: 0x74FF0, first_slot: 470, slot_count: 33, confidence: "likely" },
    VTableInfo { name: "const ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::`vftable'", rva: 0x750F8, first_slot: 503, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::`vftable'", rva: 0x75110, first_slot: 506, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const ThreadAffinitizedWorkerThread<enum MUTEX_COMMANDS>::`vftable'", rva: 0x75128, first_slot: 509, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CModule::`vftable'", rva: 0x75138, first_slot: 511, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDXGIMutexInSeparateThread::`vftable'", rva: 0x75168, first_slot: 517, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutputPartner'}", rva: 0x75178, first_slot: 519, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutputDWM'}", rva: 0x75198, first_slot: 523, slot_count: 13, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `CLockedIndirectFactoryChild<class CDXGIAdapter>'}", rva: 0x75200, first_slot: 536, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `CDestructionNotifier'}", rva: 0x75210, first_slot: 538, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutput6'}", rva: 0x75238, first_slot: 543, slot_count: 35, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `CLockedObject'}", rva: 0x75350, first_slot: 578, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `ILockOwner'}", rva: 0x75360, first_slot: 580, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryTest'}", rva: 0x75390, first_slot: 586, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryPartner'}", rva: 0x753B0, first_slot: 590, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIDisplayControl'}", rva: 0x753E8, first_slot: 597, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIDebugProducer'}", rva: 0x75410, first_slot: 602, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryDWM'}", rva: 0x75440, first_slot: 608, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryDWM2'}", rva: 0x75460, first_slot: 612, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryMedia'}", rva: 0x754A8, first_slot: 621, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryInternal'}", rva: 0x754D0, first_slot: 626, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `CDestructionNotifier'}", rva: 0x75500, first_slot: 632, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactory7'}", rva: 0x75528, first_slot: 637, slot_count: 33, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapterPartner'}", rva: 0x75630, first_slot: 670, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapterDWM'}", rva: 0x75650, first_slot: 674, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapterInternal2'}", rva: 0x75680, first_slot: 680, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `CLockedFactoryChild'}", rva: 0x756F0, first_slot: 694, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `CDestructionNotifier'}", rva: 0x75700, first_slot: 696, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapter4'}", rva: 0x75728, first_slot: 701, slot_count: 25, confidence: "likely" },
    VTableInfo { name: "const CDXGKernelEnumeration::`vftable'", rva: 0x757F0, first_slot: 726, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ProxyWindow::`vftable'", rva: 0x775A8, first_slot: 731, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChain4'}", rva: 0x775B8, first_slot: 733, slot_count: 42, confidence: "likely" },
    VTableInfo { name: "const std::length_error::`vftable'", rva: 0x77708, first_slot: 775, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const type_info::`vftable'", rva: 0x780D0, first_slot: 777, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CSourceBits::`vftable'", rva: 0x782E8, first_slot: 778, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const std::bad_alloc::`vftable'", rva: 0x78310, first_slot: 783, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIHMDEmulatedOutput>::`vftable'{for `CLockedIndirectFactoryChild<class CDXGIAdapter>'}", rva: 0x79088, first_slot: 785, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CLockedObject::`vftable'", rva: 0x79098, first_slot: 787, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CLockedFactoryChild::`vftable'", rva: 0x790A8, first_slot: 789, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CPublicUseCountWatcher::`vftable'", rva: 0x790B8, first_slot: 791, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const wil::ResultException::`vftable'", rva: 0x79148, first_slot: 800, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'", rva: 0x79158, first_slot: 802, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIHMDEmulatedOutput>::`vftable'{for `IDXGIOutputPartner'}", rva: 0x79168, first_slot: 804, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIHMDEmulatedOutput>::`vftable'{for `IDXGIOutputDWM'}", rva: 0x79188, first_slot: 808, slot_count: 13, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIHMDEmulatedOutput>::`vftable'{for `CDestructionNotifier'}", rva: 0x791F0, first_slot: 821, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIHMDEmulatedOutput>::`vftable'{for `IDXGIOutput6'}", rva: 0x79218, first_slot: 826, slot_count: 35, confidence: "likely" },
    VTableInfo { name: "const _com_error::`vftable'", rva: 0x79360, first_slot: 861, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'{for `CDestructionNotifier'}", rva: 0x79368, first_slot: 862, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'{for `IDXGIOutputDuplication'}", rva: 0x79390, first_slot: 867, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const CSourceBitsDIBSection::`vftable'", rva: 0x79458, first_slot: 883, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CSourceBitsExistingDXGISurface::`vftable'", rva: 0x79480, first_slot: 888, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<4>::`vftable'", rva: 0x794A8, first_slot: 893, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<3>::`vftable'", rva: 0x794B0, first_slot: 894, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<2>::`vftable'", rva: 0x794B8, first_slot: 895, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<1>::`vftable'", rva: 0x794C0, first_slot: 896, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<0>::`vftable'", rva: 0x794C8, first_slot: 897, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::FtmBase::`vftable'", rva: 0x79520, first_slot: 908, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>::`vftable'", rva: 0x79568, first_slot: 917, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, struct Microsoft::WRL::Details::ImplementsMarker<class Microsoft::WRL::FtmBase> >'}", rva: 0x79588, first_slot: 921, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::`vftable'{for `Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>'}", rva: 0x795D0, first_slot: 930, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `CDestructionNotifier'}", rva: 0x79680, first_slot: 940, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `IUseCounted2'}", rva: 0x796A8, first_slot: 945, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `IDXGIIndirectSwapChain'}", rva: 0x796F0, first_slot: 954, slot_count: 20, confidence: "likely" },
    VTableInfo { name: "const TComObject<class CD3D12Device>::`vftable'{for `IDXGIDeviceInternal3'}", rva: 0x79790, first_slot: 974, slot_count: 51, confidence: "likely" },
    VTableInfo { name: "const TComObject<class CD3D12Device>::`vftable'{for `ID3D12LifetimeOwner'}", rva: 0x79928, first_slot: 1025, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const TComObject<class CD3D12Device>::`vftable'{for `ID3D12SwapChainAssistant'}", rva: 0x79948, first_slot: 1029, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const IDXGILightweightDevice::`vftable'", rva: 0x799E0, first_slot: 1036, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGILightweightDevice>::`vftable'{for `CDestructionNotifier'}", rva: 0x79A28, first_slot: 1045, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGILightweightDevice>::`vftable'{for `IDXGILightweightDevice'}", rva: 0x79A50, first_slot: 1050, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CDXGILightweightDevice::`vftable'{for `CDestructionNotifier'}", rva: 0x79AA0, first_slot: 1060, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CDXGILightweightDevice::`vftable'{for `IDXGILightweightDevice'}", rva: 0x79AC8, first_slot: 1065, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Fence>::`vftable'{for `IDXGIFenceInternal'}", rva: 0x79BB8, first_slot: 1074, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Fence>::`vftable'{for `IUseCounted'}", rva: 0x79BD8, first_slot: 1078, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResourceInternal2'}", rva: 0x79C30, first_slot: 1089, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGISurface'}", rva: 0x79C78, first_slot: 1098, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResource1'}", rva: 0x79CD0, first_slot: 1109, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IUseCounted'}", rva: 0x79D40, first_slot: 1123, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResourceInternal2'}", rva: 0x79E60, first_slot: 1134, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGISurface'}", rva: 0x79EA8, first_slot: 1143, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResource1'}", rva: 0x79F00, first_slot: 1154, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IUseCounted'}", rva: 0x79F70, first_slot: 1168, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CD3D12Device::`vftable'{for `ID3D12SwapChainAssistant'}", rva: 0x79FC8, first_slot: 1179, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const CD3D12Device::`vftable'{for `ID3D12LifetimeOwner'}", rva: 0x7A000, first_slot: 1186, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CD3D12Device::`vftable'{for `IDXGIDeviceInternal3'}", rva: 0x7A020, first_slot: 1190, slot_count: 50, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IDXGIResourceInternal2'}", rva: 0x7A1B0, first_slot: 1240, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IDXGISurface'}", rva: 0x7A1F8, first_slot: 1249, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IDXGIResource1'}", rva: 0x7A250, first_slot: 1260, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CD3D12Fence::`vftable'{for `IUseCounted'}", rva: 0x7A2C0, first_slot: 1274, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CD3D12Fence::`vftable'{for `IDXGIFenceInternal'}", rva: 0x7A300, first_slot: 1282, slot_count: 4, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0x74030, slot: 0, byte_offset: 0, target_rva: 0x3DF70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74030, slot: 1, byte_offset: 8, target_rva: 0x40A20, target_id: Some("?name@_System_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_System_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74030, slot: 2, byte_offset: 16, target_rva: 0x409C0, target_id: Some("?message@_System_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_System_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74030, slot: 3, byte_offset: 24, target_rva: 0x40760, target_id: Some("?default_error_condition@_System_error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::_System_error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74030, slot: 4, byte_offset: 32, target_rva: 0x407D0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74030, slot: 5, byte_offset: 40, target_rva: 0x407F0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74060, slot: 0, byte_offset: 0, target_rva: 0x3DF70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74060, slot: 1, byte_offset: 8, target_rva: 0x40A10, target_id: Some("?name@_Iostream_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_Iostream_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74060, slot: 2, byte_offset: 16, target_rva: 0x40980, target_id: Some("?message@_Iostream_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_Iostream_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74060, slot: 3, byte_offset: 24, target_rva: 0x407B0, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74060, slot: 4, byte_offset: 32, target_rva: 0x407D0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74060, slot: 5, byte_offset: 40, target_rva: 0x407F0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74090, slot: 0, byte_offset: 0, target_rva: 0x6DA90, target_id: Some("?Register@CDXGITelemetryHelper@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGITelemetryHelper::Register(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74098, slot: 0, byte_offset: 0, target_rva: 0x3DF70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74098, slot: 1, byte_offset: 8, target_rva: 0x40A00, target_id: Some("?name@_Generic_error_category@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::_Generic_error_category::name(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74098, slot: 2, byte_offset: 16, target_rva: 0x40940, target_id: Some("?message@_Generic_error_category@std@@UEBA?AV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@2@H@Z"), target_name: Some("public: virtual class std::basic_string<char, struct std::char_traits<char>, class std::allocator<char> > __cdecl std::_Generic_error_category::message(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74098, slot: 3, byte_offset: 24, target_rva: 0x407B0, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74098, slot: 4, byte_offset: 32, target_rva: 0x407D0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74098, slot: 5, byte_offset: 40, target_rva: 0x407F0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x741D8, slot: 0, byte_offset: 0, target_rva: 0x3DF70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x741D8, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x741D8, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x741D8, slot: 3, byte_offset: 24, target_rva: 0x407B0, target_id: Some("?default_error_condition@error_category@std@@UEBA?AVerror_condition@2@H@Z"), target_name: Some("public: virtual class std::error_condition __cdecl std::error_category::default_error_condition(int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x741D8, slot: 4, byte_offset: 32, target_rva: 0x407D0, target_id: Some("?equivalent@error_category@std@@UEBA_NAEBVerror_code@2@H@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(class std::error_code const &, int) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x741D8, slot: 5, byte_offset: 40, target_rva: 0x407F0, target_id: Some("?equivalent@error_category@std@@UEBA_NHAEBVerror_condition@2@@Z"), target_name: Some("public: virtual bool __cdecl std::error_category::equivalent(int, class std::error_condition const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74208, slot: 0, byte_offset: 0, target_rva: 0x112A0, target_id: Some("?Register@CTelemetryHelper@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTelemetryHelper::Register(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74210, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74210, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74210, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74210, slot: 3, byte_offset: 24, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74210, slot: 4, byte_offset: 32, target_rva: 0x3DF00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74210, slot: 5, byte_offset: 40, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74240, slot: 0, byte_offset: 0, target_rva: 0x25CF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74240, slot: 1, byte_offset: 8, target_rva: 0x255B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74240, slot: 2, byte_offset: 16, target_rva: 0x25F10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74240, slot: 3, byte_offset: 24, target_rva: 0x62180, target_id: Some("?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74240, slot: 4, byte_offset: 32, target_rva: 0x618A0, target_id: Some("?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsTest(struct DXGI_FRAME_STATISTICS_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74240, slot: 5, byte_offset: 40, target_rva: 0x60450, target_id: Some("?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::EmulateXBOXBehavior(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74240, slot: 6, byte_offset: 48, target_rva: 0x1CCE0, target_id: Some("?GetColorSpace1@CDXGISwapChain@@UEAA?AW4DXGI_COLOR_SPACE_TYPE@@XZ"), target_name: Some("public: virtual enum DXGI_COLOR_SPACE_TYPE __cdecl CDXGISwapChain::GetColorSpace1(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74240, slot: 7, byte_offset: 56, target_rva: 0x61110, target_id: Some("?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::GetBufferLayoutInfoTest(struct DXGI_BUFFER_LAYOUT_INFO_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74240, slot: 8, byte_offset: 64, target_rva: 0x1CC30, target_id: Some("?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ"), target_name: Some("public: virtual struct IDXGIOutput * __cdecl CDXGISwapChain::GetDFlipOutput(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74240, slot: 9, byte_offset: 72, target_rva: 0x25980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 0, byte_offset: 0, target_rva: 0x25CE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 1, byte_offset: 8, target_rva: 0x255A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 2, byte_offset: 16, target_rva: 0x25F00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 3, byte_offset: 24, target_rva: 0x63440, target_id: Some("?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 4, byte_offset: 32, target_rva: 0x65D50, target_id: Some("?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 5, byte_offset: 40, target_rva: 0x65FD0, target_id: Some("?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetTargetRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 6, byte_offset: 48, target_rva: 0x65B70, target_id: Some("?SetDestSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetDestSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 7, byte_offset: 56, target_rva: 0x61E60, target_id: Some("?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 8, byte_offset: 64, target_rva: 0x62080, target_id: Some("?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetTargetRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 9, byte_offset: 72, target_rva: 0x61730, target_id: Some("?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDestSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 10, byte_offset: 80, target_rva: 0x65920, target_id: Some("?SetColorSpace@CDXGISwapChain@@UEAAJW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace(enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74290, slot: 11, byte_offset: 88, target_rva: 0x61290, target_id: Some("?GetColorSpace@CDXGISwapChain@@UEAA?AW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@XZ"), target_name: Some("public: virtual enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS __cdecl CDXGISwapChain::GetColorSpace(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x742F0, slot: 0, byte_offset: 0, target_rva: 0x25CD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x742F0, slot: 1, byte_offset: 8, target_rva: 0x25590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x742F0, slot: 2, byte_offset: 16, target_rva: 0x25EF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x742F0, slot: 3, byte_offset: 24, target_rva: 0x2450, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x742F0, slot: 4, byte_offset: 32, target_rva: 0xBBE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x742F0, slot: 5, byte_offset: 40, target_rva: 0x61590, target_id: Some("?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74320, slot: 0, byte_offset: 0, target_rva: 0x25CC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74320, slot: 1, byte_offset: 8, target_rva: 0x25580, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74320, slot: 2, byte_offset: 16, target_rva: 0x25EE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74320, slot: 3, byte_offset: 24, target_rva: 0x1EE0, target_id: Some("?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsMedia(struct DXGI_FRAME_STATISTICS_MEDIA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74320, slot: 4, byte_offset: 32, target_rva: 0x65C60, target_id: Some("?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPresentDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74320, slot: 5, byte_offset: 40, target_rva: 0x25970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 0, byte_offset: 0, target_rva: 0x25CB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 1, byte_offset: 8, target_rva: 0x25570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 2, byte_offset: 16, target_rva: 0x25ED0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 3, byte_offset: 24, target_rva: 0x25F60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 4, byte_offset: 32, target_rva: 0x25F90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 5, byte_offset: 40, target_rva: 0x25A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 6, byte_offset: 48, target_rva: 0x25A60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 7, byte_offset: 56, target_rva: 0x25A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 8, byte_offset: 64, target_rva: 0x259A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 9, byte_offset: 72, target_rva: 0x657B0, target_id: Some("?SetAlphaMode@CDXGISwapChain@@UEAAXW4DXGI_ALPHA_MODE@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::SetAlphaMode(enum DXGI_ALPHA_MODE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 10, byte_offset: 80, target_rva: 0x61860, target_id: Some("?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsPartner(struct DXGI_FRAME_STATISTICS_PARTNER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74350, slot: 11, byte_offset: 88, target_rva: 0x25A30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743B0, slot: 0, byte_offset: 0, target_rva: 0x25CA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743B0, slot: 1, byte_offset: 8, target_rva: 0x25560, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743B0, slot: 2, byte_offset: 16, target_rva: 0x25EC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743B0, slot: 3, byte_offset: 24, target_rva: 0x25F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743B0, slot: 4, byte_offset: 32, target_rva: 0x25F80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743B0, slot: 5, byte_offset: 40, target_rva: 0x25A80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743B0, slot: 6, byte_offset: 48, target_rva: 0x25A50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743B0, slot: 7, byte_offset: 56, target_rva: 0x259F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 0, byte_offset: 0, target_rva: 0x25C90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 1, byte_offset: 8, target_rva: 0x25550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 2, byte_offset: 16, target_rva: 0x25EB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 3, byte_offset: 24, target_rva: 0x25F40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 4, byte_offset: 32, target_rva: 0x25F70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 5, byte_offset: 40, target_rva: 0x25A70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 6, byte_offset: 48, target_rva: 0x25A40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 7, byte_offset: 56, target_rva: 0x259E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 8, byte_offset: 64, target_rva: 0x25AD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 9, byte_offset: 72, target_rva: 0x25990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 10, byte_offset: 80, target_rva: 0x259D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 11, byte_offset: 88, target_rva: 0x25F20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 12, byte_offset: 96, target_rva: 0x25F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 13, byte_offset: 104, target_rva: 0x259B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 14, byte_offset: 112, target_rva: 0x25A10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 15, byte_offset: 120, target_rva: 0x25A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 16, byte_offset: 128, target_rva: 0x198F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 17, byte_offset: 136, target_rva: 0x68810, target_id: Some("?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetLogicalSurfaceHandle(uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 18, byte_offset: 144, target_rva: 0x3FA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 19, byte_offset: 152, target_rva: 0x68780, target_id: Some("?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 20, byte_offset: 160, target_rva: 0x5A70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 21, byte_offset: 168, target_rva: 0xB840, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 22, byte_offset: 176, target_rva: 0x68500, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 23, byte_offset: 184, target_rva: 0x68910, target_id: Some("?PresentMultiplaneOverlay@CDXGISwapChain@@UEAAJIIW4DXGI_HDR_METADATA_TYPE@@PEBXIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentMultiplaneOverlay(unsigned int, unsigned int, enum DXGI_HDR_METADATA_TYPE, void const *, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 24, byte_offset: 192, target_rva: 0x3CD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 25, byte_offset: 200, target_rva: 0x1CD70, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 26, byte_offset: 208, target_rva: 0x68BE0, target_id: Some("?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 27, byte_offset: 216, target_rva: 0x22530, target_id: Some("?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 28, byte_offset: 224, target_rva: 0x68CF0, target_id: Some("?SetLatencyHint@CDXGISwapChain@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 29, byte_offset: 232, target_rva: 0x68DA0, target_id: Some("?SwapBuffers@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 30, byte_offset: 240, target_rva: 0x1CFA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 31, byte_offset: 248, target_rva: 0x259C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x743F0, slot: 32, byte_offset: 256, target_rva: 0x61030, target_id: Some("?GetBackBufferImplicitRotationCount@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetBackBufferImplicitRotationCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x744F8, slot: 0, byte_offset: 0, target_rva: 0x25C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x744F8, slot: 1, byte_offset: 8, target_rva: 0x25540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x744F8, slot: 2, byte_offset: 16, target_rva: 0x25EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x744F8, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x744F8, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74520, slot: 0, byte_offset: 0, target_rva: 0x25C70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74520, slot: 1, byte_offset: 8, target_rva: 0x25530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74520, slot: 2, byte_offset: 16, target_rva: 0x25E90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74520, slot: 3, byte_offset: 24, target_rva: 0x1CC70, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74520, slot: 4, byte_offset: 32, target_rva: 0x3D80, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74520, slot: 5, byte_offset: 40, target_rva: 0xBDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74520, slot: 6, byte_offset: 48, target_rva: 0x66D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74520, slot: 7, byte_offset: 56, target_rva: 0x3E440, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74520, slot: 8, byte_offset: 64, target_rva: 0x66D90, target_id: Some("?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 0, byte_offset: 0, target_rva: 0x46C0, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 1, byte_offset: 8, target_rva: 0x2550, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 2, byte_offset: 16, target_rva: 0x1D70, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 3, byte_offset: 24, target_rva: 0x5C6B0, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 4, byte_offset: 32, target_rva: 0x5CA40, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 5, byte_offset: 40, target_rva: 0x5B8D0, target_id: Some("?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 6, byte_offset: 48, target_rva: 0x61D30, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 7, byte_offset: 56, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 8, byte_offset: 64, target_rva: 0x4910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 9, byte_offset: 72, target_rva: 0xD900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 10, byte_offset: 80, target_rva: 0x1EC10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 11, byte_offset: 88, target_rva: 0x20FD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 12, byte_offset: 96, target_rva: 0xC000, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 13, byte_offset: 104, target_rva: 0x1EEC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 14, byte_offset: 112, target_rva: 0x64B60, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 15, byte_offset: 120, target_rva: 0x219B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 16, byte_offset: 128, target_rva: 0x61830, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 17, byte_offset: 136, target_rva: 0x5D80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 18, byte_offset: 144, target_rva: 0x61630, target_id: Some("?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 19, byte_offset: 152, target_rva: 0x618E0, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 20, byte_offset: 160, target_rva: 0x619C0, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 21, byte_offset: 168, target_rva: 0x614C0, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 22, byte_offset: 176, target_rva: 0x632C0, target_id: Some("?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain4]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 23, byte_offset: 184, target_rva: 0x62580, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 24, byte_offset: 192, target_rva: 0x61D50, target_id: Some("?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 25, byte_offset: 200, target_rva: 0x657D0, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 26, byte_offset: 208, target_rva: 0x610A0, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 27, byte_offset: 216, target_rva: 0x4040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 28, byte_offset: 224, target_rva: 0x61D90, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 29, byte_offset: 232, target_rva: 0x65E60, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 30, byte_offset: 240, target_rva: 0x61F40, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 31, byte_offset: 248, target_rva: 0x2790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 32, byte_offset: 256, target_rva: 0x3EB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 33, byte_offset: 264, target_rva: 0x2350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 34, byte_offset: 272, target_rva: 0x34D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 35, byte_offset: 280, target_rva: 0x61A10, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 36, byte_offset: 288, target_rva: 0x61520, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 37, byte_offset: 296, target_rva: 0x5E5F0, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 38, byte_offset: 304, target_rva: 0x5A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 39, byte_offset: 312, target_rva: 0x647F0, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 40, byte_offset: 320, target_rva: 0x4200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 41, byte_offset: 328, target_rva: 0x68120, target_id: Some("?ApplySwapChainCreationStateFullScreen@CDXGISwapChainApplicationClass@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainApplicationClass::ApplySwapChainCreationStateFullScreen(struct DXGI_SWAP_CHAIN_DESC_INTERNAL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 42, byte_offset: 336, target_rva: 0x1CC10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 43, byte_offset: 344, target_rva: 0x43C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 44, byte_offset: 352, target_rva: 0x1CB70, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74568, slot: 45, byte_offset: 360, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x746D8, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x746D8, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x746D8, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x746D8, slot: 3, byte_offset: 24, target_rva: 0x62180, target_id: Some("?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x746D8, slot: 4, byte_offset: 32, target_rva: 0x618A0, target_id: Some("?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsTest(struct DXGI_FRAME_STATISTICS_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x746D8, slot: 5, byte_offset: 40, target_rva: 0x60450, target_id: Some("?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::EmulateXBOXBehavior(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x746D8, slot: 6, byte_offset: 48, target_rva: 0x1CCE0, target_id: Some("?GetColorSpace1@CDXGISwapChain@@UEAA?AW4DXGI_COLOR_SPACE_TYPE@@XZ"), target_name: Some("public: virtual enum DXGI_COLOR_SPACE_TYPE __cdecl CDXGISwapChain::GetColorSpace1(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x746D8, slot: 7, byte_offset: 56, target_rva: 0x61110, target_id: Some("?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::GetBufferLayoutInfoTest(struct DXGI_BUFFER_LAYOUT_INFO_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x746D8, slot: 8, byte_offset: 64, target_rva: 0x1CC30, target_id: Some("?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ"), target_name: Some("public: virtual struct IDXGIOutput * __cdecl CDXGISwapChain::GetDFlipOutput(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x746D8, slot: 9, byte_offset: 72, target_rva: 0x25980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 3, byte_offset: 24, target_rva: 0x63440, target_id: Some("?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 4, byte_offset: 32, target_rva: 0x65D50, target_id: Some("?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 5, byte_offset: 40, target_rva: 0x65FD0, target_id: Some("?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetTargetRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 6, byte_offset: 48, target_rva: 0x65B70, target_id: Some("?SetDestSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetDestSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 7, byte_offset: 56, target_rva: 0x61E60, target_id: Some("?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 8, byte_offset: 64, target_rva: 0x62080, target_id: Some("?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetTargetRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 9, byte_offset: 72, target_rva: 0x61730, target_id: Some("?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDestSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 10, byte_offset: 80, target_rva: 0x65920, target_id: Some("?SetColorSpace@CDXGISwapChain@@UEAAJW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace(enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74728, slot: 11, byte_offset: 88, target_rva: 0x61290, target_id: Some("?GetColorSpace@CDXGISwapChain@@UEAA?AW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@XZ"), target_name: Some("public: virtual enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS __cdecl CDXGISwapChain::GetColorSpace(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74788, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74788, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74788, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74788, slot: 3, byte_offset: 24, target_rva: 0x2450, target_id: Some("?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::AcquireBuffer(struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74788, slot: 4, byte_offset: 32, target_rva: 0xBBE0, target_id: Some("?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetResourceParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74788, slot: 5, byte_offset: 40, target_rva: 0x61590, target_id: Some("?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x747B8, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747B8, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747B8, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747B8, slot: 3, byte_offset: 24, target_rva: 0x1EE0, target_id: Some("?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsMedia(struct DXGI_FRAME_STATISTICS_MEDIA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x747B8, slot: 4, byte_offset: 32, target_rva: 0x65C60, target_id: Some("?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPresentDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x747B8, slot: 5, byte_offset: 40, target_rva: 0x25970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 3, byte_offset: 24, target_rva: 0x25F60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 4, byte_offset: 32, target_rva: 0x25F90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 5, byte_offset: 40, target_rva: 0x25A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 6, byte_offset: 48, target_rva: 0x25A60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 7, byte_offset: 56, target_rva: 0x25A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 8, byte_offset: 64, target_rva: 0x259A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 9, byte_offset: 72, target_rva: 0x657B0, target_id: Some("?SetAlphaMode@CDXGISwapChain@@UEAAXW4DXGI_ALPHA_MODE@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::SetAlphaMode(enum DXGI_ALPHA_MODE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 10, byte_offset: 80, target_rva: 0x61860, target_id: Some("?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsPartner(struct DXGI_FRAME_STATISTICS_PARTNER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x747E8, slot: 11, byte_offset: 88, target_rva: 0x25A30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74848, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74848, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74848, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74848, slot: 3, byte_offset: 24, target_rva: 0x25F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74848, slot: 4, byte_offset: 32, target_rva: 0x25F80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74848, slot: 5, byte_offset: 40, target_rva: 0x25A80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74848, slot: 6, byte_offset: 48, target_rva: 0x25A50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74848, slot: 7, byte_offset: 56, target_rva: 0x259F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 3, byte_offset: 24, target_rva: 0x25F40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 4, byte_offset: 32, target_rva: 0x25F70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 5, byte_offset: 40, target_rva: 0x25A70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 6, byte_offset: 48, target_rva: 0x25A40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 7, byte_offset: 56, target_rva: 0x259E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 8, byte_offset: 64, target_rva: 0x25AD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 9, byte_offset: 72, target_rva: 0x25990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 10, byte_offset: 80, target_rva: 0x259D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 11, byte_offset: 88, target_rva: 0x25F20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 12, byte_offset: 96, target_rva: 0x25F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 13, byte_offset: 104, target_rva: 0x259B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 14, byte_offset: 112, target_rva: 0x25A10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 15, byte_offset: 120, target_rva: 0x25A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 16, byte_offset: 128, target_rva: 0x198F0, target_id: Some("?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentDWM(unsigned int, unsigned int, unsigned int, struct tagRECT const *, unsigned int, struct DXGI_SCROLL_RECT const *, struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 17, byte_offset: 136, target_rva: 0x68810, target_id: Some("?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetLogicalSurfaceHandle(uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 18, byte_offset: 144, target_rva: 0x3FA0, target_id: Some("?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 19, byte_offset: 152, target_rva: 0x68780, target_id: Some("?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 20, byte_offset: 160, target_rva: 0x5A70, target_id: Some("?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 21, byte_offset: 168, target_rva: 0xB840, target_id: Some("?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMultiplaneOverlayCaps(struct DXGI_MULTIPLANE_OVERLAY_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 22, byte_offset: 176, target_rva: 0x68500, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 23, byte_offset: 184, target_rva: 0x68910, target_id: Some("?PresentMultiplaneOverlay@CDXGISwapChain@@UEAAJIIW4DXGI_HDR_METADATA_TYPE@@PEBXIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentMultiplaneOverlay(unsigned int, unsigned int, enum DXGI_HDR_METADATA_TYPE, void const *, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 24, byte_offset: 192, target_rva: 0x3CD0, target_id: Some("?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckPresentDurationSupport(unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 25, byte_offset: 200, target_rva: 0x1CD70, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 26, byte_offset: 208, target_rva: 0x68BE0, target_id: Some("?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 27, byte_offset: 216, target_rva: 0x22530, target_id: Some("?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 28, byte_offset: 224, target_rva: 0x68CF0, target_id: Some("?SetLatencyHint@CDXGISwapChain@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 29, byte_offset: 232, target_rva: 0x68DA0, target_id: Some("?SwapBuffers@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 30, byte_offset: 240, target_rva: 0x1CFA0, target_id: Some("?CheckDwmVidPnOwnership@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckDwmVidPnOwnership(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 31, byte_offset: 248, target_rva: 0x259C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74888, slot: 32, byte_offset: 256, target_rva: 0x61030, target_id: Some("?GetBackBufferImplicitRotationCount@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetBackBufferImplicitRotationCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74990, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74990, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74990, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74990, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74990, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x749B8, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x749B8, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x749B8, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x749B8, slot: 3, byte_offset: 24, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x749B8, slot: 4, byte_offset: 32, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x749B8, slot: 5, byte_offset: 40, target_rva: 0xBDC0, target_id: Some("?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::UCBreakCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x749B8, slot: 6, byte_offset: 48, target_rva: 0x66D50, target_id: Some("?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::UCEstablishCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x749B8, slot: 7, byte_offset: 56, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x749B8, slot: 8, byte_offset: 64, target_rva: 0x66D90, target_id: Some("?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 3, byte_offset: 24, target_rva: 0x5C6B0, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 4, byte_offset: 32, target_rva: 0x5CA40, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 5, byte_offset: 40, target_rva: 0x5B8D0, target_id: Some("?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 6, byte_offset: 48, target_rva: 0x61D30, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 7, byte_offset: 56, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 8, byte_offset: 64, target_rva: 0x4910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 9, byte_offset: 72, target_rva: 0xD900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 10, byte_offset: 80, target_rva: 0x1EC10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 11, byte_offset: 88, target_rva: 0x20FD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 12, byte_offset: 96, target_rva: 0xC000, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 13, byte_offset: 104, target_rva: 0x1EEC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 14, byte_offset: 112, target_rva: 0x64B60, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 15, byte_offset: 120, target_rva: 0x219B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 16, byte_offset: 128, target_rva: 0x61830, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 17, byte_offset: 136, target_rva: 0x5D80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 18, byte_offset: 144, target_rva: 0x61630, target_id: Some("?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 19, byte_offset: 152, target_rva: 0x618E0, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 20, byte_offset: 160, target_rva: 0x619C0, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 21, byte_offset: 168, target_rva: 0x614C0, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 22, byte_offset: 176, target_rva: 0x632C0, target_id: Some("?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain4]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 23, byte_offset: 184, target_rva: 0x62580, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 24, byte_offset: 192, target_rva: 0x61D50, target_id: Some("?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 25, byte_offset: 200, target_rva: 0x657D0, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 26, byte_offset: 208, target_rva: 0x610A0, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 27, byte_offset: 216, target_rva: 0x4040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 28, byte_offset: 224, target_rva: 0x61D90, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 29, byte_offset: 232, target_rva: 0x65E60, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 30, byte_offset: 240, target_rva: 0x61F40, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 31, byte_offset: 248, target_rva: 0x2790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 32, byte_offset: 256, target_rva: 0x3EB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 33, byte_offset: 264, target_rva: 0x2350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 34, byte_offset: 272, target_rva: 0x34D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 35, byte_offset: 280, target_rva: 0x61A10, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 36, byte_offset: 288, target_rva: 0x61520, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 37, byte_offset: 296, target_rva: 0x5E5F0, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 38, byte_offset: 304, target_rva: 0x5A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 39, byte_offset: 312, target_rva: 0x647F0, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 40, byte_offset: 320, target_rva: 0x4200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 41, byte_offset: 328, target_rva: 0x68120, target_id: Some("?ApplySwapChainCreationStateFullScreen@CDXGISwapChainApplicationClass@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainApplicationClass::ApplySwapChainCreationStateFullScreen(struct DXGI_SWAP_CHAIN_DESC_INTERNAL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74A00, slot: 42, byte_offset: 336, target_rva: 0x1CC10, target_id: Some("?GetControllingUnknown@CDXGISwapChainApplicationClass@@UEAAPEAUIUnknown@@XZ"), target_name: Some("public: virtual struct IUnknown * __cdecl CDXGISwapChainApplicationClass::GetControllingUnknown(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74B58, slot: 0, byte_offset: 0, target_rva: 0x25C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74B58, slot: 1, byte_offset: 8, target_rva: 0x255B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74B58, slot: 2, byte_offset: 16, target_rva: 0x25E60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74B58, slot: 3, byte_offset: 24, target_rva: 0x62180, target_id: Some("?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74B58, slot: 4, byte_offset: 32, target_rva: 0x618A0, target_id: Some("?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsTest(struct DXGI_FRAME_STATISTICS_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74B58, slot: 5, byte_offset: 40, target_rva: 0x60450, target_id: Some("?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::EmulateXBOXBehavior(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74B58, slot: 6, byte_offset: 48, target_rva: 0x1CCE0, target_id: Some("?GetColorSpace1@CDXGISwapChain@@UEAA?AW4DXGI_COLOR_SPACE_TYPE@@XZ"), target_name: Some("public: virtual enum DXGI_COLOR_SPACE_TYPE __cdecl CDXGISwapChain::GetColorSpace1(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74B58, slot: 7, byte_offset: 56, target_rva: 0x61110, target_id: Some("?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::GetBufferLayoutInfoTest(struct DXGI_BUFFER_LAYOUT_INFO_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74B58, slot: 8, byte_offset: 64, target_rva: 0x1CC30, target_id: Some("?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ"), target_name: Some("public: virtual struct IDXGIOutput * __cdecl CDXGISwapChain::GetDFlipOutput(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74B58, slot: 9, byte_offset: 72, target_rva: 0x25980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 0, byte_offset: 0, target_rva: 0x25C30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 1, byte_offset: 8, target_rva: 0x255A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 2, byte_offset: 16, target_rva: 0x25E50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 3, byte_offset: 24, target_rva: 0x63440, target_id: Some("?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 4, byte_offset: 32, target_rva: 0x65D50, target_id: Some("?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 5, byte_offset: 40, target_rva: 0x65FD0, target_id: Some("?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetTargetRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 6, byte_offset: 48, target_rva: 0x65B70, target_id: Some("?SetDestSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetDestSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 7, byte_offset: 56, target_rva: 0x61E60, target_id: Some("?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 8, byte_offset: 64, target_rva: 0x62080, target_id: Some("?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetTargetRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 9, byte_offset: 72, target_rva: 0x61730, target_id: Some("?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDestSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 10, byte_offset: 80, target_rva: 0x65920, target_id: Some("?SetColorSpace@CDXGISwapChain@@UEAAJW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace(enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74BA8, slot: 11, byte_offset: 88, target_rva: 0x61290, target_id: Some("?GetColorSpace@CDXGISwapChain@@UEAA?AW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@XZ"), target_name: Some("public: virtual enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS __cdecl CDXGISwapChain::GetColorSpace(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74C08, slot: 0, byte_offset: 0, target_rva: 0x25C20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C08, slot: 1, byte_offset: 8, target_rva: 0x25590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C08, slot: 2, byte_offset: 16, target_rva: 0x25E40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C08, slot: 3, byte_offset: 24, target_rva: 0x2450, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C08, slot: 4, byte_offset: 32, target_rva: 0xBBE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C08, slot: 5, byte_offset: 40, target_rva: 0x61590, target_id: Some("?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74C38, slot: 0, byte_offset: 0, target_rva: 0x25C10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C38, slot: 1, byte_offset: 8, target_rva: 0x25580, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C38, slot: 2, byte_offset: 16, target_rva: 0x25E30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C38, slot: 3, byte_offset: 24, target_rva: 0x1EE0, target_id: Some("?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsMedia(struct DXGI_FRAME_STATISTICS_MEDIA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74C38, slot: 4, byte_offset: 32, target_rva: 0x65C60, target_id: Some("?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPresentDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74C38, slot: 5, byte_offset: 40, target_rva: 0x25970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 0, byte_offset: 0, target_rva: 0x25C00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 1, byte_offset: 8, target_rva: 0x25570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 2, byte_offset: 16, target_rva: 0x25E20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 3, byte_offset: 24, target_rva: 0x25F60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 4, byte_offset: 32, target_rva: 0x25F90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 5, byte_offset: 40, target_rva: 0x25A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 6, byte_offset: 48, target_rva: 0x25A60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 7, byte_offset: 56, target_rva: 0x25A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 8, byte_offset: 64, target_rva: 0x259A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 9, byte_offset: 72, target_rva: 0x657B0, target_id: Some("?SetAlphaMode@CDXGISwapChain@@UEAAXW4DXGI_ALPHA_MODE@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::SetAlphaMode(enum DXGI_ALPHA_MODE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 10, byte_offset: 80, target_rva: 0x61860, target_id: Some("?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsPartner(struct DXGI_FRAME_STATISTICS_PARTNER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74C68, slot: 11, byte_offset: 88, target_rva: 0x25A30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74CC8, slot: 0, byte_offset: 0, target_rva: 0x25BF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74CC8, slot: 1, byte_offset: 8, target_rva: 0x25560, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74CC8, slot: 2, byte_offset: 16, target_rva: 0x25E10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74CC8, slot: 3, byte_offset: 24, target_rva: 0x25F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74CC8, slot: 4, byte_offset: 32, target_rva: 0x25F80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74CC8, slot: 5, byte_offset: 40, target_rva: 0x25A80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74CC8, slot: 6, byte_offset: 48, target_rva: 0x25A50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74CC8, slot: 7, byte_offset: 56, target_rva: 0x259F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 0, byte_offset: 0, target_rva: 0x25BE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 1, byte_offset: 8, target_rva: 0x25550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 2, byte_offset: 16, target_rva: 0x25E00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 3, byte_offset: 24, target_rva: 0x25F40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 4, byte_offset: 32, target_rva: 0x25F70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 5, byte_offset: 40, target_rva: 0x25A70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 6, byte_offset: 48, target_rva: 0x25A40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 7, byte_offset: 56, target_rva: 0x259E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 8, byte_offset: 64, target_rva: 0x25AD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 9, byte_offset: 72, target_rva: 0x25990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 10, byte_offset: 80, target_rva: 0x259D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 11, byte_offset: 88, target_rva: 0x25F20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 12, byte_offset: 96, target_rva: 0x25F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 13, byte_offset: 104, target_rva: 0x259B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 14, byte_offset: 112, target_rva: 0x25A10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 15, byte_offset: 120, target_rva: 0x25A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 16, byte_offset: 128, target_rva: 0x198F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 17, byte_offset: 136, target_rva: 0x68810, target_id: Some("?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetLogicalSurfaceHandle(uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 18, byte_offset: 144, target_rva: 0x3FA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 19, byte_offset: 152, target_rva: 0x68780, target_id: Some("?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 20, byte_offset: 160, target_rva: 0x5A70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 21, byte_offset: 168, target_rva: 0xB840, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 22, byte_offset: 176, target_rva: 0x68500, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 23, byte_offset: 184, target_rva: 0x68910, target_id: Some("?PresentMultiplaneOverlay@CDXGISwapChain@@UEAAJIIW4DXGI_HDR_METADATA_TYPE@@PEBXIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentMultiplaneOverlay(unsigned int, unsigned int, enum DXGI_HDR_METADATA_TYPE, void const *, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 24, byte_offset: 192, target_rva: 0x3CD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 25, byte_offset: 200, target_rva: 0x1CD70, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 26, byte_offset: 208, target_rva: 0x68BE0, target_id: Some("?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 27, byte_offset: 216, target_rva: 0x22530, target_id: Some("?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 28, byte_offset: 224, target_rva: 0x68CF0, target_id: Some("?SetLatencyHint@CDXGISwapChain@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 29, byte_offset: 232, target_rva: 0x68DA0, target_id: Some("?SwapBuffers@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 30, byte_offset: 240, target_rva: 0x1CFA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 31, byte_offset: 248, target_rva: 0x259C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74D08, slot: 32, byte_offset: 256, target_rva: 0x61030, target_id: Some("?GetBackBufferImplicitRotationCount@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetBackBufferImplicitRotationCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E10, slot: 0, byte_offset: 0, target_rva: 0x25BD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E10, slot: 1, byte_offset: 8, target_rva: 0x25540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E10, slot: 2, byte_offset: 16, target_rva: 0x25DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E10, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E10, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E38, slot: 0, byte_offset: 0, target_rva: 0x25BC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E38, slot: 1, byte_offset: 8, target_rva: 0x25530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E38, slot: 2, byte_offset: 16, target_rva: 0x25DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E38, slot: 3, byte_offset: 24, target_rva: 0x1CC70, target_id: Some("?UCAddUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E38, slot: 4, byte_offset: 32, target_rva: 0x1D2A0, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E38, slot: 5, byte_offset: 40, target_rva: 0xBDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E38, slot: 6, byte_offset: 48, target_rva: 0x66D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E38, slot: 7, byte_offset: 56, target_rva: 0x3E440, target_id: Some("?UCDestroy@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E38, slot: 8, byte_offset: 64, target_rva: 0x66D90, target_id: Some("?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 0, byte_offset: 0, target_rva: 0x1D4E0, target_id: Some("?QueryInterface@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 1, byte_offset: 8, target_rva: 0x2550, target_id: Some("?AddRef@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 2, byte_offset: 16, target_rva: 0x210F0, target_id: Some("?Release@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 3, byte_offset: 24, target_rva: 0x5C6B0, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 4, byte_offset: 32, target_rva: 0x5CA40, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 5, byte_offset: 40, target_rva: 0x5B8D0, target_id: Some("?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 6, byte_offset: 48, target_rva: 0x61D30, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 7, byte_offset: 56, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 8, byte_offset: 64, target_rva: 0x4910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 9, byte_offset: 72, target_rva: 0xD900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 10, byte_offset: 80, target_rva: 0x1EC10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 11, byte_offset: 88, target_rva: 0x20FD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 12, byte_offset: 96, target_rva: 0xC000, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 13, byte_offset: 104, target_rva: 0x1EEC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 14, byte_offset: 112, target_rva: 0x64B60, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 15, byte_offset: 120, target_rva: 0x219B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 16, byte_offset: 128, target_rva: 0x61830, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 17, byte_offset: 136, target_rva: 0x5D80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 18, byte_offset: 144, target_rva: 0x61630, target_id: Some("?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 19, byte_offset: 152, target_rva: 0x618E0, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 20, byte_offset: 160, target_rva: 0x619C0, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 21, byte_offset: 168, target_rva: 0x614C0, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 22, byte_offset: 176, target_rva: 0x632C0, target_id: Some("?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain4]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 23, byte_offset: 184, target_rva: 0x62580, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 24, byte_offset: 192, target_rva: 0x61D50, target_id: Some("?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 25, byte_offset: 200, target_rva: 0x657D0, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 26, byte_offset: 208, target_rva: 0x610A0, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 27, byte_offset: 216, target_rva: 0x4040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 28, byte_offset: 224, target_rva: 0x61D90, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 29, byte_offset: 232, target_rva: 0x65E60, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 30, byte_offset: 240, target_rva: 0x61F40, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 31, byte_offset: 248, target_rva: 0x2790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 32, byte_offset: 256, target_rva: 0x3EB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 33, byte_offset: 264, target_rva: 0x2350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 34, byte_offset: 272, target_rva: 0x34D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 35, byte_offset: 280, target_rva: 0x61A10, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 36, byte_offset: 288, target_rva: 0x61520, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 37, byte_offset: 296, target_rva: 0x5E5F0, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 38, byte_offset: 304, target_rva: 0x5A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 39, byte_offset: 312, target_rva: 0x647F0, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 40, byte_offset: 320, target_rva: 0x4200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 41, byte_offset: 328, target_rva: 0x1D5F0, target_id: Some("?ApplySwapChainCreationStateFullScreen@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy>::ApplySwapChainCreationStateFullScreen(struct DXGI_SWAP_CHAIN_DESC_INTERNAL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 42, byte_offset: 336, target_rva: 0x1CC10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 43, byte_offset: 344, target_rva: 0x1CE30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 44, byte_offset: 352, target_rva: 0x1CB70, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74E80, slot: 45, byte_offset: 360, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 0, byte_offset: 0, target_rva: 0x22450, target_id: Some("?QueryInterface@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 1, byte_offset: 8, target_rva: 0x222A0, target_id: Some("?AddRef@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 2, byte_offset: 16, target_rva: 0x222C0, target_id: Some("?Release@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 3, byte_offset: 24, target_rva: 0x68D30, target_id: Some("?SetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 4, byte_offset: 32, target_rva: 0x68D50, target_id: Some("?SetPrivateDataInterface@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 5, byte_offset: 40, target_rva: 0x688D0, target_id: Some("?GetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 6, byte_offset: 48, target_rva: 0x688B0, target_id: Some("?GetParent@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 7, byte_offset: 56, target_rva: 0x687D0, target_id: Some("?GetDevice@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 8, byte_offset: 64, target_rva: 0x688F0, target_id: Some("?Present@CDXGISwapChainDWMLegacy@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::Present(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 9, byte_offset: 72, target_rva: 0x22430, target_id: Some("?GetBuffer@CDXGISwapChainDWMLegacy@@UEAAJIAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetBuffer(unsigned int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 10, byte_offset: 80, target_rva: 0x22490, target_id: Some("?GetDesc@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetDesc(struct DXGI_SWAP_CHAIN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 11, byte_offset: 88, target_rva: 0x68BB0, target_id: Some("?ResizeBuffers@CDXGISwapChainDWMLegacy@@UEAAJIIIW4DXGI_FORMAT@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::ResizeBuffers(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 12, byte_offset: 96, target_rva: 0x68BC0, target_id: Some("?ResizeTarget@CDXGISwapChainDWMLegacy@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 13, byte_offset: 104, target_rva: 0x22590, target_id: Some("?GetContainingOutput@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetContainingOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 14, byte_offset: 112, target_rva: 0x687F0, target_id: Some("?GetFrameStatistics@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 15, byte_offset: 120, target_rva: 0x9590, target_id: Some("?GetLastPresentCount@CDXGISwapChainDWMLegacy@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetLastPresentCount(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 16, byte_offset: 128, target_rva: 0x61E0, target_id: Some("?PresentDWM@CDXGISwapChainDWMLegacy@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::PresentDWM(unsigned int, unsigned int, unsigned int, struct tagRECT const *, unsigned int, struct DXGI_SCROLL_RECT const *, struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 17, byte_offset: 136, target_rva: 0x68890, target_id: Some("?GetLogicalSurfaceHandle@CDXGISwapChainDWMLegacy@@UEAAJPEA_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetLogicalSurfaceHandle(uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 18, byte_offset: 144, target_rva: 0x4340, target_id: Some("?CheckDirectFlipSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAUIDXGIResource@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 19, byte_offset: 152, target_rva: 0x687B0, target_id: Some("?GetCompositionSurface@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 20, byte_offset: 160, target_rva: 0x62C0, target_id: Some("?GetFrameStatisticsDWM@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 21, byte_offset: 168, target_rva: 0xB820, target_id: Some("?GetMultiplaneOverlayCaps@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetMultiplaneOverlayCaps(struct DXGI_MULTIPLANE_OVERLAY_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 22, byte_offset: 176, target_rva: 0x686F0, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChainDWMLegacy@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 23, byte_offset: 184, target_rva: 0x68B90, target_id: Some("?PresentMultiplaneOverlay@CDXGISwapChainDWMLegacy@@UEAAJIIW4DXGI_HDR_METADATA_TYPE@@PEBXIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::PresentMultiplaneOverlay(unsigned int, unsigned int, enum DXGI_HDR_METADATA_TYPE, void const *, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 24, byte_offset: 192, target_rva: 0x68730, target_id: Some("?CheckPresentDurationSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckPresentDurationSupport(unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 25, byte_offset: 200, target_rva: 0x68D80, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChainDWMLegacy@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetPrivateFrameDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 26, byte_offset: 208, target_rva: 0x68CD0, target_id: Some("?SetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 27, byte_offset: 216, target_rva: 0x22570, target_id: Some("?GetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 28, byte_offset: 224, target_rva: 0x68D10, target_id: Some("?SetLatencyHint@CDXGISwapChainDWMLegacy@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 29, byte_offset: 232, target_rva: 0x68E90, target_id: Some("?SwapBuffers@CDXGISwapChainDWMLegacy@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 30, byte_offset: 240, target_rva: 0x1D280, target_id: Some("?CheckDwmVidPnOwnership@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckDwmVidPnOwnership(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 31, byte_offset: 248, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x74FF0, slot: 32, byte_offset: 256, target_rva: 0x68760, target_id: Some("?GetBackBufferImplicitRotationCount@CDXGISwapChainDWMLegacy@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChainDWMLegacy::GetBackBufferImplicitRotationCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x750F8, slot: 0, byte_offset: 0, target_rva: 0x21920, target_id: Some("?QueryInterface@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x750F8, slot: 1, byte_offset: 8, target_rva: 0x22510, target_id: Some("?AddRef@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x750F8, slot: 2, byte_offset: 16, target_rva: 0x1D070, target_id: Some("?Release@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75110, slot: 0, byte_offset: 0, target_rva: 0x50B00, target_id: Some("?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75110, slot: 1, byte_offset: 8, target_rva: 0x1CAF0, target_id: Some("?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75110, slot: 2, byte_offset: 16, target_rva: 0x1C2F0, target_id: Some("?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75128, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75128, slot: 1, byte_offset: 8, target_rva: 0x1CBD0, target_id: Some("?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ"), target_name: Some("protected: virtual bool __cdecl ThreadAffinitizedWorkerThread<enum MUTEX_COMMANDS>::ShouldExitThread(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75138, slot: 0, byte_offset: 0, target_rva: 0x52C90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75138, slot: 1, byte_offset: 8, target_rva: 0x1CBB0, target_id: Some("?Lock@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::Lock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75138, slot: 2, byte_offset: 16, target_rva: 0x1CBE0, target_id: Some("?Unlock@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::Unlock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75138, slot: 3, byte_offset: 24, target_rva: 0x1CBA0, target_id: Some("?GetLockCount@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::GetLockCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75138, slot: 4, byte_offset: 32, target_rva: 0x53C90, target_id: Some("?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::GetGITPtr(struct IGlobalInterfaceTable * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75138, slot: 5, byte_offset: 40, target_rva: 0x52E60, target_id: Some("?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z"), target_name: Some("public: virtual long __cdecl ATL::CAtlModuleT<class CModule>::AddCommonRGSReplacements(struct IRegistrarBase *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75168, slot: 0, byte_offset: 0, target_rva: 0x43810, target_id: Some("?ProcessCommand@CDXGIMutexInSeparateThread@@MEAAJW4MUTEX_COMMANDS@@@Z"), target_name: Some("protected: virtual long __cdecl CDXGIMutexInSeparateThread::ProcessCommand(enum MUTEX_COMMANDS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75168, slot: 1, byte_offset: 8, target_rva: 0x1CBD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75178, slot: 0, byte_offset: 0, target_rva: 0x25090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75178, slot: 1, byte_offset: 8, target_rva: 0x25030, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75178, slot: 2, byte_offset: 16, target_rva: 0x250F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75178, slot: 3, byte_offset: 24, target_rva: 0x50870, target_id: Some("?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::ModifyGammaControl(struct DXGI_RGB const *, struct DXGI_RGB const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 0, byte_offset: 0, target_rva: 0x25080, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 1, byte_offset: 8, target_rva: 0x25020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 2, byte_offset: 16, target_rva: 0x250E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 3, byte_offset: 24, target_rva: 0xB790, target_id: Some("?HasDDAClient@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::HasDDAClient(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 4, byte_offset: 32, target_rva: 0x11DC0, target_id: Some("?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDesc(struct DXGI_OUTPUT_DWM_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 5, byte_offset: 40, target_rva: 0x4DF10, target_id: Some("?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingModeFromDesktop(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 6, byte_offset: 48, target_rva: 0x51610, target_id: Some("?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::WaitForVBlankOrObjects(unsigned int, void * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 7, byte_offset: 56, target_rva: 0x5EF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 8, byte_offset: 64, target_rva: 0x4F9B0, target_id: Some("?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 9, byte_offset: 72, target_rva: 0x22340, target_id: Some("?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetVBlankEvent(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 10, byte_offset: 80, target_rva: 0xB6E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 11, byte_offset: 88, target_rva: 0x105B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75198, slot: 12, byte_offset: 96, target_rva: 0x4280, target_id: Some("?GetStereoCaps@CDXGIOutput@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetStereoCaps(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75200, slot: 0, byte_offset: 0, target_rva: 0x62A0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75200, slot: 1, byte_offset: 8, target_rva: 0x62E0, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75210, slot: 0, byte_offset: 0, target_rva: 0x25070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75210, slot: 1, byte_offset: 8, target_rva: 0x25010, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75210, slot: 2, byte_offset: 16, target_rva: 0x250D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75210, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75210, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 0, byte_offset: 0, target_rva: 0xB3A0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 1, byte_offset: 8, target_rva: 0x1C940, target_id: Some("?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 2, byte_offset: 16, target_rva: 0xA0E0, target_id: Some("?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 3, byte_offset: 24, target_rva: 0x44700, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 4, byte_offset: 32, target_rva: 0x44A00, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 5, byte_offset: 40, target_rva: 0x43F70, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 6, byte_offset: 48, target_rva: 0xBE00, target_id: Some("?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 7, byte_offset: 56, target_rva: 0x9940, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 8, byte_offset: 64, target_rva: 0x4E9C0, target_id: Some("?GetDisplayModeList@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 9, byte_offset: 72, target_rva: 0x4DD30, target_id: Some("?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode(struct DXGI_MODE_DESC const *, struct DXGI_MODE_DESC *, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 10, byte_offset: 80, target_rva: 0x5E50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 11, byte_offset: 88, target_rva: 0x51410, target_id: Some("?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::TakeOwnership(struct IUnknown *, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 12, byte_offset: 96, target_rva: 0x50BA0, target_id: Some("?ReleaseOwnership@CDXGIOutput@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIOutput::ReleaseOwnership(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 13, byte_offset: 104, target_rva: 0x4FD90, target_id: Some("?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControlCapabilities(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 14, byte_offset: 112, target_rva: 0x50F30, target_id: Some("?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetGammaControl(struct DXGI_GAMMA_CONTROL const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 15, byte_offset: 120, target_rva: 0x4FC90, target_id: Some("?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControl(struct DXGI_GAMMA_CONTROL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 16, byte_offset: 128, target_rva: 0x50DA0, target_id: Some("?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetDisplaySurface(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 17, byte_offset: 136, target_rva: 0x4EA80, target_id: Some("?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 18, byte_offset: 144, target_rva: 0x4F8A0, target_id: Some("?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 19, byte_offset: 152, target_rva: 0x4E960, target_id: Some("?GetDisplayModeList1@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList1(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 20, byte_offset: 160, target_rva: 0x4DC60, target_id: Some("?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode1(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 21, byte_offset: 168, target_rva: 0x4EA60, target_id: Some("?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData1(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 22, byte_offset: 176, target_rva: 0x4D530, target_id: Some("?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput(struct IUnknown *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 23, byte_offset: 184, target_rva: 0x3E00, target_id: Some("?SupportsOverlays@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::SupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 24, byte_offset: 192, target_rva: 0x39D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 25, byte_offset: 200, target_rva: 0x58A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 26, byte_offset: 208, target_rva: 0x4D500, target_id: Some("?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput1(struct IUnknown *, unsigned int, unsigned int, enum DXGI_FORMAT const *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 27, byte_offset: 216, target_rva: 0x63F0, target_id: Some("?GetDesc1@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDesc1(struct DXGI_OUTPUT_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 28, byte_offset: 224, target_rva: 0x3920, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 29, byte_offset: 232, target_rva: 0x1C9E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 30, byte_offset: 240, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 31, byte_offset: 248, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 32, byte_offset: 256, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 33, byte_offset: 264, target_rva: 0x224B0, target_id: Some("?GetHMonitor@CDXGIOutput@@UEAAPEAUHMONITOR__@@XZ"), target_name: Some("public: virtual struct HMONITOR__* __cdecl CDXGIOutput::GetHMonitor(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75238, slot: 34, byte_offset: 272, target_rva: 0x11FB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75350, slot: 0, byte_offset: 0, target_rva: 0x6280, target_id: Some("?TakeLock@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75350, slot: 1, byte_offset: 8, target_rva: 0x9570, target_id: Some("?ReleaseLock@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75360, slot: 0, byte_offset: 0, target_rva: 0x25BB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75360, slot: 1, byte_offset: 8, target_rva: 0x25520, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75360, slot: 2, byte_offset: 16, target_rva: 0x25DD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75360, slot: 3, byte_offset: 24, target_rva: 0x5BC90, target_id: Some("?LOEnter@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::LOEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75360, slot: 4, byte_offset: 32, target_rva: 0x5BCB0, target_id: Some("?LOLeave@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::LOLeave(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75360, slot: 5, byte_offset: 40, target_rva: 0x5BCD0, target_id: Some("?LOTryEnter@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::LOTryEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75390, slot: 0, byte_offset: 0, target_rva: 0x25BA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75390, slot: 1, byte_offset: 8, target_rva: 0x25510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75390, slot: 2, byte_offset: 16, target_rva: 0x25DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75390, slot: 3, byte_offset: 24, target_rva: 0x1CC60, target_id: Some("?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual unsigned int __cdecl CDXGIFactory::GetVidPnSourceId(struct IDXGIOutput *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x753B0, slot: 0, byte_offset: 0, target_rva: 0x25B90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x753B0, slot: 1, byte_offset: 8, target_rva: 0x25500, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x753B0, slot: 2, byte_offset: 16, target_rva: 0x25DB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x753B0, slot: 3, byte_offset: 24, target_rva: 0x58D00, target_id: Some("?CreateIndirectSwapChain@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@KPEAPEAUIDXGIResource@@PEAXW4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@PEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAXPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateIndirectSwapChain(struct IDXGIDevice *, unsigned long, struct IDXGIResource * *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x753B0, slot: 4, byte_offset: 32, target_rva: 0x5C370, target_id: Some("?OpenIndirectSwapChainFromHandle@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@PEAX1W4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@KPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::OpenIndirectSwapChainFromHandle(struct IDXGIDevice *, void *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, unsigned long, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x753B0, slot: 5, byte_offset: 40, target_rva: 0x5C430, target_id: Some("?OpenIndirectSwapChainFromName@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@KHPEBGPEAXW4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@KPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::OpenIndirectSwapChainFromName(struct IDXGIDevice *, unsigned long, int, unsigned short const *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, unsigned long, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x753B0, slot: 6, byte_offset: 48, target_rva: 0x58700, target_id: Some("?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::ApplicationPresentationMode(struct HWND__*, void *, enum DXGI_APPLICATION_PRESENT_MODE *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x753E8, slot: 0, byte_offset: 0, target_rva: 0x25B80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x753E8, slot: 1, byte_offset: 8, target_rva: 0x254F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x753E8, slot: 2, byte_offset: 16, target_rva: 0x25DA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x753E8, slot: 3, byte_offset: 24, target_rva: 0x5CF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x753E8, slot: 4, byte_offset: 32, target_rva: 0x69820, target_id: Some("?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::SetStereoEnabled(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75410, slot: 0, byte_offset: 0, target_rva: 0x25B70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75410, slot: 1, byte_offset: 8, target_rva: 0x254E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75410, slot: 2, byte_offset: 16, target_rva: 0x25D90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75410, slot: 3, byte_offset: 24, target_rva: 0x5A2C0, target_id: Some("?DumpProducer@CDXGIFactory@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIFactory::DumpProducer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75410, slot: 4, byte_offset: 32, target_rva: 0x59F60, target_id: Some("?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::DumpObject(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75410, slot: 5, byte_offset: 40, target_rva: 0x5B980, target_id: Some("?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::GetSummaryInfoQueueMessageID(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75440, slot: 0, byte_offset: 0, target_rva: 0x25B60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75440, slot: 1, byte_offset: 8, target_rva: 0x254D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75440, slot: 2, byte_offset: 16, target_rva: 0x25D80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75440, slot: 3, byte_offset: 24, target_rva: 0x1D910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75460, slot: 0, byte_offset: 0, target_rva: 0x25B50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75460, slot: 1, byte_offset: 8, target_rva: 0x254C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75460, slot: 2, byte_offset: 16, target_rva: 0x25D70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75460, slot: 3, byte_offset: 24, target_rva: 0x595D0, target_id: Some("?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDWM(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *, struct IDXGIOutput *, struct IDXGISwapChainDWM * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75460, slot: 4, byte_offset: 32, target_rva: 0x593E0, target_id: Some("?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDDA(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct IDXGIOutput *, struct IDXGISwapChainDWM1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75460, slot: 5, byte_offset: 40, target_rva: 0x59700, target_id: Some("?CreateSwapChainDWMFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAXPEAPEAUIDXGISwapChainDWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDWMFromHandle(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *, void *, struct IDXGISwapChainDWM * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75460, slot: 6, byte_offset: 48, target_rva: 0x59540, target_id: Some("?CreateSwapChainDDAFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAXPEAPEAUIDXGISwapChainDWM1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDDAFromHandle(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, void *, struct IDXGISwapChainDWM1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75460, slot: 7, byte_offset: 56, target_rva: 0x5A7D0, target_id: Some("?EnumOutputByLuid@CDXGIFactory@@UEAAJU_LUID@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumOutputByLuid(struct _LUID, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75460, slot: 8, byte_offset: 64, target_rva: 0x58BC0, target_id: Some("?CreateExclusiveWindowlessSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateExclusiveWindowlessSwapChain(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *, struct IDXGIOutput *, struct IDXGISwapChainDWM * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x754A8, slot: 0, byte_offset: 0, target_rva: 0x25B40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x754A8, slot: 1, byte_offset: 8, target_rva: 0x254B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x754A8, slot: 2, byte_offset: 16, target_rva: 0x25D60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x754A8, slot: 3, byte_offset: 24, target_rva: 0x31C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x754A8, slot: 4, byte_offset: 32, target_rva: 0x58A00, target_id: Some("?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateDecodeSwapChainForCompositionSurfaceHandle(struct IUnknown *, void *, struct DXGI_DECODE_SWAP_CHAIN_DESC *, struct IDXGIResource *, struct IDXGIOutput *, struct IDXGIDecodeSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x754D0, slot: 0, byte_offset: 0, target_rva: 0x25B30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x754D0, slot: 1, byte_offset: 8, target_rva: 0x254A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x754D0, slot: 2, byte_offset: 16, target_rva: 0x25D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x754D0, slot: 3, byte_offset: 24, target_rva: 0x1CC00, target_id: Some("?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBXPEAPEAU2@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapPoolInternal(struct IUnknown *, void const *, struct IUnknown * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x754D0, slot: 4, byte_offset: 32, target_rva: 0x694F0, target_id: Some("?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::RegisterStereoStatusWinRTDisplayPropertiesCB(void *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x754D0, slot: 5, byte_offset: 40, target_rva: 0x69BB0, target_id: Some("?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatusWinRTDisplayPropertiesCB(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75500, slot: 0, byte_offset: 0, target_rva: 0x25B20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75500, slot: 1, byte_offset: 8, target_rva: 0x25010, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75500, slot: 2, byte_offset: 16, target_rva: 0x25D40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75500, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75500, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 0, byte_offset: 0, target_rva: 0xA6A0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 1, byte_offset: 8, target_rva: 0x1C940, target_id: Some("?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 2, byte_offset: 16, target_rva: 0x9E30, target_id: Some("?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 3, byte_offset: 24, target_rva: 0x51040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 4, byte_offset: 32, target_rva: 0x5CA10, target_id: Some("?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 5, byte_offset: 40, target_rva: 0x5B8C0, target_id: Some("?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 6, byte_offset: 48, target_rva: 0x1CC40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 7, byte_offset: 56, target_rva: 0xA600, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 8, byte_offset: 64, target_rva: 0x19530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 9, byte_offset: 72, target_rva: 0x5B990, target_id: Some("?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetWindowAssociation(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 10, byte_offset: 80, target_rva: 0x59230, target_id: Some("?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChain(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC *, struct IDXGISwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 11, byte_offset: 88, target_rva: 0xAEF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 12, byte_offset: 96, target_rva: 0x15DC0, target_id: Some("?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumAdapters1(unsigned int, struct IDXGIAdapter1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 13, byte_offset: 104, target_rva: 0x5C50, target_id: Some("?IsCurrent@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsCurrent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 14, byte_offset: 112, target_rva: 0x2D70, target_id: Some("?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsWindowedStereoEnabled(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 15, byte_offset: 120, target_rva: 0x59B00, target_id: Some("?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForHwnd(struct IUnknown *, struct HWND__*, struct DXGI_SWAP_CHAIN_DESC1const *, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 16, byte_offset: 128, target_rva: 0x59930, target_id: Some("?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForCoreWindow(struct IUnknown *, struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 17, byte_offset: 136, target_rva: 0x5B8E0, target_id: Some("?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetSharedResourceAdapterLuid(void *, struct _LUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 18, byte_offset: 144, target_rva: 0x69560, target_id: Some("?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterStereoStatusWindow(struct HWND__*, unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 19, byte_offset: 152, target_rva: 0x2B00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 20, byte_offset: 160, target_rva: 0x69B40, target_id: Some("?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatus(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 21, byte_offset: 168, target_rva: 0x69420, target_id: Some("?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterOcclusionStatusWindow(struct HWND__*, unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 22, byte_offset: 176, target_rva: 0xC2E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 23, byte_offset: 184, target_rva: 0xC200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 24, byte_offset: 192, target_rva: 0x597A0, target_id: Some("?CreateSwapChainForComposition@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForComposition(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 25, byte_offset: 200, target_rva: 0x1CC20, target_id: Some("?GetCreationFlags@CDXGIFactory@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGIFactory::GetCreationFlags(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 26, byte_offset: 208, target_rva: 0x3B00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 27, byte_offset: 216, target_rva: 0x5A9B0, target_id: Some("?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumWarpAdapter(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 28, byte_offset: 224, target_rva: 0x58960, target_id: Some("?CheckFeatureSupport@CDXGIFactory@@UEAAJW4DXGI_FEATURE@@PEAXI@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CheckFeatureSupport(enum DXGI_FEATURE, void *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 29, byte_offset: 232, target_rva: 0x5A580, target_id: Some("?EnumAdapterByGpuPreference@CDXGIFactory@@UEAAJIW4DXGI_GPU_PREFERENCE@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumAdapterByGpuPreference(unsigned int, enum DXGI_GPU_PREFERENCE, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 30, byte_offset: 240, target_rva: 0x22010, target_id: Some("?RegisterAdaptersChangedEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterAdaptersChangedEvent(void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 31, byte_offset: 248, target_rva: 0x69A40, target_id: Some("?UnregisterAdaptersChangedEvent@CDXGIFactory@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::UnregisterAdaptersChangedEvent(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75528, slot: 32, byte_offset: 256, target_rva: 0x11DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75630, slot: 0, byte_offset: 0, target_rva: 0x25B00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75630, slot: 1, byte_offset: 8, target_rva: 0x25490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75630, slot: 2, byte_offset: 16, target_rva: 0x25D20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75630, slot: 3, byte_offset: 24, target_rva: 0x43F30, target_id: Some("?GetAdapterRole@CDXGIAdapter@@UEAA?AW4DXGI_INTERNAL_ADAPTER_ROLES@@XZ"), target_name: Some("public: virtual enum DXGI_INTERNAL_ADAPTER_ROLES __cdecl CDXGIAdapter::GetAdapterRole(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75650, slot: 0, byte_offset: 0, target_rva: 0x25AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75650, slot: 1, byte_offset: 8, target_rva: 0x25480, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75650, slot: 2, byte_offset: 16, target_rva: 0x25D10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75650, slot: 3, byte_offset: 24, target_rva: 0xA870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75650, slot: 4, byte_offset: 32, target_rva: 0x11D70, target_id: Some("?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::CloseKernelHandle(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75650, slot: 5, byte_offset: 40, target_rva: 0x18040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 0, byte_offset: 0, target_rva: 0x25B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 1, byte_offset: 8, target_rva: 0x25020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 2, byte_offset: 16, target_rva: 0x25D30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 3, byte_offset: 24, target_rva: 0x1CC50, target_id: Some("?GetUMDDeviceSize@CDXGIBaseAdapter@@UEAA_KIII@Z"), target_name: Some("public: virtual uint64_t __cdecl CDXGIBaseAdapter::GetUMDDeviceSize(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 4, byte_offset: 32, target_rva: 0x9EB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 5, byte_offset: 40, target_rva: 0x19380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 6, byte_offset: 48, target_rva: 0x1C9F0, target_id: Some("?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::RetireUsage(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 7, byte_offset: 56, target_rva: 0x1CA00, target_id: Some("?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::SetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 8, byte_offset: 64, target_rva: 0x1C960, target_id: Some("?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::GetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 9, byte_offset: 72, target_rva: 0x9CC0, target_id: Some("?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::IsWARP(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 10, byte_offset: 80, target_rva: 0x4160, target_id: Some("?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGIBaseAdapter::GetPrimaryVidPnSourceId(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 11, byte_offset: 88, target_rva: 0x1B530, target_id: Some("?WddmVersion@CDXGIBaseAdapter@@UEAA?AW4_QAI_DRIVERVERSION@@XZ"), target_name: Some("public: virtual enum _QAI_DRIVERVERSION __cdecl CDXGIBaseAdapter::WddmVersion(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 12, byte_offset: 96, target_rva: 0x44130, target_id: Some("?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::MismatchedVendorLda(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75680, slot: 13, byte_offset: 104, target_rva: 0x44100, target_id: Some("?IsLda@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::IsLda(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x756F0, slot: 0, byte_offset: 0, target_rva: 0x6260, target_id: Some("?TakeLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x756F0, slot: 1, byte_offset: 8, target_rva: 0xA590, target_id: Some("?ReleaseLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75700, slot: 0, byte_offset: 0, target_rva: 0x25AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75700, slot: 1, byte_offset: 8, target_rva: 0x25010, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75700, slot: 2, byte_offset: 16, target_rva: 0x25D00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75700, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75700, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 0, byte_offset: 0, target_rva: 0x9CF0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIAdapter>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 1, byte_offset: 8, target_rva: 0x1C940, target_id: Some("?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 2, byte_offset: 16, target_rva: 0x98C0, target_id: Some("?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 3, byte_offset: 24, target_rva: 0x8AD0, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter4>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 4, byte_offset: 32, target_rva: 0x5C9B0, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter4>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 5, byte_offset: 40, target_rva: 0x94B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 6, byte_offset: 48, target_rva: 0xAE60, target_id: Some("?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIBaseAdapter::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 7, byte_offset: 56, target_rva: 0x120C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 8, byte_offset: 64, target_rva: 0xD310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 9, byte_offset: 72, target_rva: 0x18330, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 10, byte_offset: 80, target_rva: 0x95B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 11, byte_offset: 88, target_rva: 0xA9B0, target_id: Some("?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::GetDesc2(struct DXGI_ADAPTER_DESC2*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 12, byte_offset: 96, target_rva: 0x2BA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 13, byte_offset: 104, target_rva: 0x69AB0, target_id: Some("?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIAdapter::UnregisterHardwareContentProtectionTeardownStatus(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 14, byte_offset: 112, target_rva: 0x40C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 15, byte_offset: 120, target_rva: 0x44A30, target_id: Some("?SetVideoMemoryReservation@CDXGIAdapter@@UEAAJIW4DXGI_MEMORY_SEGMENT_GROUP@@_K@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::SetVideoMemoryReservation(unsigned int, enum DXGI_MEMORY_SEGMENT_GROUP, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 16, byte_offset: 128, target_rva: 0x69610, target_id: Some("?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::RegisterVideoMemoryBudgetChangeNotificationEvent(void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 17, byte_offset: 136, target_rva: 0x69C00, target_id: Some("?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIAdapter::UnregisterVideoMemoryBudgetChangeNotification(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 18, byte_offset: 144, target_rva: 0x9670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 19, byte_offset: 152, target_rva: 0x1C9E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 20, byte_offset: 160, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 21, byte_offset: 168, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 22, byte_offset: 176, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 23, byte_offset: 184, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x75728, slot: 24, byte_offset: 192, target_rva: 0x17310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x757F0, slot: 0, byte_offset: 0, target_rva: 0xAC00, target_id: Some("?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@UEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGKernelEnumeration::DisplayConfigGetDeviceInfo(struct DISPLAYCONFIG_DEVICE_INFO_HEADER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x757F0, slot: 1, byte_offset: 8, target_rva: 0x531A0, target_id: Some("?D3DKMTEscape@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_ESCAPE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTEscape(struct _D3DKMT_ESCAPE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x757F0, slot: 2, byte_offset: 16, target_rva: 0x531B0, target_id: Some("?D3DKMTGetCachedHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTGetCachedHybridQueryValue(struct _D3DKMT_HYBRID_LIST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x757F0, slot: 3, byte_offset: 24, target_rva: 0x53170, target_id: Some("?D3DKMTCacheHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTCacheHybridQueryValue(struct _D3DKMT_HYBRID_LIST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x757F0, slot: 4, byte_offset: 32, target_rva: 0x531E0, target_id: Some("?D3DKMTQueryAdapterInfo@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTQueryAdapterInfo(struct _D3DKMT_QUERYADAPTERINFO const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775A8, slot: 0, byte_offset: 0, target_rva: 0x73660, target_id: Some("?ProcessCommand@ProxyWindow@@UEAAJW4ProxyWindowCommands@@@Z"), target_name: Some("public: virtual long __cdecl ProxyWindow::ProcessCommand(enum ProxyWindowCommands)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775A8, slot: 1, byte_offset: 8, target_rva: 0x73790, target_id: Some("?ShouldExitThread@ProxyWindow@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl ProxyWindow::ShouldExitThread(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 3, byte_offset: 24, target_rva: 0x5C6B0, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 4, byte_offset: 32, target_rva: 0x5CA40, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 5, byte_offset: 40, target_rva: 0x5B8D0, target_id: Some("?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 6, byte_offset: 48, target_rva: 0x61D30, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 7, byte_offset: 56, target_rva: 0x5B380, target_id: Some("?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 8, byte_offset: 64, target_rva: 0x4910, target_id: Some("?Present@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::Present(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 9, byte_offset: 72, target_rva: 0xD900, target_id: Some("?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBuffer(unsigned int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 10, byte_offset: 80, target_rva: 0x1EC10, target_id: Some("?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetFullscreenState(int, struct IDXGIOutput *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 11, byte_offset: 88, target_rva: 0x20FD0, target_id: Some("?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenState(int *, struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 12, byte_offset: 96, target_rva: 0xC000, target_id: Some("?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDesc(struct DXGI_SWAP_CHAIN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 13, byte_offset: 104, target_rva: 0x1EEC0, target_id: Some("?ResizeBuffers@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 14, byte_offset: 112, target_rva: 0x64B60, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 15, byte_offset: 120, target_rva: 0x219B0, target_id: Some("?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetContainingOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 16, byte_offset: 128, target_rva: 0x61830, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 17, byte_offset: 136, target_rva: 0x5D80, target_id: Some("?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetLastPresentCount(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 18, byte_offset: 144, target_rva: 0x61630, target_id: Some("?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 19, byte_offset: 152, target_rva: 0x618E0, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 20, byte_offset: 160, target_rva: 0x619C0, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 21, byte_offset: 168, target_rva: 0x614C0, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 22, byte_offset: 176, target_rva: 0x632C0, target_id: Some("?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain4]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 23, byte_offset: 184, target_rva: 0x62580, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 24, byte_offset: 192, target_rva: 0x61D50, target_id: Some("?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 25, byte_offset: 200, target_rva: 0x657D0, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 26, byte_offset: 208, target_rva: 0x610A0, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 27, byte_offset: 216, target_rva: 0x4040, target_id: Some("?SetRotation@CDXGISwapChain@@UEAAJW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetRotation(enum DXGI_MODE_ROTATION)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 28, byte_offset: 224, target_rva: 0x61D90, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 29, byte_offset: 232, target_rva: 0x65E60, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 30, byte_offset: 240, target_rva: 0x61F40, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 31, byte_offset: 248, target_rva: 0x2790, target_id: Some("?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetMaximumFrameLatency(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 32, byte_offset: 256, target_rva: 0x3EB0, target_id: Some("?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMaximumFrameLatency(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 33, byte_offset: 264, target_rva: 0x2350, target_id: Some("?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGISwapChain::GetFrameLatencyWaitableObject(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 34, byte_offset: 272, target_rva: 0x34D0, target_id: Some("?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetMatrixTransform(struct DXGI_MATRIX_3X2_F const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 35, byte_offset: 280, target_rva: 0x61A10, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 36, byte_offset: 288, target_rva: 0x61520, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 37, byte_offset: 296, target_rva: 0x5E5F0, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 38, byte_offset: 304, target_rva: 0x5A20, target_id: Some("?SetColorSpace1@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace1(enum DXGI_COLOR_SPACE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 39, byte_offset: 312, target_rva: 0x647F0, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 40, byte_offset: 320, target_rva: 0x4200, target_id: Some("?SetHDRMetaData@CDXGISwapChain@@UEAAJW4DXGI_HDR_METADATA_TYPE@@IPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHDRMetaData(enum DXGI_HDR_METADATA_TYPE, unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x775B8, slot: 41, byte_offset: 328, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x77708, slot: 0, byte_offset: 0, target_rva: 0x22670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x77708, slot: 1, byte_offset: 8, target_rva: 0x23130, target_id: Some("?what@exception@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x780D0, slot: 0, byte_offset: 0, target_rva: 0x23060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x782E8, slot: 0, byte_offset: 0, target_rva: 0x4A7F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x782E8, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x782E8, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x782E8, slot: 3, byte_offset: 24, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x782E8, slot: 4, byte_offset: 32, target_rva: 0x1CB50, target_id: Some("?Rotation@CSourceBits@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBits::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x78310, slot: 0, byte_offset: 0, target_rva: 0x52D60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x78310, slot: 1, byte_offset: 8, target_rva: 0x23130, target_id: Some("?what@exception@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79088, slot: 0, byte_offset: 0, target_rva: 0x62A0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79088, slot: 1, byte_offset: 8, target_rva: 0x62E0, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79098, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x790A8, slot: 0, byte_offset: 0, target_rva: 0x6260, target_id: Some("?TakeLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790A8, slot: 1, byte_offset: 8, target_rva: 0xA590, target_id: Some("?ReleaseLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790B8, slot: 0, byte_offset: 0, target_rva: 0x63E60, target_id: Some("?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPublicUseCountWatcher::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790B8, slot: 1, byte_offset: 8, target_rva: 0x5FE0, target_id: Some("?AddRef@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790B8, slot: 2, byte_offset: 16, target_rva: 0x6040, target_id: Some("?Release@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790B8, slot: 3, byte_offset: 24, target_rva: 0xBC80, target_id: Some("?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790B8, slot: 4, byte_offset: 32, target_rva: 0xBCB0, target_id: Some("?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790B8, slot: 5, byte_offset: 40, target_rva: 0x66D30, target_id: Some("?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCBreakCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790B8, slot: 6, byte_offset: 48, target_rva: 0x66D70, target_id: Some("?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCEstablishCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790B8, slot: 7, byte_offset: 56, target_rva: 0x1D0F0, target_id: Some("?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x790B8, slot: 8, byte_offset: 64, target_rva: 0x66EA0, target_id: Some("?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPublicUseCountWatcher::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79148, slot: 0, byte_offset: 0, target_rva: 0x3DF30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79148, slot: 1, byte_offset: 8, target_rva: 0x40AD0, target_id: Some("?what@ResultException@wil@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl wil::ResultException::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79158, slot: 0, byte_offset: 0, target_rva: 0x62A0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79158, slot: 1, byte_offset: 8, target_rva: 0x43040, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79168, slot: 0, byte_offset: 0, target_rva: 0x25060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79168, slot: 1, byte_offset: 8, target_rva: 0x25030, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79168, slot: 2, byte_offset: 16, target_rva: 0x250C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79168, slot: 3, byte_offset: 24, target_rva: 0x50870, target_id: Some("?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::ModifyGammaControl(struct DXGI_RGB const *, struct DXGI_RGB const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 0, byte_offset: 0, target_rva: 0x25050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 1, byte_offset: 8, target_rva: 0x25020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 2, byte_offset: 16, target_rva: 0x250B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 3, byte_offset: 24, target_rva: 0xB790, target_id: Some("?HasDDAClient@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::HasDDAClient(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 4, byte_offset: 32, target_rva: 0x11DC0, target_id: Some("?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDesc(struct DXGI_OUTPUT_DWM_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 5, byte_offset: 40, target_rva: 0x4DF10, target_id: Some("?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingModeFromDesktop(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 6, byte_offset: 48, target_rva: 0x51610, target_id: Some("?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::WaitForVBlankOrObjects(unsigned int, void * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 7, byte_offset: 56, target_rva: 0x5EF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 8, byte_offset: 64, target_rva: 0x4F9B0, target_id: Some("?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 9, byte_offset: 72, target_rva: 0x22340, target_id: Some("?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetVBlankEvent(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 10, byte_offset: 80, target_rva: 0xB6E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 11, byte_offset: 88, target_rva: 0x105B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79188, slot: 12, byte_offset: 96, target_rva: 0x4280, target_id: Some("?GetStereoCaps@CDXGIOutput@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetStereoCaps(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x791F0, slot: 0, byte_offset: 0, target_rva: 0x25040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x791F0, slot: 1, byte_offset: 8, target_rva: 0x25010, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x791F0, slot: 2, byte_offset: 16, target_rva: 0x250A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x791F0, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x791F0, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 0, byte_offset: 0, target_rva: 0x44220, target_id: Some("?QueryInterface@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIHMDEmulatedOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 1, byte_offset: 8, target_rva: 0x1C940, target_id: Some("?AddRef@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIHMDEmulatedOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 2, byte_offset: 16, target_rva: 0x442E0, target_id: Some("?Release@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIHMDEmulatedOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 3, byte_offset: 24, target_rva: 0x44700, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 4, byte_offset: 32, target_rva: 0x44A00, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 5, byte_offset: 40, target_rva: 0x43F70, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 6, byte_offset: 48, target_rva: 0xBE00, target_id: Some("?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 7, byte_offset: 56, target_rva: 0x4E900, target_id: Some("?GetDesc@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIHMDEmulatedOutput::GetDesc(struct DXGI_OUTPUT_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 8, byte_offset: 64, target_rva: 0x4E9C0, target_id: Some("?GetDisplayModeList@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 9, byte_offset: 72, target_rva: 0x4DD30, target_id: Some("?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode(struct DXGI_MODE_DESC const *, struct DXGI_MODE_DESC *, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 10, byte_offset: 80, target_rva: 0x5E50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 11, byte_offset: 88, target_rva: 0x51410, target_id: Some("?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::TakeOwnership(struct IUnknown *, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 12, byte_offset: 96, target_rva: 0x50BA0, target_id: Some("?ReleaseOwnership@CDXGIOutput@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIOutput::ReleaseOwnership(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 13, byte_offset: 104, target_rva: 0x4FD90, target_id: Some("?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControlCapabilities(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 14, byte_offset: 112, target_rva: 0x50F30, target_id: Some("?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetGammaControl(struct DXGI_GAMMA_CONTROL const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 15, byte_offset: 120, target_rva: 0x4FC90, target_id: Some("?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControl(struct DXGI_GAMMA_CONTROL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 16, byte_offset: 128, target_rva: 0x50DA0, target_id: Some("?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetDisplaySurface(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 17, byte_offset: 136, target_rva: 0x4EA80, target_id: Some("?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 18, byte_offset: 144, target_rva: 0x4F8A0, target_id: Some("?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 19, byte_offset: 152, target_rva: 0x4E960, target_id: Some("?GetDisplayModeList1@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList1(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 20, byte_offset: 160, target_rva: 0x4DC10, target_id: Some("?FindClosestMatchingMode1@CDXGIHMDEmulatedOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIHMDEmulatedOutput::FindClosestMatchingMode1(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 21, byte_offset: 168, target_rva: 0x4EA60, target_id: Some("?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData1(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 22, byte_offset: 176, target_rva: 0x4D530, target_id: Some("?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput(struct IUnknown *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 23, byte_offset: 184, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 24, byte_offset: 192, target_rva: 0x4AA00, target_id: Some("?CheckOverlaySupport@CDXGIHMDEmulatedOutput@@UEAAJW4DXGI_FORMAT@@PEAUIUnknown@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIHMDEmulatedOutput::CheckOverlaySupport(enum DXGI_FORMAT, struct IUnknown *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 25, byte_offset: 200, target_rva: 0x4A9C0, target_id: Some("?CheckOverlayColorSpaceSupport@CDXGIHMDEmulatedOutput@@UEAAJW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAUIUnknown@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIHMDEmulatedOutput::CheckOverlayColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, struct IUnknown *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 26, byte_offset: 208, target_rva: 0x4D500, target_id: Some("?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput1(struct IUnknown *, unsigned int, unsigned int, enum DXGI_FORMAT const *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 27, byte_offset: 216, target_rva: 0x4E8D0, target_id: Some("?GetDesc1@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIHMDEmulatedOutput::GetDesc1(struct DXGI_OUTPUT_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 28, byte_offset: 224, target_rva: 0x3920, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 29, byte_offset: 232, target_rva: 0x1C9E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 30, byte_offset: 240, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 31, byte_offset: 248, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 32, byte_offset: 256, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 33, byte_offset: 264, target_rva: 0x1CB20, target_id: Some("?GetHMonitor@CDXGIHMDEmulatedOutput@@UEAAPEAUHMONITOR__@@XZ"), target_name: Some("public: virtual struct HMONITOR__* __cdecl CDXGIHMDEmulatedOutput::GetHMonitor(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79218, slot: 34, byte_offset: 272, target_rva: 0x43D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79360, slot: 0, byte_offset: 0, target_rva: 0x43D90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79368, slot: 0, byte_offset: 0, target_rva: 0x25140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79368, slot: 1, byte_offset: 8, target_rva: 0x25010, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79368, slot: 2, byte_offset: 16, target_rva: 0x25150, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79368, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79368, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 0, byte_offset: 0, target_rva: 0x50AE0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 1, byte_offset: 8, target_rva: 0x1C940, target_id: Some("?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 2, byte_offset: 16, target_rva: 0x50B20, target_id: Some("?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 3, byte_offset: 24, target_rva: 0x51040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 4, byte_offset: 32, target_rva: 0x51350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 5, byte_offset: 40, target_rva: 0x50660, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 6, byte_offset: 48, target_rva: 0x423D0, target_id: Some("?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 7, byte_offset: 56, target_rva: 0x1C910, target_id: Some("?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIOutputDuplication::GetDesc(struct DXGI_OUTDUPL_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 8, byte_offset: 64, target_rva: 0x41600, target_id: Some("?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::AcquireNextFrame(unsigned int, struct DXGI_OUTDUPL_FRAME_INFO *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 9, byte_offset: 72, target_rva: 0x42070, target_id: Some("?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFrameDirtyRects(unsigned int, struct tagRECT *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 10, byte_offset: 80, target_rva: 0x421F0, target_id: Some("?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFrameMoveRects(unsigned int, struct DXGI_OUTDUPL_MOVE_RECT *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 11, byte_offset: 88, target_rva: 0x42240, target_id: Some("?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFramePointerShape(unsigned int, void *, unsigned int *, struct DXGI_OUTDUPL_POINTER_SHAPE_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 12, byte_offset: 96, target_rva: 0x42CF0, target_id: Some("?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::MapDesktopSurface(struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 13, byte_offset: 104, target_rva: 0x43060, target_id: Some("?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::UnMapDesktopSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 14, byte_offset: 112, target_rva: 0x42E40, target_id: Some("?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::ReleaseFrame(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79390, slot: 15, byte_offset: 120, target_rva: 0x4A7B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79458, slot: 0, byte_offset: 0, target_rva: 0x4A820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79458, slot: 1, byte_offset: 8, target_rva: 0x1CB30, target_id: Some("?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::Map(unsigned int, struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79458, slot: 2, byte_offset: 16, target_rva: 0x1D0F0, target_id: Some("?Unmap@CSourceBitsDIBSection@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79458, slot: 3, byte_offset: 24, target_rva: 0x1CB00, target_id: Some("?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79458, slot: 4, byte_offset: 32, target_rva: 0x1CB50, target_id: Some("?Rotation@CSourceBits@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBits::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79480, slot: 0, byte_offset: 0, target_rva: 0x4A890, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79480, slot: 1, byte_offset: 8, target_rva: 0x50820, target_id: Some("?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::Map(unsigned int, struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79480, slot: 2, byte_offset: 16, target_rva: 0x51510, target_id: Some("?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79480, slot: 3, byte_offset: 24, target_rva: 0x4E930, target_id: Some("?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79480, slot: 4, byte_offset: 32, target_rva: 0x1CB60, target_id: Some("?Rotation@CSourceBitsExistingDXGISurface@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBitsExistingDXGISurface::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794A8, slot: 0, byte_offset: 0, target_rva: 0x4AC50, target_id: Some("?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<4>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794B0, slot: 0, byte_offset: 0, target_rva: 0x4ABC0, target_id: Some("?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<3>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794B8, slot: 0, byte_offset: 0, target_rva: 0x4AB40, target_id: Some("?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<2>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794C0, slot: 0, byte_offset: 0, target_rva: 0x4AB20, target_id: Some("?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<1>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 0, byte_offset: 0, target_rva: 0x4ACD0, target_id: Some("?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<0>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 1, byte_offset: 8, target_rva: 0x47DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 2, byte_offset: 16, target_rva: 0x47D80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 3, byte_offset: 24, target_rva: 0x47D90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 4, byte_offset: 32, target_rva: 0x47DA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 5, byte_offset: 40, target_rva: 0x47DB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 6, byte_offset: 48, target_rva: 0x45580, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 7, byte_offset: 56, target_rva: 0x45500, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 8, byte_offset: 64, target_rva: 0x45510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 9, byte_offset: 72, target_rva: 0x45530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x794C8, slot: 10, byte_offset: 80, target_rva: 0x45550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79520, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79520, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79520, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79520, slot: 3, byte_offset: 24, target_rva: 0x53DC0, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79520, slot: 4, byte_offset: 32, target_rva: 0x53D20, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79520, slot: 5, byte_offset: 40, target_rva: 0x54070, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79520, slot: 6, byte_offset: 48, target_rva: 0x54BC0, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79520, slot: 7, byte_offset: 56, target_rva: 0x542D0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79520, slot: 8, byte_offset: 64, target_rva: 0x53520, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79568, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79568, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79568, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79568, slot: 3, byte_offset: 24, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79588, slot: 0, byte_offset: 0, target_rva: 0x25460, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79588, slot: 1, byte_offset: 8, target_rva: 0x25160, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79588, slot: 2, byte_offset: 16, target_rva: 0x25470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79588, slot: 3, byte_offset: 24, target_rva: 0x53DC0, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79588, slot: 4, byte_offset: 32, target_rva: 0x53D20, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79588, slot: 5, byte_offset: 40, target_rva: 0x54070, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79588, slot: 6, byte_offset: 48, target_rva: 0x54BC0, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79588, slot: 7, byte_offset: 56, target_rva: 0x542D0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79588, slot: 8, byte_offset: 64, target_rva: 0x53520, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x795D0, slot: 0, byte_offset: 0, target_rva: 0x540D0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x795D0, slot: 1, byte_offset: 8, target_rva: 0x1CB80, target_id: Some("?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x795D0, slot: 2, byte_offset: 16, target_rva: 0x54280, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x795D0, slot: 3, byte_offset: 24, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x795D0, slot: 4, byte_offset: 32, target_rva: 0x52C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x795D0, slot: 5, byte_offset: 40, target_rva: 0x540D0, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x795D0, slot: 6, byte_offset: 48, target_rva: 0x1CB80, target_id: Some("?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x795D0, slot: 7, byte_offset: 56, target_rva: 0x54280, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x795D0, slot: 8, byte_offset: 64, target_rva: 0x53E20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x795D0, slot: 9, byte_offset: 72, target_rva: 0x52C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79680, slot: 0, byte_offset: 0, target_rva: 0x25C60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79680, slot: 1, byte_offset: 8, target_rva: 0x255D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79680, slot: 2, byte_offset: 16, target_rva: 0x25E80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79680, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79680, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796A8, slot: 0, byte_offset: 0, target_rva: 0x25C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x796A8, slot: 1, byte_offset: 8, target_rva: 0x255C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x796A8, slot: 2, byte_offset: 16, target_rva: 0x25E70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x796A8, slot: 3, byte_offset: 24, target_rva: 0x1CC70, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796A8, slot: 4, byte_offset: 32, target_rva: 0x5CB90, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796A8, slot: 5, byte_offset: 40, target_rva: 0xBDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x796A8, slot: 6, byte_offset: 48, target_rva: 0x66D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x796A8, slot: 7, byte_offset: 56, target_rva: 0x3E440, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796A8, slot: 8, byte_offset: 64, target_rva: 0x6C120, target_id: Some("?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 0, byte_offset: 0, target_rva: 0x5C520, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 1, byte_offset: 8, target_rva: 0x586B0, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 2, byte_offset: 16, target_rva: 0x5C590, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 3, byte_offset: 24, target_rva: 0x5C690, target_id: Some("?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIUseCountedObjectImpl<struct ILockOwner, struct IDXGIIndirectSwapChain>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 4, byte_offset: 32, target_rva: 0x5C9E0, target_id: Some("?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIUseCountedObjectImpl<struct ILockOwner, struct IDXGIIndirectSwapChain>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 5, byte_offset: 40, target_rva: 0x5B7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 6, byte_offset: 48, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 7, byte_offset: 56, target_rva: 0x6A480, target_id: Some("?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::AcquireBuffer(unsigned int *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 8, byte_offset: 64, target_rva: 0x6BD40, target_id: Some("?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseBuffer(unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 9, byte_offset: 72, target_rva: 0x6BC00, target_id: Some("?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseAndAcquireBuffer(unsigned int, void *, unsigned int *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 10, byte_offset: 80, target_rva: 0x6B290, target_id: Some("?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::GetMetaData(unsigned int, void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 11, byte_offset: 88, target_rva: 0x6B270, target_id: Some("?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::GetGlobalMetaData(unsigned int, void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 12, byte_offset: 96, target_rva: 0x6BFC0, target_id: Some("?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::SetGlobalMetaData(unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 13, byte_offset: 104, target_rva: 0x6A540, target_id: Some("?AddBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::AddBuffer(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 14, byte_offset: 112, target_rva: 0x6BE40, target_id: Some("?RemoveBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::RemoveBuffer(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 15, byte_offset: 120, target_rva: 0x6C230, target_id: Some("?UnOrderedPresent@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@IPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::UnOrderedPresent(struct IDXGIResource *, unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 16, byte_offset: 128, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 17, byte_offset: 136, target_rva: 0x58670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 18, byte_offset: 144, target_rva: 0x1CB70, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x796F0, slot: 19, byte_offset: 152, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 0, byte_offset: 0, target_rva: 0x68240, target_id: Some("?QueryInterface@?$TComObject@VCD3D12Device@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl TComObject<class CD3D12Device>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 1, byte_offset: 8, target_rva: 0x1CCF0, target_id: Some("?AddRef@?$TComObject@VCD3D12Device@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl TComObject<class CD3D12Device>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 2, byte_offset: 16, target_rva: 0x68260, target_id: Some("?Release@?$TComObject@VCD3D12Device@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl TComObject<class CD3D12Device>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 3, byte_offset: 24, target_rva: 0x71B30, target_id: Some("?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 4, byte_offset: 32, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 5, byte_offset: 40, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 6, byte_offset: 48, target_rva: 0x6FE10, target_id: Some("?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAXPEBUDXGI_SURFACE_DESC@@IIII2PEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, void *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 7, byte_offset: 56, target_rva: 0x6F650, target_id: Some("?Blt@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBUtagRECT@@1I01PEBUSUBRESOURCE_BLT_MAP@@_KII@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Blt(struct IDXGIResource *, struct tagRECT const *, struct tagRECT const *, unsigned int, struct IDXGIResource *, struct tagRECT const *, struct SUBRESOURCE_BLT_MAP const *, uint64_t, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 8, byte_offset: 64, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 9, byte_offset: 72, target_rva: 0x71070, target_id: Some("?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 10, byte_offset: 80, target_rva: 0x71A30, target_id: Some("?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource(void *, int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 11, byte_offset: 88, target_rva: 0x716B0, target_id: Some("?IsValidScanoutFormat@CD3D12Device@@UEAAJW4DXGI_FORMAT@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::IsValidScanoutFormat(enum DXGI_FORMAT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 12, byte_offset: 96, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 13, byte_offset: 104, target_rva: 0x70DB0, target_id: Some("?GetContentProtection@CD3D12Device@@UEAA?AUDXGI_INTERNAL_CONTENT_PROTECTION@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_CONTENT_PROTECTION __cdecl CD3D12Device::GetContentProtection(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 14, byte_offset: 112, target_rva: 0x70A30, target_id: Some("?Flush@CD3D12Device@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12Device::Flush(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 15, byte_offset: 120, target_rva: 0x6F500, target_id: Some("?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 16, byte_offset: 128, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 17, byte_offset: 136, target_rva: 0x70B70, target_id: Some("?GetCaps@CD3D12Device@@UEAA?AUDXGI_INTERNAL_DEVICE_CAPS@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_DEVICE_CAPS __cdecl CD3D12Device::GetCaps(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 18, byte_offset: 144, target_rva: 0x70F20, target_id: Some("?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 19, byte_offset: 152, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 20, byte_offset: 160, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 21, byte_offset: 168, target_rva: 0x6F880, target_id: Some("?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 22, byte_offset: 176, target_rva: 0x70FB0, target_id: Some("?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 23, byte_offset: 184, target_rva: 0x70FD0, target_id: Some("?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 24, byte_offset: 192, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 25, byte_offset: 200, target_rva: 0x70780, target_id: Some("?EnsureChildDevice@CD3D12Device@@UEAAJPEAUIDXGIAdapter@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::EnsureChildDevice(struct IDXGIAdapter *, enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 26, byte_offset: 208, target_rva: 0x1CDB0, target_id: Some("?GetChildDevice@CD3D12Device@@UEAAPEAUIDXGIDeviceInternal3@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual struct IDXGIDeviceInternal3* __cdecl CD3D12Device::GetChildDevice(enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 27, byte_offset: 216, target_rva: 0x710B0, target_id: Some("?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 28, byte_offset: 224, target_rva: 0x710F0, target_id: Some("?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 29, byte_offset: 232, target_rva: 0x1CD40, target_id: Some("?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 30, byte_offset: 240, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 31, byte_offset: 248, target_rva: 0x71930, target_id: Some("?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 32, byte_offset: 256, target_rva: 0x1CD90, target_id: Some("?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 33, byte_offset: 264, target_rva: 0x72630, target_id: Some("?RemoveDevice@CD3D12Device@@UEAAXJ@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::RemoveDevice(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 34, byte_offset: 272, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 35, byte_offset: 280, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 36, byte_offset: 288, target_rva: 0x70710, target_id: Some("?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 37, byte_offset: 296, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 38, byte_offset: 304, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 39, byte_offset: 312, target_rva: 0x1CD10, target_id: Some("?CheckCompositionColorSpaceSupport@CD3D12Device@@UEAAXW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@01PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckCompositionColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 40, byte_offset: 320, target_rva: 0x1CD30, target_id: Some("?CheckMultiPlaneOverlayColorSpaceSupport@CD3D12Device@@UEAAXIW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckMultiPlaneOverlayColorSpaceSupport(unsigned int, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 41, byte_offset: 328, target_rva: 0x71720, target_id: Some("?IsXBOX@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::IsXBOX(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 42, byte_offset: 336, target_rva: 0x1CD60, target_id: Some("?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 43, byte_offset: 344, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 44, byte_offset: 352, target_rva: 0x682B0, target_id: Some("?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 45, byte_offset: 360, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 46, byte_offset: 368, target_rva: 0x6FAC0, target_id: Some("?CreateFence@CD3D12Device@@UEAAJ_KIPEAPEAUIDXGIFenceInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateFence(uint64_t, unsigned int, struct IDXGIFenceInternal * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 47, byte_offset: 376, target_rva: 0x71820, target_id: Some("?OpenFence@CD3D12Device@@UEAAJPEAXPEAPEAUIDXGIFenceInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenFence(void *, struct IDXGIFenceInternal * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 48, byte_offset: 384, target_rva: 0x72A00, target_id: Some("?WaitForFence@CD3D12Device@@UEAAJPEAUIDXGIFenceInternal@@_KI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::WaitForFence(struct IDXGIFenceInternal *, uint64_t, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 49, byte_offset: 392, target_rva: 0x728E0, target_id: Some("?SetPresentPostSignal@CD3D12Device@@UEAAXPEAUIDXGIFenceInternal@@_KH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetPresentPostSignal(struct IDXGIFenceInternal *, uint64_t, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79790, slot: 50, byte_offset: 400, target_rva: 0x680E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79928, slot: 0, byte_offset: 0, target_rva: 0x25FC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79928, slot: 1, byte_offset: 8, target_rva: 0x25FA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79928, slot: 2, byte_offset: 16, target_rva: 0x25FE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79928, slot: 3, byte_offset: 24, target_rva: 0x71790, target_id: Some("?LifetimeStateUpdated@CD3D12Device@@UEAAXW4D3D12_LIFETIME_STATE@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::LifetimeStateUpdated(enum D3D12_LIFETIME_STATE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79948, slot: 0, byte_offset: 0, target_rva: 0x25FD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79948, slot: 1, byte_offset: 8, target_rva: 0x25FB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79948, slot: 2, byte_offset: 16, target_rva: 0x25FF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79948, slot: 3, byte_offset: 24, target_rva: 0x1CDD0, target_id: Some("?GetLUID@CD3D12Device@@UEAA?AU_LUID@@XZ"), target_name: Some("public: virtual struct _LUID __cdecl CD3D12Device::GetLUID(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79948, slot: 4, byte_offset: 32, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79948, slot: 5, byte_offset: 40, target_rva: 0x70DF0, target_id: Some("?GetCurrentResourceAndCommandQueue@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX01@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetCurrentResourceAndCommandQueue(struct _GUID const &, void * *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79948, slot: 6, byte_offset: 48, target_rva: 0x71590, target_id: Some("?InsertImplicitSync@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::InsertImplicitSync(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x799E0, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x799E0, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x799E0, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x799E0, slot: 3, byte_offset: 24, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x799E0, slot: 4, byte_offset: 32, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x799E0, slot: 5, byte_offset: 40, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x799E0, slot: 6, byte_offset: 48, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x799E0, slot: 7, byte_offset: 56, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x799E0, slot: 8, byte_offset: 64, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79A28, slot: 0, byte_offset: 0, target_rva: 0x26000, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79A28, slot: 1, byte_offset: 8, target_rva: 0x25010, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79A28, slot: 2, byte_offset: 16, target_rva: 0x26010, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79A28, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79A28, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79A50, slot: 0, byte_offset: 0, target_rva: 0x6BA50, target_id: Some("?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGILightweightDevice>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79A50, slot: 1, byte_offset: 8, target_rva: 0x1C940, target_id: Some("?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79A50, slot: 2, byte_offset: 16, target_rva: 0x6BB80, target_id: Some("?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79A50, slot: 3, byte_offset: 24, target_rva: 0x51040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79A50, slot: 4, byte_offset: 32, target_rva: 0x51350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79A50, slot: 5, byte_offset: 40, target_rva: 0x50660, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79A50, slot: 6, byte_offset: 48, target_rva: 0x1CC40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79A50, slot: 7, byte_offset: 56, target_rva: 0x6B1C0, target_id: Some("?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79A50, slot: 8, byte_offset: 64, target_rva: 0x1CD80, target_id: Some("?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79A50, slot: 9, byte_offset: 72, target_rva: 0x6A400, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AA0, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AA0, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AA0, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AA0, slot: 3, byte_offset: 24, target_rva: 0x44240, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79AA0, slot: 4, byte_offset: 32, target_rva: 0x44AC0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79AC8, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AC8, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AC8, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AC8, slot: 3, byte_offset: 24, target_rva: 0x51040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AC8, slot: 4, byte_offset: 32, target_rva: 0x51350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AC8, slot: 5, byte_offset: 40, target_rva: 0x50660, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AC8, slot: 6, byte_offset: 48, target_rva: 0x1CC40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79AC8, slot: 7, byte_offset: 56, target_rva: 0x6B1C0, target_id: Some("?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79AC8, slot: 8, byte_offset: 64, target_rva: 0x1CD80, target_id: Some("?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BB8, slot: 0, byte_offset: 0, target_rva: 0x260F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79BB8, slot: 1, byte_offset: 8, target_rva: 0x26050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79BB8, slot: 2, byte_offset: 16, target_rva: 0x26130, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79BB8, slot: 3, byte_offset: 24, target_rva: 0x72FF0, target_id: Some("?CreateSharedHandle@CD3D12Fence@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Fence::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 0, byte_offset: 0, target_rva: 0x72450, target_id: Some("?QueryInterface@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Fence>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 1, byte_offset: 8, target_rva: 0x6F550, target_id: Some("?AddRef@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 2, byte_offset: 16, target_rva: 0x72490, target_id: Some("?Release@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 3, byte_offset: 24, target_rva: 0x1CE00, target_id: Some("?UCAddUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 4, byte_offset: 32, target_rva: 0x72980, target_id: Some("?UCReleaseUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 5, byte_offset: 40, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Fence>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 6, byte_offset: 48, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Fence>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 7, byte_offset: 56, target_rva: 0x3E440, target_id: Some("?UCDestroy@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Fence>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 8, byte_offset: 64, target_rva: 0x6F480, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 9, byte_offset: 72, target_rva: 0x1CB70, target_id: Some("?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Fence>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79BD8, slot: 10, byte_offset: 80, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Fence>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79C30, slot: 0, byte_offset: 0, target_rva: 0x260E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C30, slot: 1, byte_offset: 8, target_rva: 0x26080, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C30, slot: 2, byte_offset: 16, target_rva: 0x26160, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C30, slot: 3, byte_offset: 24, target_rva: 0x1CE20, target_id: Some("?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDDIHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79C30, slot: 4, byte_offset: 32, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C30, slot: 5, byte_offset: 40, target_rva: 0x1CB70, target_id: Some("?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79C30, slot: 6, byte_offset: 48, target_rva: 0x1CB70, target_id: Some("?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79C30, slot: 7, byte_offset: 56, target_rva: 0x72D80, target_id: Some("?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandleInternal(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79C30, slot: 8, byte_offset: 64, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 0, byte_offset: 0, target_rva: 0x260D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 1, byte_offset: 8, target_rva: 0x26070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 2, byte_offset: 16, target_rva: 0x26150, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 3, byte_offset: 24, target_rva: 0x26170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 4, byte_offset: 32, target_rva: 0x26180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 5, byte_offset: 40, target_rva: 0x260B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 6, byte_offset: 48, target_rva: 0x260A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 7, byte_offset: 56, target_rva: 0x26090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 8, byte_offset: 64, target_rva: 0x72DB0, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 9, byte_offset: 72, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79C78, slot: 10, byte_offset: 80, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 0, byte_offset: 0, target_rva: 0x260C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 1, byte_offset: 8, target_rva: 0x26060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 2, byte_offset: 16, target_rva: 0x26140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 3, byte_offset: 24, target_rva: 0x72F10, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 4, byte_offset: 32, target_rva: 0x72F90, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 5, byte_offset: 40, target_rva: 0x72E70, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 6, byte_offset: 48, target_rva: 0x72E40, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 7, byte_offset: 56, target_rva: 0x72E20, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 8, byte_offset: 64, target_rva: 0x1CDF0, target_id: Some("?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetSharedHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 9, byte_offset: 72, target_rva: 0x1CDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 10, byte_offset: 80, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 11, byte_offset: 88, target_rva: 0x1CDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 12, byte_offset: 96, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79CD0, slot: 13, byte_offset: 104, target_rva: 0x72D30, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 0, byte_offset: 0, target_rva: 0x72320, target_id: Some("?QueryInterface@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 1, byte_offset: 8, target_rva: 0x6F590, target_id: Some("?AddRef@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 2, byte_offset: 16, target_rva: 0x72560, target_id: Some("?Release@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 3, byte_offset: 24, target_rva: 0x1CE10, target_id: Some("?UCAddUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 4, byte_offset: 32, target_rva: 0x729C0, target_id: Some("?UCReleaseUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 5, byte_offset: 40, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 6, byte_offset: 48, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 7, byte_offset: 56, target_rva: 0x3E440, target_id: Some("?UCDestroy@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 8, byte_offset: 64, target_rva: 0x6F4C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 9, byte_offset: 72, target_rva: 0x1CB70, target_id: Some("?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79D40, slot: 10, byte_offset: 80, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79E60, slot: 0, byte_offset: 0, target_rva: 0x260E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79E60, slot: 1, byte_offset: 8, target_rva: 0x26040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79E60, slot: 2, byte_offset: 16, target_rva: 0x26120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79E60, slot: 3, byte_offset: 24, target_rva: 0x1CE20, target_id: Some("?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDDIHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79E60, slot: 4, byte_offset: 32, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79E60, slot: 5, byte_offset: 40, target_rva: 0x1CB70, target_id: Some("?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79E60, slot: 6, byte_offset: 48, target_rva: 0x1CB70, target_id: Some("?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79E60, slot: 7, byte_offset: 56, target_rva: 0x72D80, target_id: Some("?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandleInternal(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79E60, slot: 8, byte_offset: 64, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 0, byte_offset: 0, target_rva: 0x260D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 1, byte_offset: 8, target_rva: 0x26030, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 2, byte_offset: 16, target_rva: 0x26110, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 3, byte_offset: 24, target_rva: 0x26170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 4, byte_offset: 32, target_rva: 0x26180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 5, byte_offset: 40, target_rva: 0x260B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 6, byte_offset: 48, target_rva: 0x260A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 7, byte_offset: 56, target_rva: 0x26090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 8, byte_offset: 64, target_rva: 0x72DB0, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 9, byte_offset: 72, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79EA8, slot: 10, byte_offset: 80, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 0, byte_offset: 0, target_rva: 0x260C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 1, byte_offset: 8, target_rva: 0x26020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 2, byte_offset: 16, target_rva: 0x26100, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 3, byte_offset: 24, target_rva: 0x72F10, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 4, byte_offset: 32, target_rva: 0x72F90, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 5, byte_offset: 40, target_rva: 0x72E70, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 6, byte_offset: 48, target_rva: 0x72E40, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 7, byte_offset: 56, target_rva: 0x72E20, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 8, byte_offset: 64, target_rva: 0x1CDF0, target_id: Some("?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetSharedHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 9, byte_offset: 72, target_rva: 0x1CDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 10, byte_offset: 80, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 11, byte_offset: 88, target_rva: 0x1CDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 12, byte_offset: 96, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79F00, slot: 13, byte_offset: 104, target_rva: 0x72D30, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 0, byte_offset: 0, target_rva: 0x72320, target_id: Some("?QueryInterface@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 1, byte_offset: 8, target_rva: 0x6F530, target_id: Some("?AddRef@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 2, byte_offset: 16, target_rva: 0x72470, target_id: Some("?Release@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 3, byte_offset: 24, target_rva: 0x72940, target_id: Some("?UCAddUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 4, byte_offset: 32, target_rva: 0x72960, target_id: Some("?UCReleaseUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 5, byte_offset: 40, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 6, byte_offset: 48, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 7, byte_offset: 56, target_rva: 0x706E0, target_id: Some("?UCDestroy@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 8, byte_offset: 64, target_rva: 0x6F440, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 9, byte_offset: 72, target_rva: 0x1CB70, target_id: Some("?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79F70, slot: 10, byte_offset: 80, target_rva: 0x1D0F0, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79FC8, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79FC8, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79FC8, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x79FC8, slot: 3, byte_offset: 24, target_rva: 0x1CDD0, target_id: Some("?GetLUID@CD3D12Device@@UEAA?AU_LUID@@XZ"), target_name: Some("public: virtual struct _LUID __cdecl CD3D12Device::GetLUID(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79FC8, slot: 4, byte_offset: 32, target_rva: 0x5B380, target_id: Some("?GetSwapChainObject@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetSwapChainObject(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79FC8, slot: 5, byte_offset: 40, target_rva: 0x70DF0, target_id: Some("?GetCurrentResourceAndCommandQueue@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX01@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetCurrentResourceAndCommandQueue(struct _GUID const &, void * *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x79FC8, slot: 6, byte_offset: 48, target_rva: 0x71590, target_id: Some("?InsertImplicitSync@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::InsertImplicitSync(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A000, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A000, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A000, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A000, slot: 3, byte_offset: 24, target_rva: 0x71790, target_id: Some("?LifetimeStateUpdated@CD3D12Device@@UEAAXW4D3D12_LIFETIME_STATE@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::LifetimeStateUpdated(enum D3D12_LIFETIME_STATE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 3, byte_offset: 24, target_rva: 0x71B30, target_id: Some("?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 4, byte_offset: 32, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 5, byte_offset: 40, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 6, byte_offset: 48, target_rva: 0x6FE10, target_id: Some("?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAXPEBUDXGI_SURFACE_DESC@@IIII2PEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, void *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 7, byte_offset: 56, target_rva: 0x6F650, target_id: Some("?Blt@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBUtagRECT@@1I01PEBUSUBRESOURCE_BLT_MAP@@_KII@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Blt(struct IDXGIResource *, struct tagRECT const *, struct tagRECT const *, unsigned int, struct IDXGIResource *, struct tagRECT const *, struct SUBRESOURCE_BLT_MAP const *, uint64_t, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 8, byte_offset: 64, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 9, byte_offset: 72, target_rva: 0x71070, target_id: Some("?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 10, byte_offset: 80, target_rva: 0x71A30, target_id: Some("?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource(void *, int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 11, byte_offset: 88, target_rva: 0x716B0, target_id: Some("?IsValidScanoutFormat@CD3D12Device@@UEAAJW4DXGI_FORMAT@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::IsValidScanoutFormat(enum DXGI_FORMAT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 12, byte_offset: 96, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 13, byte_offset: 104, target_rva: 0x70DB0, target_id: Some("?GetContentProtection@CD3D12Device@@UEAA?AUDXGI_INTERNAL_CONTENT_PROTECTION@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_CONTENT_PROTECTION __cdecl CD3D12Device::GetContentProtection(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 14, byte_offset: 112, target_rva: 0x70A30, target_id: Some("?Flush@CD3D12Device@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12Device::Flush(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 15, byte_offset: 120, target_rva: 0x6F500, target_id: Some("?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 16, byte_offset: 128, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 17, byte_offset: 136, target_rva: 0x70B70, target_id: Some("?GetCaps@CD3D12Device@@UEAA?AUDXGI_INTERNAL_DEVICE_CAPS@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_DEVICE_CAPS __cdecl CD3D12Device::GetCaps(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 18, byte_offset: 144, target_rva: 0x70F20, target_id: Some("?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 19, byte_offset: 152, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 20, byte_offset: 160, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 21, byte_offset: 168, target_rva: 0x6F880, target_id: Some("?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 22, byte_offset: 176, target_rva: 0x70FB0, target_id: Some("?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 23, byte_offset: 184, target_rva: 0x70FD0, target_id: Some("?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 24, byte_offset: 192, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 25, byte_offset: 200, target_rva: 0x70780, target_id: Some("?EnsureChildDevice@CD3D12Device@@UEAAJPEAUIDXGIAdapter@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::EnsureChildDevice(struct IDXGIAdapter *, enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 26, byte_offset: 208, target_rva: 0x1CDB0, target_id: Some("?GetChildDevice@CD3D12Device@@UEAAPEAUIDXGIDeviceInternal3@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual struct IDXGIDeviceInternal3* __cdecl CD3D12Device::GetChildDevice(enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 27, byte_offset: 216, target_rva: 0x710B0, target_id: Some("?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 28, byte_offset: 224, target_rva: 0x710F0, target_id: Some("?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 29, byte_offset: 232, target_rva: 0x1CD40, target_id: Some("?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 30, byte_offset: 240, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 31, byte_offset: 248, target_rva: 0x71930, target_id: Some("?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 32, byte_offset: 256, target_rva: 0x1CD90, target_id: Some("?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 33, byte_offset: 264, target_rva: 0x72630, target_id: Some("?RemoveDevice@CD3D12Device@@UEAAXJ@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::RemoveDevice(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 34, byte_offset: 272, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 35, byte_offset: 280, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 36, byte_offset: 288, target_rva: 0x70710, target_id: Some("?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 37, byte_offset: 296, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 38, byte_offset: 304, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 39, byte_offset: 312, target_rva: 0x1CD10, target_id: Some("?CheckCompositionColorSpaceSupport@CD3D12Device@@UEAAXW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@01PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckCompositionColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 40, byte_offset: 320, target_rva: 0x1CD30, target_id: Some("?CheckMultiPlaneOverlayColorSpaceSupport@CD3D12Device@@UEAAXIW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckMultiPlaneOverlayColorSpaceSupport(unsigned int, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 41, byte_offset: 328, target_rva: 0x71720, target_id: Some("?IsXBOX@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::IsXBOX(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 42, byte_offset: 336, target_rva: 0x1CD60, target_id: Some("?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 43, byte_offset: 344, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 44, byte_offset: 352, target_rva: 0x682B0, target_id: Some("?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 45, byte_offset: 360, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 46, byte_offset: 368, target_rva: 0x6FAC0, target_id: Some("?CreateFence@CD3D12Device@@UEAAJ_KIPEAPEAUIDXGIFenceInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateFence(uint64_t, unsigned int, struct IDXGIFenceInternal * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 47, byte_offset: 376, target_rva: 0x71820, target_id: Some("?OpenFence@CD3D12Device@@UEAAJPEAXPEAPEAUIDXGIFenceInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenFence(void *, struct IDXGIFenceInternal * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 48, byte_offset: 384, target_rva: 0x72A00, target_id: Some("?WaitForFence@CD3D12Device@@UEAAJPEAUIDXGIFenceInternal@@_KI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::WaitForFence(struct IDXGIFenceInternal *, uint64_t, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A020, slot: 49, byte_offset: 392, target_rva: 0x728E0, target_id: Some("?SetPresentPostSignal@CD3D12Device@@UEAAXPEAUIDXGIFenceInternal@@_KH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetPresentPostSignal(struct IDXGIFenceInternal *, uint64_t, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1B0, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1B0, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1B0, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1B0, slot: 3, byte_offset: 24, target_rva: 0x1CE20, target_id: Some("?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDDIHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1B0, slot: 4, byte_offset: 32, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1B0, slot: 5, byte_offset: 40, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1B0, slot: 6, byte_offset: 48, target_rva: 0x1CB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1B0, slot: 7, byte_offset: 56, target_rva: 0x72D80, target_id: Some("?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandleInternal(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1B0, slot: 8, byte_offset: 64, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 3, byte_offset: 24, target_rva: 0x26170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 4, byte_offset: 32, target_rva: 0x26180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 5, byte_offset: 40, target_rva: 0x260B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 6, byte_offset: 48, target_rva: 0x260A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 7, byte_offset: 56, target_rva: 0x26090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 8, byte_offset: 64, target_rva: 0x72DB0, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 9, byte_offset: 72, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A1F8, slot: 10, byte_offset: 80, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 3, byte_offset: 24, target_rva: 0x72F10, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 4, byte_offset: 32, target_rva: 0x72F90, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 5, byte_offset: 40, target_rva: 0x72E70, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 6, byte_offset: 48, target_rva: 0x72E40, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 7, byte_offset: 56, target_rva: 0x72E20, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 8, byte_offset: 64, target_rva: 0x1CDF0, target_id: Some("?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetSharedHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 9, byte_offset: 72, target_rva: 0x1CDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 10, byte_offset: 80, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 11, byte_offset: 88, target_rva: 0x1CDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 12, byte_offset: 96, target_rva: 0x1C9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A250, slot: 13, byte_offset: 104, target_rva: 0x72D30, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x7A2C0, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A2C0, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A2C0, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A2C0, slot: 3, byte_offset: 24, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A2C0, slot: 4, byte_offset: 32, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A2C0, slot: 5, byte_offset: 40, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A2C0, slot: 6, byte_offset: 48, target_rva: 0x1D0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A2C0, slot: 7, byte_offset: 56, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A300, slot: 0, byte_offset: 0, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A300, slot: 1, byte_offset: 8, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A300, slot: 2, byte_offset: 16, target_rva: 0x23020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x7A300, slot: 3, byte_offset: 24, target_rva: 0x72FF0, target_id: Some("?CreateSharedHandle@CD3D12Fence@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Fence::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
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

/// Slot 0: public: virtual long __cdecl CDXGITelemetryHelper::Register(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGITelemetryHelper_vslot_0_Register(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 0: public: virtual long __cdecl CTelemetryHelper::Register(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CTelemetryHelper_vslot_0_Register(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd___Func_base_bool__void____uint64_t__void____uint64_t__unsigned_int__struct_wistd___Nil__struct_wistd___Nil_vslot_4_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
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

/// Slot 7: public: virtual void __cdecl CDXGISwapChain::GetBufferLayoutInfoTest(struct DXGI_BUFFER_LAYOUT_INFO_TEST *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_7_GetBufferLayoutInfoTest(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual struct IDXGIOutput * __cdecl CDXGISwapChain::GetDFlipOutput(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_8_GetDFlipOutput(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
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

/// Slot 32: public: virtual unsigned int __cdecl CDXGISwapChain::GetBackBufferImplicitRotationCount(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_32_GetBackBufferImplicitRotationCount(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 3: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::UCAddUse(void)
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

/// Slot 4: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::UCReleaseUse(void)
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

/// Slot 7: public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::UCDestroy(void)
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

/// Slot 0: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::QueryInterface(struct _GUID const &, void * *)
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

/// Slot 1: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::AddRef(void)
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

/// Slot 2: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::Release(void)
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

/// Slot 18: public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_18_GetDesc1(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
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

/// Slot 22: public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain4]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_22_Present1(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_23_IsTemporaryMonoSupported(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_24_GetRestrictToOutput(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 41: public: virtual long __cdecl CDXGISwapChainApplicationClass::ApplySwapChainCreationStateFullScreen(struct DXGI_SWAP_CHAIN_DESC_INTERNAL *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_41_ApplySwapChainCreationStateFullScreen(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 41) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 43: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_43_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 43) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 44: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_44_LUCCompleteLayerConstruction(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 44) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 45: public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_45_LUCBeginLayerDestruction(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 45) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_3_HasProxyFrontBufferSurface_2(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainTest_vslot_4_GetFrameStatisticsTest_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainTest_vslot_5_EmulateXBOXBehavior_2(this: *mut c_void, p0: i32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual void __cdecl CDXGISwapChain::GetBufferLayoutInfoTest(struct DXGI_BUFFER_LAYOUT_INFO_TEST *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_7_GetBufferLayoutInfoTest_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual struct IDXGIOutput * __cdecl CDXGISwapChain::GetDFlipOutput(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_8_GetDFlipOutput_2(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDecodeSwapChain_vslot_3_PresentBuffer_2(this: *mut c_void, p0: u32, p1: u32, p2: u32) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_4_SetSourceRect_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_5_SetTargetRect_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_6_SetDestSize_2(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_7_GetSourceRect_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_8_GetTargetRect_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_9_GetDestSize_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 4: public: virtual long __cdecl CDXGISwapChain::GetResourceParent(struct _GUID const &, void * *)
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

/// Slot 5: public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainInternal_vslot_5_GetCurrentCommandQueue_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainMedia_vslot_3_GetFrameStatisticsMedia_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainMedia_vslot_4_SetPresentDuration_2(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn IDXGISwapChainPartner_vslot_10_GetFrameStatisticsPartner_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_17_GetLogicalSurfaceHandle_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_19_GetCompositionSurface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 20: public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_20_GetFrameStatisticsDWM(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual long __cdecl CDXGISwapChain::GetMultiplaneOverlayCaps(struct DXGI_MULTIPLANE_OVERLAY_CAPS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_21_GetMultiplaneOverlayCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 22: public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_22_CheckMultiplaneOverlaySupport_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 24: public: virtual long __cdecl CDXGISwapChain::CheckPresentDurationSupport(unsigned int, unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_24_CheckPresentDurationSupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 25: public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_25_SetPrivateFrameDuration_2(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_26_SetHardwareProtection_2(this: *mut c_void, p0: i32) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_27_GetHardwareProtection_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_29_SwapBuffers_2(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 30: public: virtual long __cdecl CDXGISwapChain::CheckDwmVidPnOwnership(int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_30_CheckDwmVidPnOwnership(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 32: public: virtual unsigned int __cdecl CDXGISwapChain::GetBackBufferImplicitRotationCount(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_32_GetBackBufferImplicitRotationCount_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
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

/// Slot 5: public: virtual void __cdecl CDXGISwapChain::UCBreakCyclicReferences(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_5_UCBreakCyclicReferences(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual void __cdecl CDXGISwapChain::UCEstablishCyclicReferences(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted2_vslot_6_UCEstablishCyclicReferences(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)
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

/// Slot 3: public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_3_SetPrivateData_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_4_SetPrivateDataInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_5_GetPrivateData_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_6_GetParent_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_14_ResizeTarget_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_16_GetFrameStatistics_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_18_GetDesc1_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 19: public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_19_GetFullscreenDesc_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_20_GetHwnd_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_21_GetCoreWindow_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 22: public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain4]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_22_Present1_2(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_23_IsTemporaryMonoSupported_2(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_24_GetRestrictToOutput_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_25_SetBackgroundColor_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_26_GetBackgroundColor_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_28_GetRotation_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_29_SetSourceSize_2(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_30_GetSourceSize_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 35: public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_35_GetMatrixTransform_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_36_GetCurrentBackBufferIndex_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 41: public: virtual long __cdecl CDXGISwapChainApplicationClass::ApplySwapChainCreationStateFullScreen(struct DXGI_SWAP_CHAIN_DESC_INTERNAL *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_41_ApplySwapChainCreationStateFullScreen_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 41) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 42: public: virtual struct IUnknown * __cdecl CDXGISwapChainApplicationClass::GetControllingUnknown(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_42_GetControllingUnknown(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 42) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_3_HasProxyFrontBufferSurface_3(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainTest_vslot_4_GetFrameStatisticsTest_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainTest_vslot_5_EmulateXBOXBehavior_3(this: *mut c_void, p0: i32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual void __cdecl CDXGISwapChain::GetBufferLayoutInfoTest(struct DXGI_BUFFER_LAYOUT_INFO_TEST *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_7_GetBufferLayoutInfoTest_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual struct IDXGIOutput * __cdecl CDXGISwapChain::GetDFlipOutput(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_8_GetDFlipOutput_3(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDecodeSwapChain_vslot_3_PresentBuffer_3(this: *mut c_void, p0: u32, p1: u32, p2: u32) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_4_SetSourceRect_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_5_SetTargetRect_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_6_SetDestSize_3(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_7_GetSourceRect_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_8_GetTargetRect_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDecodeSwapChain_vslot_9_GetDestSize_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainInternal_vslot_5_GetCurrentCommandQueue_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainMedia_vslot_3_GetFrameStatisticsMedia_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainMedia_vslot_4_SetPresentDuration_3(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn IDXGISwapChainPartner_vslot_10_GetFrameStatisticsPartner_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 17: public: virtual long __cdecl CDXGISwapChain::GetLogicalSurfaceHandle(uint64_t *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_17_GetLogicalSurfaceHandle_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_19_GetCompositionSurface_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_22_CheckMultiplaneOverlaySupport_3(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_25_SetPrivateFrameDuration_3(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_26_SetHardwareProtection_3(this: *mut c_void, p0: i32) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_27_GetHardwareProtection_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_29_SwapBuffers_3(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 32: public: virtual unsigned int __cdecl CDXGISwapChain::GetBackBufferImplicitRotationCount(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_32_GetBackBufferImplicitRotationCount_3(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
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

/// Slot 3: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::UCAddUse(void)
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

/// Slot 4: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::UCReleaseUse(void)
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

/// Slot 7: public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::UCDestroy(void)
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

/// Slot 8: public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)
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

/// Slot 0: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_0_QueryInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_1_AddRef_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_2_Release_2(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGISwapChain4_vslot_3_SetPrivateData_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_4_SetPrivateDataInterface_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_5_GetPrivateData_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_6_GetParent_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_14_ResizeTarget_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_16_GetFrameStatistics_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_18_GetDesc1_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 19: public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_19_GetFullscreenDesc_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_20_GetHwnd_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_21_GetCoreWindow_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 22: public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain4]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_22_Present1_3(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_23_IsTemporaryMonoSupported_3(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_24_GetRestrictToOutput_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_25_SetBackgroundColor_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_26_GetBackgroundColor_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_28_GetRotation_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_29_SetSourceSize_3(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_30_GetSourceSize_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 35: public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_35_GetMatrixTransform_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_36_GetCurrentBackBufferIndex_3(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 41: public: virtual long __cdecl CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy>::ApplySwapChainCreationStateFullScreen(struct DXGI_SWAP_CHAIN_DESC_INTERNAL *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_41_ApplySwapChainCreationStateFullScreen_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 41) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 43: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_43_abi_equivalent_2(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 43) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 44: public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_44_LUCCompleteLayerConstruction_2(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 44) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 45: public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_45_LUCBeginLayerDestruction_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 45) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 6: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetDevice(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_7_GetDevice(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 8: public: virtual long __cdecl CDXGISwapChainDWMLegacy::Present(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_8_Present(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 9: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetBuffer(unsigned int, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_9_GetBuffer(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 10: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetDesc(struct DXGI_SWAP_CHAIN_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_10_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 12: public: virtual long __cdecl CDXGISwapChainDWMLegacy::ResizeTarget(struct DXGI_MODE_DESC const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_12_ResizeTarget(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetContainingOutput(struct IDXGIOutput * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_13_GetContainingOutput(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 14: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_14_GetFrameStatistics(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 15: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetLastPresentCount(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_15_GetLastPresentCount(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 16: public: virtual long __cdecl CDXGISwapChainDWMLegacy::PresentDWM(unsigned int, unsigned int, unsigned int, struct tagRECT const *, unsigned int, struct DXGI_SCROLL_RECT const *, struct IDXGIResource *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_16_PresentDWM(this: *mut c_void, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6, p7) }
}

/// Slot 17: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetLogicalSurfaceHandle(uint64_t *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_17_GetLogicalSurfaceHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_18_CheckDirectFlipSupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 19: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetCompositionSurface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_19_GetCompositionSurface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 20: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_20_GetFrameStatisticsDWM(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetMultiplaneOverlayCaps(struct DXGI_MULTIPLANE_OVERLAY_CAPS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_21_GetMultiplaneOverlayCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 22: public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_22_CheckMultiplaneOverlaySupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 24: public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckPresentDurationSupport(unsigned int, unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_24_CheckPresentDurationSupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 25: public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetPrivateFrameDuration(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_25_SetPrivateFrameDuration(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 26: public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetHardwareProtection(int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_26_SetHardwareProtection(this: *mut c_void, p0: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 27: public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetHardwareProtection(int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_27_GetHardwareProtection(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 29: public: virtual long __cdecl CDXGISwapChainDWMLegacy::SwapBuffers(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_29_SwapBuffers(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 30: public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckDwmVidPnOwnership(int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_30_CheckDwmVidPnOwnership(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 32: public: virtual unsigned int __cdecl CDXGISwapChainDWMLegacy::GetBackBufferImplicitRotationCount(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_32_GetBackBufferImplicitRotationCount(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 12: public: virtual long __cdecl CDXGIOutput::GetStereoCaps(unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDWM_vslot_12_GetStereoCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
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

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIOutput6_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_9_FindClosestMatchingMode(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_11_TakeOwnership(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_12_ReleaseOwnership(this: *mut c_void) -> () {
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
pub unsafe fn IDXGIOutput6_vslot_13_GetGammaControlCapabilities(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_14_SetGammaControl(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_15_GetGammaControl(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_16_SetDisplaySurface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_17_GetDisplaySurfaceData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_18_GetFrameStatistics(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_20_FindClosestMatchingMode1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_21_GetDisplaySurfaceData1(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_22_DuplicateOutput(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_23_SupportsOverlays(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_26_DuplicateOutput1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 27: public: virtual long __cdecl CDXGIOutput::GetDesc1(struct DXGI_OUTPUT_DESC1*)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_27_GetDesc1(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 33: public: virtual struct HMONITOR__* __cdecl CDXGIOutput::GetHMonitor(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_33_GetHMonitor(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 33) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 34: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_34_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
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

/// Slot 3: public: virtual long __cdecl CDXGIFactory::CreateSwapChainDWM(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *, struct IDXGIOutput *, struct IDXGISwapChainDWM * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryDWM2_vslot_3_CreateSwapChainDWM(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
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

/// Slot 5: public: virtual long __cdecl CDXGIFactory::CreateSwapChainDWMFromHandle(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *, void *, struct IDXGISwapChainDWM * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryDWM2_vslot_5_CreateSwapChainDWMFromHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 6: public: virtual long __cdecl CDXGIFactory::CreateSwapChainDDAFromHandle(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, void *, struct IDXGISwapChainDWM1* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryDWM2_vslot_6_CreateSwapChainDDAFromHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 8: public: virtual long __cdecl CDXGIFactory::CreateExclusiveWindowlessSwapChain(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *, struct IDXGIOutput *, struct IDXGISwapChainDWM * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryDWM2_vslot_8_CreateExclusiveWindowlessSwapChain(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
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

/// Slot 3: public: virtual long __cdecl CDXGIFactory::CreateSwapPoolInternal(struct IUnknown *, void const *, struct IUnknown * *)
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

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactory7_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory7_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIFactory7_vslot_2_Release(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIFactory7_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory7_vslot_5_GetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory7_vslot_9_GetWindowAssociation(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory7_vslot_10_CreateSwapChain(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 12: public: virtual long __cdecl CDXGIFactory::EnumAdapters1(unsigned int, struct IDXGIAdapter1* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactory7_vslot_12_EnumAdapters1(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 13: public: virtual int __cdecl CDXGIFactory::IsCurrent(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactory7_vslot_13_IsCurrent(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGIFactory7_vslot_14_IsWindowedStereoEnabled(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGIFactory7_vslot_15_CreateSwapChainForHwnd(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory7_vslot_16_CreateSwapChainForCoreWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory7_vslot_17_GetSharedResourceAdapterLuid(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory7_vslot_18_RegisterStereoStatusWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIFactory7_vslot_20_UnregisterStereoStatus(this: *mut c_void, p0: u32) -> () {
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
pub unsafe fn IDXGIFactory7_vslot_21_RegisterOcclusionStatusWindow(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 24: public: virtual long __cdecl CDXGIFactory::CreateSwapChainForComposition(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactory7_vslot_24_CreateSwapChainForComposition(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 25: public: virtual unsigned int __cdecl CDXGIFactory::GetCreationFlags(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactory7_vslot_25_GetCreationFlags(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIFactory7_vslot_27_EnumWarpAdapter(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 30: public: virtual long __cdecl CDXGIFactory::RegisterAdaptersChangedEvent(void *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactory7_vslot_30_RegisterAdaptersChangedEvent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 31: public: virtual long __cdecl CDXGIFactory::UnregisterAdaptersChangedEvent(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactory7_vslot_31_UnregisterAdaptersChangedEvent(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 32: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactory7_vslot_32_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CDXGIAdapter::CloseKernelHandle(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapterDWM_vslot_4_CloseKernelHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIAdapter>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter4_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIAdapter4_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIAdapter4_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter4>::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter4_vslot_3_SetPrivateData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter4>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter4_vslot_4_SetPrivateDataInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl CDXGIBaseAdapter::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter4_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 11: public: virtual long __cdecl CDXGIAdapter::GetDesc2(struct DXGI_ADAPTER_DESC2*)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter4_vslot_11_GetDesc2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual void __cdecl CDXGIAdapter::UnregisterHardwareContentProtectionTeardownStatus(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter4_vslot_13_UnregisterHardwareContentProtectionTeardownStatus(this: *mut c_void, p0: u32) -> () {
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
pub unsafe fn IDXGIAdapter4_vslot_16_RegisterVideoMemoryBudgetChangeNotificationEvent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIAdapter4_vslot_17_UnregisterVideoMemoryBudgetChangeNotification(this: *mut c_void, p0: u32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 24: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter4_vslot_24_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CDXGKernelEnumeration::DisplayConfigGetDeviceInfo(struct DISPLAYCONFIG_DEVICE_INFO_HEADER *)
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

/// Slot 1: public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTEscape(struct _D3DKMT_ESCAPE const *)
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

/// Slot 2: public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTGetCachedHybridQueryValue(struct _D3DKMT_HYBRID_LIST *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGKernelEnumeration_vslot_2_D3DKMTGetCachedHybridQueryValue(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTCacheHybridQueryValue(struct _D3DKMT_HYBRID_LIST *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGKernelEnumeration_vslot_3_D3DKMTCacheHybridQueryValue(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTQueryAdapterInfo(struct _D3DKMT_QUERYADAPTERINFO const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGKernelEnumeration_vslot_4_D3DKMTQueryAdapterInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 3: public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_3_SetPrivateData_4(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_4_SetPrivateDataInterface_4(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_5_GetPrivateData_4(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_6_GetParent_4(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CDXGISwapChain::GetDevice(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_7_GetDevice(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 8: public: virtual long __cdecl CDXGISwapChain::Present(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_8_Present(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 9: public: virtual long __cdecl CDXGISwapChain::GetBuffer(unsigned int, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_9_GetBuffer(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 10: public: virtual long __cdecl CDXGISwapChain::SetFullscreenState(int, struct IDXGIOutput *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_10_SetFullscreenState(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 11: public: virtual long __cdecl CDXGISwapChain::GetFullscreenState(int *, struct IDXGIOutput * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_11_GetFullscreenState(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 12: public: virtual long __cdecl CDXGISwapChain::GetDesc(struct DXGI_SWAP_CHAIN_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_12_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 14: public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_14_ResizeTarget_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 15: public: virtual long __cdecl CDXGISwapChain::GetContainingOutput(struct IDXGIOutput * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_15_GetContainingOutput(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 16: public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_16_GetFrameStatistics_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 17: public: virtual long __cdecl CDXGISwapChain::GetLastPresentCount(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_17_GetLastPresentCount(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_18_GetDesc1_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 19: public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_19_GetFullscreenDesc_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_20_GetHwnd_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_21_GetCoreWindow_4(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 22: public: virtual long __cdecl CDXGISwapChain::[IDXGISwapChain4]::Present1(unsigned int, unsigned int, struct DXGI_PRESENT_PARAMETERS const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_22_Present1_4(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_23_IsTemporaryMonoSupported_4(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_24_GetRestrictToOutput_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_25_SetBackgroundColor_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_26_GetBackgroundColor_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_28_GetRotation_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_29_SetSourceSize_4(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_30_GetSourceSize_4(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 31: public: virtual long __cdecl CDXGISwapChain::SetMaximumFrameLatency(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_31_SetMaximumFrameLatency(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 33: public: virtual void * __cdecl CDXGISwapChain::GetFrameLatencyWaitableObject(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_33_GetFrameLatencyWaitableObject(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 33) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 34: public: virtual long __cdecl CDXGISwapChain::SetMatrixTransform(struct DXGI_MATRIX_3X2_F const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_34_SetMatrixTransform(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 35: public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_35_GetMatrixTransform_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_36_GetCurrentBackBufferIndex_4(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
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

/// Slot 0: public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::TakeLock(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_vslot_0_TakeLock_2(this: *mut c_void) -> () {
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
pub unsafe fn CLockedIndirectFactoryChild_class_CDXGIAdapter_vslot_1_ReleaseLock_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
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
pub unsafe fn wil__ResultException_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl wil::ResultException::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wil__ResultException_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 3: public: virtual long __cdecl CDXGIOutput::ModifyGammaControl(struct DXGI_RGB const *, struct DXGI_RGB const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputPartner_vslot_3_ModifyGammaControl_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDWM_vslot_3_HasDDAClient_2(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDWM_vslot_4_GetDesc_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CDXGIOutput::FindClosestMatchingModeFromDesktop(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDWM_vslot_5_FindClosestMatchingModeFromDesktop_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDWM_vslot_6_WaitForVBlankOrObjects_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDWM_vslot_8_GetFrameStatisticsDWM_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutputDWM_vslot_9_GetVBlankEvent_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 12: public: virtual long __cdecl CDXGIOutput::GetStereoCaps(unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutputDWM_vslot_12_GetStereoCaps_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 0: public: virtual long __cdecl ATL::CComObject<class CDXGIHMDEmulatedOutput>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_0_QueryInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIHMDEmulatedOutput>::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_1_AddRef_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIHMDEmulatedOutput>::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_2_Release_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateData(struct _GUID const &, unsigned int, void const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_3_SetPrivateData_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_4_SetPrivateDataInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::GetPrivateData(struct _GUID const &, unsigned int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_5_GetPrivateData_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_6_GetParent_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CDXGIHMDEmulatedOutput::GetDesc(struct DXGI_OUTPUT_DESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_7_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode(struct DXGI_MODE_DESC const *, struct DXGI_MODE_DESC *, struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_9_FindClosestMatchingMode_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_11_TakeOwnership_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_12_ReleaseOwnership_2(this: *mut c_void) -> () {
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
pub unsafe fn IDXGIOutput6_vslot_13_GetGammaControlCapabilities_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_14_SetGammaControl_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_15_GetGammaControl_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_16_SetDisplaySurface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_17_GetDisplaySurfaceData_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_18_GetFrameStatistics_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 20: public: virtual long __cdecl CDXGIHMDEmulatedOutput::FindClosestMatchingMode1(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_20_FindClosestMatchingMode1_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_21_GetDisplaySurfaceData1_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_22_DuplicateOutput_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 26: public: virtual long __cdecl CDXGIOutput::DuplicateOutput1(struct IUnknown *, unsigned int, unsigned int, enum DXGI_FORMAT const *, struct IDXGIOutputDuplication * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_26_DuplicateOutput1_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 27: public: virtual long __cdecl CDXGIHMDEmulatedOutput::GetDesc1(struct DXGI_OUTPUT_DESC1*)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_27_GetDesc1_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 33: public: virtual struct HMONITOR__* __cdecl CDXGIHMDEmulatedOutput::GetHMonitor(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_33_GetHMonitor_2(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 33) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 34: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_34_abi_equivalent_2(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_3_GetUnmarshalClass(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_4_GetMarshalSizeMax(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 5: public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_5_MarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 6: public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_6_UnmarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 7: public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_7_ReleaseMarshalData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__FtmBase_vslot_8_DisconnectObject(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_3_GetUnmarshalClass(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_4_GetMarshalSizeMax(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 5: public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_5_MarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 6: public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_6_UnmarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 7: public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_7_ReleaseMarshalData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Microsoft__WRL__Details__ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microsoft__WRL__Details__ImplementsMarker_class_Microsoft__WRL__FtmBase_vslot_8_DisconnectObject(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_vslot_4_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_vslot_5_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_vslot_6_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_vslot_7_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 9: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn Windows__Foundation__ITypedEventHandler_class_Windows__UI__Composition__Core__CompositorController____struct_IInspectable_vslot_9_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback_9(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback_9(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn IUseCounted2_vslot_3_UCAddUse_3(this: *mut c_void) -> u32 {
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
pub unsafe fn IUseCounted2_vslot_4_UCReleaseUse_3(this: *mut c_void) -> u32 {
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
pub unsafe fn IUseCounted2_vslot_7_UCDestroy_3(this: *mut c_void) -> () {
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
pub unsafe fn IUseCounted2_vslot_8_UCQueryInterface_4(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 13: public: virtual long __cdecl CDXGIIndirectSwapChain::AddBuffer(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_13_AddBuffer(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 14: public: virtual long __cdecl CDXGIIndirectSwapChain::RemoveBuffer(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_14_RemoveBuffer(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 15: public: virtual long __cdecl CDXGIIndirectSwapChain::UnOrderedPresent(struct IDXGIResource *, unsigned int, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_15_UnOrderedPresent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 17: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_17_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_18_LUCCompleteLayerConstruction(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 19: public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCBeginLayerDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_19_LUCBeginLayerDestruction(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl TComObject<class CD3D12Device>::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDeviceInternal3_vslot_1_AddRef(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIDeviceInternal3_vslot_2_Release(this: *mut c_void) -> u32 {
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
pub unsafe fn IDXGIDeviceInternal3_vslot_3_Present(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 6: public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, void *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_6_CreateSurfaceInternal(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9) }
}

/// Slot 9: public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_9_GetGammaCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDeviceInternal3_vslot_10_OpenSharedResource(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 14: public: virtual int __cdecl CD3D12Device::Flush(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_14_Flush(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 15: public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_15_AcquireResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_18_GetDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 21: public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_21_CheckDirectFlipSupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 22: public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_22_GetDeviceRemovedReason(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 23: public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_23_GetFlipExSemaphoreHandle(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 27: public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_27_GetMultiplaneOverlayCaps(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 28: public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_28_GetMultiplaneOverlayGroupCaps(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 28) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 29: public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_29_CheckMultiplaneOverlaySupport(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 31: public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_31_OpenSharedResource1(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 32: public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_32_CheckPresentDurationSupport(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 33: public: virtual void __cdecl CD3D12Device::RemoveDevice(long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_33_RemoveDevice(this: *mut c_void, p0: i32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 33) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 36: public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_36_DriverSupportsOverlays(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 41: public: virtual int __cdecl CD3D12Device::IsXBOX(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_41_IsXBOX(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 41) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 42: public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_42_GetHardwareProtectionCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 42) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 44: public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_44_ResolveSharedResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 44) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 47: public: virtual long __cdecl CD3D12Device::OpenFence(void *, struct IDXGIFenceInternal * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_47_OpenFence(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 47) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 50: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_50_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 50) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CD3D12Device::GetCurrentResourceAndCommandQueue(struct _GUID const &, void * *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ID3D12SwapChainAssistant_vslot_5_GetCurrentResourceAndCommandQueue(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 6: public: virtual long __cdecl CD3D12Device::InsertImplicitSync(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ID3D12SwapChainAssistant_vslot_6_InsertImplicitSync(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback_10(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback_10(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn CDestructionNotifier_vslot_3_RegisterDestructionCallback_11(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn CDestructionNotifier_vslot_4_UnregisterDestructionCallback_11(this: *mut c_void, p0: u32) -> i32 {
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

/// Slot 3: public: virtual long __cdecl CD3D12Fence::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFenceInternal_vslot_3_CreateSharedHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 0: public: virtual long __cdecl CUseCountedObject<class CD3D12Fence>::QueryInterface(struct _GUID const &, void * *)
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

/// Slot 1: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::AddRef(void)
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

/// Slot 2: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::Release(void)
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

/// Slot 3: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::UCAddUse(void)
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

/// Slot 4: public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::UCReleaseUse(void)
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

/// Slot 5: public: virtual void __cdecl CUseCountedObject<class CD3D12Fence>::LUCBeginLayerDestruction(void)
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

/// Slot 6: public: virtual void __cdecl CUseCountedObject<class CD3D12Fence>::LUCBeginLayerDestruction(void)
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

/// Slot 7: public: virtual void __cdecl CUseCountedObject<class CD3D12Fence>::UCDestroy(void)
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

/// Slot 9: public: virtual long __cdecl CUseCountedObject<class CD3D12Fence>::LUCCompleteLayerConstruction(void)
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

/// Slot 10: public: virtual void __cdecl CUseCountedObject<class CD3D12Fence>::LUCBeginLayerDestruction(void)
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

/// Slot 3: public: virtual long __cdecl CD3D12Resource::GetDDIHandle(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_3_GetDDIHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_5_LUCCompleteLayerConstruction(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_6_LUCCompleteLayerConstruction(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual long __cdecl CD3D12Resource::CreateSharedHandleInternal(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_7_CreateSharedHandleInternal(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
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

/// Slot 8: public: virtual long __cdecl CD3D12Resource::GetSharedHandle(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_8_GetSharedHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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
pub unsafe fn IUseCounted_vslot_0_QueryInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IUseCounted_vslot_1_AddRef_2(this: *mut c_void) -> u32 {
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
pub unsafe fn IUseCounted_vslot_2_Release_2(this: *mut c_void) -> u32 {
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
pub unsafe fn IUseCounted_vslot_3_UCAddUse_2(this: *mut c_void) -> u32 {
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
pub unsafe fn IUseCounted_vslot_4_UCReleaseUse_2(this: *mut c_void) -> u32 {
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
pub unsafe fn IUseCounted_vslot_5_LUCBeginLayerDestruction_2(this: *mut c_void) -> () {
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
pub unsafe fn IUseCounted_vslot_6_LUCBeginLayerDestruction_2(this: *mut c_void) -> () {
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

/// Slot 9: public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)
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

/// Slot 10: public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)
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

/// Slot 3: public: virtual long __cdecl CD3D12Resource::GetDDIHandle(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_3_GetDDIHandle_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_5_LUCCompleteLayerConstruction_2(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_6_LUCCompleteLayerConstruction_2(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual long __cdecl CD3D12Resource::CreateSharedHandleInternal(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_7_CreateSharedHandleInternal_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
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

/// Slot 8: public: virtual long __cdecl CD3D12Resource::GetSharedHandle(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_8_GetSharedHandle_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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
pub unsafe fn IUseCounted_vslot_0_QueryInterface_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IUseCounted_vslot_1_AddRef_3(this: *mut c_void) -> u32 {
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
pub unsafe fn IUseCounted_vslot_2_Release_3(this: *mut c_void) -> u32 {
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
pub unsafe fn IUseCounted_vslot_3_UCAddUse_3(this: *mut c_void) -> u32 {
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
pub unsafe fn IUseCounted_vslot_4_UCReleaseUse_3(this: *mut c_void) -> u32 {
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
pub unsafe fn IUseCounted_vslot_5_LUCBeginLayerDestruction_3(this: *mut c_void) -> () {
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
pub unsafe fn IUseCounted_vslot_6_LUCBeginLayerDestruction_3(this: *mut c_void) -> () {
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
pub unsafe fn IUseCounted_vslot_7_UCDestroy_3(this: *mut c_void) -> () {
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
pub unsafe fn IUseCounted_vslot_8_abi_equivalent_3(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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
pub unsafe fn IUseCounted_vslot_9_LUCCompleteLayerConstruction_3(this: *mut c_void) -> i32 {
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
pub unsafe fn IUseCounted_vslot_10_LUCBeginLayerDestruction_3(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl CD3D12Device::GetSwapChainObject(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ID3D12SwapChainAssistant_vslot_4_GetSwapChainObject(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CD3D12Device::GetCurrentResourceAndCommandQueue(struct _GUID const &, void * *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ID3D12SwapChainAssistant_vslot_5_GetCurrentResourceAndCommandQueue_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 6: public: virtual long __cdecl CD3D12Device::InsertImplicitSync(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ID3D12SwapChainAssistant_vslot_6_InsertImplicitSync_2(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_3_Present_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 6: public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, void *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_6_CreateSurfaceInternal_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: u32, p6: u32, p7: u32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9) }
}

/// Slot 9: public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_9_GetGammaCaps_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGIDeviceInternal3_vslot_10_OpenSharedResource_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 14: public: virtual int __cdecl CD3D12Device::Flush(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_14_Flush_2(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 15: public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_15_AcquireResource_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_18_GetDesc_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 21: public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_21_CheckDirectFlipSupport_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 22: public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_22_GetDeviceRemovedReason_2(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 23: public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_23_GetFlipExSemaphoreHandle_2(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 27: public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_27_GetMultiplaneOverlayCaps_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 28: public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_28_GetMultiplaneOverlayGroupCaps_2(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 28) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 29: public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_29_CheckMultiplaneOverlaySupport_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 31: public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_31_OpenSharedResource1_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 32: public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_32_CheckPresentDurationSupport_2(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 33: public: virtual void __cdecl CD3D12Device::RemoveDevice(long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_33_RemoveDevice_2(this: *mut c_void, p0: i32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 33) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 36: public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_36_DriverSupportsOverlays_2(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 41: public: virtual int __cdecl CD3D12Device::IsXBOX(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_41_IsXBOX_2(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 41) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 42: public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_42_GetHardwareProtectionCaps_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 42) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 44: public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_44_ResolveSharedResource_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 44) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 47: public: virtual long __cdecl CD3D12Device::OpenFence(void *, struct IDXGIFenceInternal * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_47_OpenFence_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 47) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 3: public: virtual long __cdecl CD3D12Resource::GetDDIHandle(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_3_GetDDIHandle_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual long __cdecl CD3D12Resource::CreateSharedHandleInternal(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_7_CreateSharedHandleInternal_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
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

/// Slot 8: public: virtual long __cdecl CD3D12Resource::GetSharedHandle(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_8_GetSharedHandle_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 3: public: virtual long __cdecl CD3D12Fence::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFenceInternal_vslot_3_CreateSharedHandle_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}
