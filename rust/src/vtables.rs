//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::`vftable'", rva: 0xA0000, first_slot: 0, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::`vftable'", rva: 0xA1DA8, first_slot: 3, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `CLockedObject'}", rva: 0xA1DD0, first_slot: 8, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryDWM'}", rva: 0xA1DE0, first_slot: 10, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryTest'}", rva: 0xA1E00, first_slot: 14, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `CDestructionNotifier'}", rva: 0xA1E20, first_slot: 18, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryMedia'}", rva: 0xA1E48, first_slot: 23, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIDisplayControl'}", rva: 0xA1E70, first_slot: 28, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryInternal'}", rva: 0xA1E98, first_slot: 33, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIDebugProducer'}", rva: 0xA1EC8, first_slot: 39, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `ILockOwner'}", rva: 0xA1EF8, first_slot: 45, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryPartner'}", rva: 0xA1F28, first_slot: 51, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactoryDWM2'}", rva: 0xA1F60, first_slot: 58, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIFactory>::`vftable'{for `IDXGIFactory7'}", rva: 0xA1FA8, first_slot: 67, slot_count: 33, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `CLockedIndirectFactoryChild<class CDXGIAdapter>'}", rva: 0xA20B0, first_slot: 100, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutputPartner'}", rva: 0xA20C0, first_slot: 102, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `CDestructionNotifier'}", rva: 0xA20E0, first_slot: 106, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutputDWM'}", rva: 0xA2108, first_slot: 111, slot_count: 13, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutput>::`vftable'{for `IDXGIOutput6'}", rva: 0xA2170, first_slot: 124, slot_count: 35, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `CLockedFactoryChild'}", rva: 0xA2288, first_slot: 159, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapterPartner'}", rva: 0xA2298, first_slot: 161, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `CDestructionNotifier'}", rva: 0xA22B8, first_slot: 165, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapterDWM'}", rva: 0xA22E0, first_slot: 170, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapterInternal2'}", rva: 0xA2310, first_slot: 176, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIAdapter>::`vftable'{for `IDXGIAdapter4'}", rva: 0xA2380, first_slot: 190, slot_count: 25, confidence: "likely" },
    VTableInfo { name: "const CDXGIIUnknownNotifier<void, class CDXGIOutput>::`vftable'", rva: 0xA2448, first_slot: 215, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const ProxyWindow::`vftable'", rva: 0xA2460, first_slot: 218, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ThreadAffinitizedWorkerThread<enum MUTEX_COMMANDS>::`vftable'", rva: 0xA2470, first_slot: 220, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `CDestructionNotifier'}", rva: 0xA2480, first_slot: 222, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainMedia'}", rva: 0xA24A8, first_slot: 227, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainInternal'}", rva: 0xA24D8, first_slot: 233, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainXAML'}", rva: 0xA2508, first_slot: 239, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IUseCounted2'}", rva: 0xA2548, first_slot: 247, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainTest'}", rva: 0xA2590, first_slot: 256, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainPartner'}", rva: 0xA25E8, first_slot: 267, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGIDecodeSwapChain'}", rva: 0xA2648, first_slot: 279, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChainDWM1'}", rva: 0xA26A8, first_slot: 291, slot_count: 35, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChain::`vftable'{for `IDXGISwapChain4'}", rva: 0xA27C0, first_slot: 326, slot_count: 42, confidence: "likely" },
    VTableInfo { name: "const CDXGIMutexInSeparateThread::`vftable'", rva: 0xA2910, first_slot: 368, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CModule::`vftable'", rva: 0xA2920, first_slot: 370, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDXGITelemetryHelper::`vftable'", rva: 0xA2950, first_slot: 376, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CDXGKernelEnumeration::`vftable'", rva: 0xA2960, first_slot: 378, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `CDestructionNotifier'}", rva: 0xA2A98, first_slot: 383, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainMedia'}", rva: 0xA2AC0, first_slot: 388, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainInternal'}", rva: 0xA2AF0, first_slot: 394, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainXAML'}", rva: 0xA2B20, first_slot: 400, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IUseCounted2'}", rva: 0xA2B60, first_slot: 408, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainTest'}", rva: 0xA2BA8, first_slot: 417, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainPartner'}", rva: 0xA2C00, first_slot: 428, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGIDecodeSwapChain'}", rva: 0xA2C60, first_slot: 440, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChainDWM1'}", rva: 0xA2CC0, first_slot: 452, slot_count: 35, confidence: "likely" },
    VTableInfo { name: "const CDXGISwapChainApplicationClass::`vftable'{for `IDXGISwapChain4'}", rva: 0xA2DD8, first_slot: 487, slot_count: 43, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainApplicationClass>::`vftable'{for `IDXGISwapChain4'}", rva: 0xA2F30, first_slot: 530, slot_count: 46, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `CDestructionNotifier'}", rva: 0xA30A0, first_slot: 576, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainMedia'}", rva: 0xA30C8, first_slot: 581, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainInternal'}", rva: 0xA30F8, first_slot: 587, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainXAML'}", rva: 0xA3128, first_slot: 593, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IUseCounted2'}", rva: 0xA3168, first_slot: 601, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainTest'}", rva: 0xA31B0, first_slot: 610, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainPartner'}", rva: 0xA3208, first_slot: 621, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGIDecodeSwapChain'}", rva: 0xA3268, first_slot: 633, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChainDWM1'}", rva: 0xA32C8, first_slot: 645, slot_count: 35, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::`vftable'{for `IDXGISwapChain4'}", rva: 0xA33E0, first_slot: 680, slot_count: 46, confidence: "likely" },
    VTableInfo { name: "const ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::`vftable'", rva: 0xA3550, first_slot: 726, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::`vftable'", rva: 0xA3568, first_slot: 729, slot_count: 35, confidence: "likely" },
    VTableInfo { name: "const type_info::`vftable'", rva: 0xA3698, first_slot: 764, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const std::exception::`vftable'", rva: 0xA3838, first_slot: 765, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::bad_alloc::`vftable'", rva: 0xA3850, first_slot: 767, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::bad_array_new_length::`vftable'", rva: 0xA3868, first_slot: 769, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const wistd::__function::__base<void __cdecl (struct AUTOHDR_STRENGTH_WNF const &)>::`vftable'", rva: 0xA3878, first_slot: 771, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CSourceBits::`vftable'", rva: 0xA3960, first_slot: 776, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CTelemetryHelper::`vftable'", rva: 0xA3B58, first_slot: 781, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const SwapChainAssistant::`vftable'", rva: 0xA3B68, first_slot: 783, slot_count: 12, confidence: "likely" },
    VTableInfo { name: "const CHDRConverterImpl::`vftable'", rva: 0xA3BC8, first_slot: 795, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const wil::details::wnf_subscription_state_base::`vftable'", rva: 0xA3BF8, first_slot: 801, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const std::_Ref_count_obj2<class RenderPassDx12::CGrfxPipelineState>::`vftable'", rva: 0xA3C00, first_slot: 802, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const std::_Ref_count_obj2<class RenderPassDx12::CShaderResourceBuilderDx12>::`vftable'", rva: 0xA3C20, first_slot: 806, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CLockedObject::`vftable'", rva: 0xA45C0, first_slot: 815, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const CLockedFactoryChild::`vftable'", rva: 0xA45D0, first_slot: 817, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const wil::ResultException::`vftable'", rva: 0xA49E8, first_slot: 819, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'", rva: 0xA49F8, first_slot: 821, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIHMDEmulatedOutput>::`vftable'{for `CLockedIndirectFactoryChild<class CDXGIAdapter>'}", rva: 0xA4A08, first_slot: 823, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIHMDEmulatedOutput>::`vftable'{for `IDXGIOutputPartner'}", rva: 0xA4A18, first_slot: 825, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIHMDEmulatedOutput>::`vftable'{for `IDXGIOutputDWM'}", rva: 0xA4A38, first_slot: 829, slot_count: 13, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIHMDEmulatedOutput>::`vftable'{for `CDestructionNotifier'}", rva: 0xA4AA0, first_slot: 842, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIHMDEmulatedOutput>::`vftable'{for `IDXGIOutput6'}", rva: 0xA4AC8, first_slot: 847, slot_count: 35, confidence: "likely" },
    VTableInfo { name: "const _com_error::`vftable'", rva: 0xA4C10, first_slot: 882, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'{for `CDestructionNotifier'}", rva: 0xA4C18, first_slot: 883, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGIOutputDuplication>::`vftable'{for `IDXGIOutputDuplication'}", rva: 0xA4C40, first_slot: 888, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const CSourceBitsDIBSection::`vftable'", rva: 0xA4D08, first_slot: 904, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CSourceBitsExistingDXGISurface::`vftable'", rva: 0xA4D30, first_slot: 909, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<4>::`vftable'", rva: 0xA4D58, first_slot: 914, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<3>::`vftable'", rva: 0xA4D60, first_slot: 915, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<2>::`vftable'", rva: 0xA4D68, first_slot: 916, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<1>::`vftable'", rva: 0xA4D70, first_slot: 917, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CCloserDMF<0>::`vftable'", rva: 0xA4D78, first_slot: 918, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>::`vftable'", rva: 0xA4DF8, first_slot: 934, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::FtmBase::`vftable'", rva: 0xA4E18, first_slot: 938, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::`vftable'{for `Microsoft::WRL::Details::ImplementsHelper<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, struct Microsoft::WRL::Details::ImplementsMarker<class Microsoft::WRL::FtmBase> >'}", rva: 0xA4E60, first_slot: 947, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const Microsoft::WRL::RuntimeClass<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::`vftable'{for `Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>'}", rva: 0xA4EA8, first_slot: 956, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'", rva: 0xA4F78, first_slot: 966, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `CDestructionNotifier'}", rva: 0xA4FB8, first_slot: 974, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `IUseCounted2'}", rva: 0xA4FE0, first_slot: 979, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CMTUseCountedObject<class CDXGIIndirectSwapChain>::`vftable'{for `IDXGIIndirectSwapChain'}", rva: 0xA5028, first_slot: 988, slot_count: 20, confidence: "likely" },
    VTableInfo { name: "const CLockOwner::`vftable'", rva: 0xA50C8, first_slot: 1008, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CPublicUseCountWatcher::`vftable'", rva: 0xA50F8, first_slot: 1014, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const TComObject<class CD3D12Device>::`vftable'{for `IDXGIDeviceInternal3'}", rva: 0xA5140, first_slot: 1023, slot_count: 52, confidence: "likely" },
    VTableInfo { name: "const TComObject<class CD3D12Device>::`vftable'{for `ID3D12LifetimeOwner'}", rva: 0xA52E0, first_slot: 1075, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const TComObject<class CD3D12Device>::`vftable'{for `ID3D12SwapChainAssistant'}", rva: 0xA5300, first_slot: 1079, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const IDXGILightweightDevice::`vftable'", rva: 0xA53A0, first_slot: 1086, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGILightweightDevice>::`vftable'{for `CDestructionNotifier'}", rva: 0xA53F0, first_slot: 1096, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const ATL::CComObject<class CDXGILightweightDevice>::`vftable'{for `IDXGILightweightDevice'}", rva: 0xA5418, first_slot: 1101, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDXGILightweightDevice::`vftable'{for `CDestructionNotifier'}", rva: 0xA5470, first_slot: 1112, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CDXGILightweightDevice::`vftable'{for `IDXGILightweightDevice'}", rva: 0xA5498, first_slot: 1117, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Fence>::`vftable'{for `IDXGIFenceInternal'}", rva: 0xA5598, first_slot: 1127, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Fence>::`vftable'{for `IUseCounted'}", rva: 0xA55C0, first_slot: 1132, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResourceInternal2'}", rva: 0xA5618, first_slot: 1143, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGISurface'}", rva: 0xA5660, first_slot: 1152, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResource1'}", rva: 0xA56B8, first_slot: 1163, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CUseCountedObject<class CD3D12Resource>::`vftable'{for `IUseCounted'}", rva: 0xA5728, first_slot: 1177, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResourceInternal2'}", rva: 0xA5840, first_slot: 1188, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGISurface'}", rva: 0xA5888, first_slot: 1197, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IDXGIResource1'}", rva: 0xA58E0, first_slot: 1208, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CDelegatingUseCountedObject<class CD3D12Resource>::`vftable'{for `IUseCounted'}", rva: 0xA5950, first_slot: 1222, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CD3D12Device::`vftable'{for `ID3D12SwapChainAssistant'}", rva: 0xA59A8, first_slot: 1233, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const CD3D12Device::`vftable'{for `ID3D12LifetimeOwner'}", rva: 0xA59E0, first_slot: 1240, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CD3D12Device::`vftable'{for `IDXGIDeviceInternal3'}", rva: 0xA5A00, first_slot: 1244, slot_count: 51, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IDXGIResourceInternal2'}", rva: 0xA5B98, first_slot: 1295, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IDXGISurface'}", rva: 0xA5BE0, first_slot: 1304, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CD3D12Resource::`vftable'{for `IDXGIResource1'}", rva: 0xA5C38, first_slot: 1315, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const CD3D12Fence::`vftable'{for `IUseCounted'}", rva: 0xA5CA8, first_slot: 1329, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CD3D12Fence::`vftable'{for `IDXGIFenceInternal'}", rva: 0xA5CE8, first_slot: 1337, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const wil::details::wnf_subscription_state<struct AUTOHDR_STRENGTH_WNF>::`vftable'", rva: 0xA6150, first_slot: 1342, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const CHDRConverterDx11::`vftable'", rva: 0xA6188, first_slot: 1349, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CHDRConverterDx12::`vftable'", rva: 0xA61B8, first_slot: 1355, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CHDRConverter::`vftable'", rva: 0xA61E8, first_slot: 1361, slot_count: 8, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0xA0000, slot: 0, byte_offset: 0, target_rva: 0x5E0B0, target_id: Some("?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA0000, slot: 1, byte_offset: 8, target_rva: 0x20470, target_id: Some("?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA0000, slot: 2, byte_offset: 16, target_rva: 0x20130, target_id: Some("?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<class CDXGISwapChain, class CDXGIFactory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DA8, slot: 0, byte_offset: 0, target_rva: 0x4B290, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DA8, slot: 1, byte_offset: 8, target_rva: 0x4DB40, target_id: Some("?__clone@?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEBAXPEAV?$__base@$$A6A_NPEAX_K01I@Z@23@@Z"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__clone(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DA8, slot: 2, byte_offset: 16, target_rva: 0x4DB70, target_id: Some("?__move@?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAAXPEAV?$__base@$$A6A_NPEAX_K01I@Z@23@@Z"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__move(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DA8, slot: 3, byte_offset: 24, target_rva: 0x201F0, target_id: Some("?destroy@?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::destroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DA8, slot: 4, byte_offset: 32, target_rva: 0x1E5E0, target_id: Some("??R?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAA_N$$QEAPEAX$$QEA_K01$$QEAI@Z"), target_name: Some("public: virtual bool __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::operator()(void * &&, uint64_t &&, void * &&, uint64_t &&, unsigned int &&)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DD0, slot: 0, byte_offset: 0, target_rva: 0x1CA00, target_id: Some("?TakeLock@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DD0, slot: 1, byte_offset: 8, target_rva: 0x1D9F0, target_id: Some("?ReleaseLock@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DE0, slot: 0, byte_offset: 0, target_rva: 0x2DE30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DE0, slot: 1, byte_offset: 8, target_rva: 0x2D3F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DE0, slot: 2, byte_offset: 16, target_rva: 0x2E290, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1DE0, slot: 3, byte_offset: 24, target_rva: 0x22440, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E00, slot: 0, byte_offset: 0, target_rva: 0x2DEB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E00, slot: 1, byte_offset: 8, target_rva: 0x2D470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E00, slot: 2, byte_offset: 16, target_rva: 0x2E310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E00, slot: 3, byte_offset: 24, target_rva: 0x206B0, target_id: Some("?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual unsigned int __cdecl CDXGIFactory::GetVidPnSourceId(struct IDXGIOutput *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E20, slot: 0, byte_offset: 0, target_rva: 0x2DD90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E20, slot: 1, byte_offset: 8, target_rva: 0x2CC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E20, slot: 2, byte_offset: 16, target_rva: 0x2E1F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E20, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E20, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E48, slot: 0, byte_offset: 0, target_rva: 0x2DDF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E48, slot: 1, byte_offset: 8, target_rva: 0x2D3B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E48, slot: 2, byte_offset: 16, target_rva: 0x2E250, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E48, slot: 3, byte_offset: 24, target_rva: 0x68880, target_id: Some("?CreateSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForCompositionSurfaceHandle(struct IUnknown *, void *, struct DXGI_SWAP_CHAIN_DESC1const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E48, slot: 4, byte_offset: 32, target_rva: 0x67AF0, target_id: Some("?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateDecodeSwapChainForCompositionSurfaceHandle(struct IUnknown *, void *, struct DXGI_DECODE_SWAP_CHAIN_DESC *, struct IDXGIResource *, struct IDXGIOutput *, struct IDXGIDecodeSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E70, slot: 0, byte_offset: 0, target_rva: 0x2DE70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E70, slot: 1, byte_offset: 8, target_rva: 0x2D430, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E70, slot: 2, byte_offset: 16, target_rva: 0x2E2D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E70, slot: 3, byte_offset: 24, target_rva: 0x260F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E70, slot: 4, byte_offset: 32, target_rva: 0x7AE50, target_id: Some("?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::SetStereoEnabled(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E98, slot: 0, byte_offset: 0, target_rva: 0x2DDD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E98, slot: 1, byte_offset: 8, target_rva: 0x2D390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E98, slot: 2, byte_offset: 16, target_rva: 0x2E230, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E98, slot: 3, byte_offset: 24, target_rva: 0x20600, target_id: Some("?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBXPEAPEAU2@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapPoolInternal(struct IUnknown *, void const *, struct IUnknown * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E98, slot: 4, byte_offset: 32, target_rva: 0x7AA90, target_id: Some("?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::RegisterStereoStatusWinRTDisplayPropertiesCB(void *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1E98, slot: 5, byte_offset: 40, target_rva: 0x7B270, target_id: Some("?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatusWinRTDisplayPropertiesCB(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EC8, slot: 0, byte_offset: 0, target_rva: 0x2DE50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EC8, slot: 1, byte_offset: 8, target_rva: 0x2D410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EC8, slot: 2, byte_offset: 16, target_rva: 0x2E2B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EC8, slot: 3, byte_offset: 24, target_rva: 0x69400, target_id: Some("?DumpProducer@CDXGIFactory@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIFactory::DumpProducer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EC8, slot: 4, byte_offset: 32, target_rva: 0x69010, target_id: Some("?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::DumpObject(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EC8, slot: 5, byte_offset: 40, target_rva: 0x6AD00, target_id: Some("?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::GetSummaryInfoQueueMessageID(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EF8, slot: 0, byte_offset: 0, target_rva: 0x2DDB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EF8, slot: 1, byte_offset: 8, target_rva: 0x2D370, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EF8, slot: 2, byte_offset: 16, target_rva: 0x2E210, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EF8, slot: 3, byte_offset: 24, target_rva: 0x6B070, target_id: Some("?LOEnter@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::LOEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EF8, slot: 4, byte_offset: 32, target_rva: 0x6B090, target_id: Some("?LOLeave@CDXGIFactory@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIFactory::LOLeave(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1EF8, slot: 5, byte_offset: 40, target_rva: 0x6B0B0, target_id: Some("?LOTryEnter@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::LOTryEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F28, slot: 0, byte_offset: 0, target_rva: 0x2DE90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F28, slot: 1, byte_offset: 8, target_rva: 0x2D450, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F28, slot: 2, byte_offset: 16, target_rva: 0x2E2F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F28, slot: 3, byte_offset: 24, target_rva: 0x67DE0, target_id: Some("?CreateIndirectSwapChain@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@KPEAPEAUIDXGIResource@@PEAXW4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@PEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAXPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateIndirectSwapChain(struct IDXGIDevice *, unsigned long, struct IDXGIResource * *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F28, slot: 4, byte_offset: 32, target_rva: 0x6B930, target_id: Some("?OpenIndirectSwapChainFromHandle@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@PEAX1W4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@KPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::OpenIndirectSwapChainFromHandle(struct IDXGIDevice *, void *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, unsigned long, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F28, slot: 5, byte_offset: 40, target_rva: 0x6B9E0, target_id: Some("?OpenIndirectSwapChainFromName@CDXGIFactory@@UEAAJPEAUIDXGIDevice@@KHPEBGPEAXW4DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG@@KPEAPEAUIDXGIIndirectSwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::OpenIndirectSwapChainFromName(struct IDXGIDevice *, unsigned long, int, unsigned short const *, void *, enum DXGI_INTERNAL_INDIRECT_SWAP_CHAIN_FLAG, unsigned long, struct IDXGIIndirectSwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F28, slot: 6, byte_offset: 48, target_rva: 0x678E0, target_id: Some("?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::ApplicationPresentationMode(struct HWND__*, void *, enum DXGI_APPLICATION_PRESENT_MODE *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F60, slot: 0, byte_offset: 0, target_rva: 0x2DE10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F60, slot: 1, byte_offset: 8, target_rva: 0x2D3D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F60, slot: 2, byte_offset: 16, target_rva: 0x2E270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F60, slot: 3, byte_offset: 24, target_rva: 0x686C0, target_id: Some("?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDWM(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *, struct IDXGIOutput *, struct IDXGISwapChainDWM * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F60, slot: 4, byte_offset: 32, target_rva: 0x684D0, target_id: Some("?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDDA(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct IDXGIOutput *, struct IDXGISwapChainDWM1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F60, slot: 5, byte_offset: 40, target_rva: 0x687F0, target_id: Some("?CreateSwapChainDWMFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAXPEAPEAUIDXGISwapChainDWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDWMFromHandle(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *, void *, struct IDXGISwapChainDWM * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F60, slot: 6, byte_offset: 48, target_rva: 0x68630, target_id: Some("?CreateSwapChainDDAFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAXPEAPEAUIDXGISwapChainDWM1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainDDAFromHandle(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, void *, struct IDXGISwapChainDWM1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F60, slot: 7, byte_offset: 56, target_rva: 0x69980, target_id: Some("?EnumOutputByLuid@CDXGIFactory@@UEAAJU_LUID@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumOutputByLuid(struct _LUID, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1F60, slot: 8, byte_offset: 64, target_rva: 0x67CB0, target_id: Some("?CreateExclusiveWindowlessSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateExclusiveWindowlessSwapChain(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1*, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *, struct IDXGIOutput *, struct IDXGISwapChainDWM * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 0, byte_offset: 0, target_rva: 0x1EDA0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIFactory>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 1, byte_offset: 8, target_rva: 0x20230, target_id: Some("?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 2, byte_offset: 16, target_rva: 0x1E380, target_id: Some("?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIFactory>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 3, byte_offset: 24, target_rva: 0x5E740, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 4, byte_offset: 32, target_rva: 0x6C1C0, target_id: Some("?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 5, byte_offset: 40, target_rva: 0x6AC40, target_id: Some("?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 6, byte_offset: 48, target_rva: 0x20670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 7, byte_offset: 56, target_rva: 0x1EA90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 8, byte_offset: 64, target_rva: 0xAAF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 9, byte_offset: 72, target_rva: 0x6AD20, target_id: Some("?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetWindowAssociation(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 10, byte_offset: 80, target_rva: 0x68320, target_id: Some("?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChain(struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC *, struct IDXGISwapChain * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 11, byte_offset: 88, target_rva: 0x1F470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 12, byte_offset: 96, target_rva: 0xDD20, target_id: Some("?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumAdapters1(unsigned int, struct IDXGIAdapter1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 13, byte_offset: 104, target_rva: 0x1C630, target_id: Some("?IsCurrent@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsCurrent(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 14, byte_offset: 112, target_rva: 0x6B010, target_id: Some("?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIFactory::IsWindowedStereoEnabled(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 15, byte_offset: 120, target_rva: 0x68BE0, target_id: Some("?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForHwnd(struct IUnknown *, struct HWND__*, struct DXGI_SWAP_CHAIN_DESC1const *, struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 16, byte_offset: 128, target_rva: 0x68A10, target_id: Some("?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::CreateSwapChainForCoreWindow(struct IUnknown *, struct IUnknown *, struct DXGI_SWAP_CHAIN_DESC1const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 17, byte_offset: 136, target_rva: 0x6AC50, target_id: Some("?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::GetSharedResourceAdapterLuid(void *, struct _LUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 18, byte_offset: 144, target_rva: 0x7AB10, target_id: Some("?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterStereoStatusWindow(struct HWND__*, unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 19, byte_offset: 152, target_rva: 0x7A9E0, target_id: Some("?RegisterStereoStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterStereoStatusEvent(void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 20, byte_offset: 160, target_rva: 0x7B200, target_id: Some("?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIFactory::UnregisterStereoStatus(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 21, byte_offset: 168, target_rva: 0x7A910, target_id: Some("?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::RegisterOcclusionStatusWindow(struct HWND__*, unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 22, byte_offset: 176, target_rva: 0x1DBD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 23, byte_offset: 184, target_rva: 0x2530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 24, byte_offset: 192, target_rva: 0x2780, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 25, byte_offset: 200, target_rva: 0x20640, target_id: Some("?GetCreationFlags@CDXGIFactory@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGIFactory::GetCreationFlags(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 26, byte_offset: 208, target_rva: 0x21570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 27, byte_offset: 216, target_rva: 0x69B40, target_id: Some("?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumWarpAdapter(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 28, byte_offset: 224, target_rva: 0x2F90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 29, byte_offset: 232, target_rva: 0x69720, target_id: Some("?EnumAdapterByGpuPreference@CDXGIFactory@@UEAAJIW4DXGI_GPU_PREFERENCE@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::EnumAdapterByGpuPreference(unsigned int, enum DXGI_GPU_PREFERENCE, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 30, byte_offset: 240, target_rva: 0x262D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 31, byte_offset: 248, target_rva: 0x7B0A0, target_id: Some("?UnregisterAdaptersChangedEvent@CDXGIFactory@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CDXGIFactory::UnregisterAdaptersChangedEvent(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA1FA8, slot: 32, byte_offset: 256, target_rva: 0xD930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA20B0, slot: 0, byte_offset: 0, target_rva: 0x1AFA0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA20B0, slot: 1, byte_offset: 8, target_rva: 0x1B3A0, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA20C0, slot: 0, byte_offset: 0, target_rva: 0x2CD00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA20C0, slot: 1, byte_offset: 8, target_rva: 0x2CC40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA20C0, slot: 2, byte_offset: 16, target_rva: 0x2CDC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA20C0, slot: 3, byte_offset: 24, target_rva: 0x5DD90, target_id: Some("?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::ModifyGammaControl(struct DXGI_RGB const *, struct DXGI_RGB const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA20E0, slot: 0, byte_offset: 0, target_rva: 0x2CCC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA20E0, slot: 1, byte_offset: 8, target_rva: 0x2CC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA20E0, slot: 2, byte_offset: 16, target_rva: 0x2CD80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA20E0, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA20E0, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 0, byte_offset: 0, target_rva: 0x2CCE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 1, byte_offset: 8, target_rva: 0x2CC20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 2, byte_offset: 16, target_rva: 0x2CDA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 3, byte_offset: 24, target_rva: 0x5DBE0, target_id: Some("?HasDDAClient@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::HasDDAClient(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 4, byte_offset: 32, target_rva: 0x24800, target_id: Some("?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDesc(struct DXGI_OUTPUT_DWM_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 5, byte_offset: 40, target_rva: 0x5AF80, target_id: Some("?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingModeFromDesktop(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 6, byte_offset: 48, target_rva: 0x21E50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 7, byte_offset: 56, target_rva: 0x1AC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 8, byte_offset: 64, target_rva: 0x5CB40, target_id: Some("?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 9, byte_offset: 72, target_rva: 0x26D80, target_id: Some("?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetVBlankEvent(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 10, byte_offset: 80, target_rva: 0x26C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 11, byte_offset: 88, target_rva: 0x16620, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2108, slot: 12, byte_offset: 96, target_rva: 0x5DB70, target_id: Some("?GetStereoCaps@CDXGIOutput@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetStereoCaps(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 0, byte_offset: 0, target_rva: 0x1F9C0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 1, byte_offset: 8, target_rva: 0x20230, target_id: Some("?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 2, byte_offset: 16, target_rva: 0x1E480, target_id: Some("?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 3, byte_offset: 24, target_rva: 0x52370, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 4, byte_offset: 32, target_rva: 0x52640, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 5, byte_offset: 40, target_rva: 0x51BA0, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 6, byte_offset: 48, target_rva: 0x26E80, target_id: Some("?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 7, byte_offset: 56, target_rva: 0x1DA10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 8, byte_offset: 64, target_rva: 0x5BA60, target_id: Some("?GetDisplayModeList@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 9, byte_offset: 72, target_rva: 0x5ADC0, target_id: Some("?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode(struct DXGI_MODE_DESC const *, struct DXGI_MODE_DESC *, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 10, byte_offset: 80, target_rva: 0x1AEE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 11, byte_offset: 88, target_rva: 0x5EB80, target_id: Some("?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::TakeOwnership(struct IUnknown *, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 12, byte_offset: 96, target_rva: 0x5E1C0, target_id: Some("?ReleaseOwnership@CDXGIOutput@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIOutput::ReleaseOwnership(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 13, byte_offset: 104, target_rva: 0x5D010, target_id: Some("?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControlCapabilities(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 14, byte_offset: 112, target_rva: 0x5E5B0, target_id: Some("?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetGammaControl(struct DXGI_GAMMA_CONTROL const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 15, byte_offset: 120, target_rva: 0x5CED0, target_id: Some("?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControl(struct DXGI_GAMMA_CONTROL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 16, byte_offset: 128, target_rva: 0x5E420, target_id: Some("?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetDisplaySurface(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 17, byte_offset: 136, target_rva: 0x5BB20, target_id: Some("?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 18, byte_offset: 144, target_rva: 0x5CA00, target_id: Some("?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 19, byte_offset: 152, target_rva: 0x5BA00, target_id: Some("?GetDisplayModeList1@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList1(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 20, byte_offset: 160, target_rva: 0x5ACF0, target_id: Some("?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode1(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 21, byte_offset: 168, target_rva: 0x5BB00, target_id: Some("?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData1(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 22, byte_offset: 176, target_rva: 0x5A6E0, target_id: Some("?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput(struct IUnknown *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 23, byte_offset: 184, target_rva: 0x5EAD0, target_id: Some("?SupportsOverlays@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::SupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 24, byte_offset: 192, target_rva: 0x1690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 25, byte_offset: 200, target_rva: 0x21A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 26, byte_offset: 208, target_rva: 0x5A6B0, target_id: Some("?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput1(struct IUnknown *, unsigned int, unsigned int, enum DXGI_FORMAT const *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 27, byte_offset: 216, target_rva: 0x1C6D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 28, byte_offset: 224, target_rva: 0x2C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 29, byte_offset: 232, target_rva: 0x202D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 30, byte_offset: 240, target_rva: 0x202F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 31, byte_offset: 248, target_rva: 0x202C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 32, byte_offset: 256, target_rva: 0x20300, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 33, byte_offset: 264, target_rva: 0x26EE0, target_id: Some("?GetHMonitor@CDXGIOutput@@UEAAPEAUHMONITOR__@@XZ"), target_name: Some("public: virtual struct HMONITOR__* __cdecl CDXGIOutput::GetHMonitor(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2170, slot: 34, byte_offset: 272, target_rva: 0xD0D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2288, slot: 0, byte_offset: 0, target_rva: 0x1AEC0, target_id: Some("?TakeLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2288, slot: 1, byte_offset: 8, target_rva: 0x1E900, target_id: Some("?ReleaseLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2298, slot: 0, byte_offset: 0, target_rva: 0x2DD50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2298, slot: 1, byte_offset: 8, target_rva: 0x2D350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2298, slot: 2, byte_offset: 16, target_rva: 0x2E1B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2298, slot: 3, byte_offset: 24, target_rva: 0x51AD0, target_id: Some("?GetAdapterRole@CDXGIAdapter@@UEAA?AW4DXGI_INTERNAL_ADAPTER_ROLES@@XZ"), target_name: Some("public: virtual enum DXGI_INTERNAL_ADAPTER_ROLES __cdecl CDXGIAdapter::GetAdapterRole(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA22B8, slot: 0, byte_offset: 0, target_rva: 0x2DD10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA22B8, slot: 1, byte_offset: 8, target_rva: 0x2CC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA22B8, slot: 2, byte_offset: 16, target_rva: 0x2E170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA22B8, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA22B8, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA22E0, slot: 0, byte_offset: 0, target_rva: 0x2DD30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA22E0, slot: 1, byte_offset: 8, target_rva: 0x2D330, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA22E0, slot: 2, byte_offset: 16, target_rva: 0x2E190, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA22E0, slot: 3, byte_offset: 24, target_rva: 0x26230, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA22E0, slot: 4, byte_offset: 32, target_rva: 0x265E0, target_id: Some("?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::CloseKernelHandle(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA22E0, slot: 5, byte_offset: 40, target_rva: 0x25CD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 0, byte_offset: 0, target_rva: 0x2DD70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 1, byte_offset: 8, target_rva: 0x2CC20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 2, byte_offset: 16, target_rva: 0x2E1D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 3, byte_offset: 24, target_rva: 0x206A0, target_id: Some("?GetUMDDeviceSize@CDXGIBaseAdapter@@UEAA_KIII@Z"), target_name: Some("public: virtual uint64_t __cdecl CDXGIBaseAdapter::GetUMDDeviceSize(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 4, byte_offset: 32, target_rva: 0x16070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 5, byte_offset: 40, target_rva: 0x1B540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 6, byte_offset: 48, target_rva: 0x20310, target_id: Some("?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::RetireUsage(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 7, byte_offset: 56, target_rva: 0x20330, target_id: Some("?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::SetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 8, byte_offset: 64, target_rva: 0x20250, target_id: Some("?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIBaseAdapter::GetAdapterCapabilities(struct DXGI_ADAPTER_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 9, byte_offset: 72, target_rva: 0x1E450, target_id: Some("?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::IsWARP(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 10, byte_offset: 80, target_rva: 0x51B10, target_id: Some("?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGIBaseAdapter::GetPrimaryVidPnSourceId(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 11, byte_offset: 88, target_rva: 0x1F300, target_id: Some("?WddmVersion@CDXGIBaseAdapter@@UEAA?AW4_QAI_DRIVERVERSION@@XZ"), target_name: Some("public: virtual enum _QAI_DRIVERVERSION __cdecl CDXGIBaseAdapter::WddmVersion(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 12, byte_offset: 96, target_rva: 0x51CE0, target_id: Some("?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::MismatchedVendorLda(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2310, slot: 13, byte_offset: 104, target_rva: 0x33650, target_id: Some("?IsLda@CDXGIBaseAdapter@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl CDXGIBaseAdapter::IsLda(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 0, byte_offset: 0, target_rva: 0x1D230, target_id: Some("?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIAdapter>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 1, byte_offset: 8, target_rva: 0x20230, target_id: Some("?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 2, byte_offset: 16, target_rva: 0x1CA50, target_id: Some("?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIAdapter>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 3, byte_offset: 24, target_rva: 0x6430, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter4>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 4, byte_offset: 32, target_rva: 0x6C160, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIAdapter4>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 5, byte_offset: 40, target_rva: 0x1B1B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 6, byte_offset: 48, target_rva: 0x1EC40, target_id: Some("?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIBaseAdapter::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 7, byte_offset: 56, target_rva: 0xD210, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 8, byte_offset: 64, target_rva: 0x198D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 9, byte_offset: 72, target_rva: 0x15D80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 10, byte_offset: 80, target_rva: 0x1D930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 11, byte_offset: 88, target_rva: 0x1F1E0, target_id: Some("?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::GetDesc2(struct DXGI_ADAPTER_DESC2*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 12, byte_offset: 96, target_rva: 0x7A6D0, target_id: Some("?RegisterHardwareContentProtectionTeardownStatusEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::RegisterHardwareContentProtectionTeardownStatusEvent(void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 13, byte_offset: 104, target_rva: 0x7B120, target_id: Some("?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIAdapter::UnregisterHardwareContentProtectionTeardownStatus(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 14, byte_offset: 112, target_rva: 0x33680, target_id: Some("?QueryVideoMemoryInfo@CDXGIAdapter@@UEAAJIW4DXGI_MEMORY_SEGMENT_GROUP@@PEAUDXGI_QUERY_VIDEO_MEMORY_INFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::QueryVideoMemoryInfo(unsigned int, enum DXGI_MEMORY_SEGMENT_GROUP, struct DXGI_QUERY_VIDEO_MEMORY_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 15, byte_offset: 120, target_rva: 0x52670, target_id: Some("?SetVideoMemoryReservation@CDXGIAdapter@@UEAAJIW4DXGI_MEMORY_SEGMENT_GROUP@@_K@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::SetVideoMemoryReservation(unsigned int, enum DXGI_MEMORY_SEGMENT_GROUP, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 16, byte_offset: 128, target_rva: 0x7ABC0, target_id: Some("?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIAdapter::RegisterVideoMemoryBudgetChangeNotificationEvent(void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 17, byte_offset: 136, target_rva: 0x7B2C0, target_id: Some("?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z"), target_name: Some("public: virtual void __cdecl CDXGIAdapter::UnregisterVideoMemoryBudgetChangeNotification(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 18, byte_offset: 144, target_rva: 0x1D250, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 19, byte_offset: 152, target_rva: 0x202D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 20, byte_offset: 160, target_rva: 0x202F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 21, byte_offset: 168, target_rva: 0x202C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 22, byte_offset: 176, target_rva: 0x20300, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 23, byte_offset: 184, target_rva: 0x20690, target_id: Some("?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ"), target_name: Some("public: virtual struct IDXGIAdapter1* __cdecl CDXGIAdapter::GetRdpAdapter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2380, slot: 24, byte_offset: 192, target_rva: 0xDB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2448, slot: 0, byte_offset: 0, target_rva: 0x5E0B0, target_id: Some("?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2448, slot: 1, byte_offset: 8, target_rva: 0x20470, target_id: Some("?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2448, slot: 2, byte_offset: 16, target_rva: 0x26B60, target_id: Some("?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDXGIIUnknownNotifier<void, class CDXGIOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2460, slot: 0, byte_offset: 0, target_rva: 0x86670, target_id: Some("?ProcessCommand@ProxyWindow@@UEAAJW4ProxyWindowCommands@@@Z"), target_name: Some("public: virtual long __cdecl ProxyWindow::ProcessCommand(enum ProxyWindowCommands)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2460, slot: 1, byte_offset: 8, target_rva: 0x86950, target_id: Some("?ShouldExitThread@ProxyWindow@@UEAA_NXZ"), target_name: Some("public: virtual bool __cdecl ProxyWindow::ShouldExitThread(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2470, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2470, slot: 1, byte_offset: 8, target_rva: 0x20550, target_id: Some("?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ"), target_name: Some("protected: virtual bool __cdecl ThreadAffinitizedWorkerThread<enum MUTEX_COMMANDS>::ShouldExitThread(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2480, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2480, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2480, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2480, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2480, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA24A8, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA24A8, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA24A8, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA24A8, slot: 3, byte_offset: 24, target_rva: 0x72400, target_id: Some("?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsMedia(struct DXGI_FRAME_STATISTICS_MEDIA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA24A8, slot: 4, byte_offset: 32, target_rva: 0x76A10, target_id: Some("?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPresentDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA24A8, slot: 5, byte_offset: 40, target_rva: 0x2DA40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA24D8, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA24D8, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA24D8, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA24D8, slot: 3, byte_offset: 24, target_rva: 0x1800, target_id: Some("?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::AcquireBuffer(struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA24D8, slot: 4, byte_offset: 32, target_rva: 0x26E10, target_id: Some("?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetResourceParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA24D8, slot: 5, byte_offset: 40, target_rva: 0x34320, target_id: Some("?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2508, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2508, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2508, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2508, slot: 3, byte_offset: 24, target_rva: 0x2E630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2508, slot: 4, byte_offset: 32, target_rva: 0x2E690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2508, slot: 5, byte_offset: 40, target_rva: 0x2DC60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2508, slot: 6, byte_offset: 48, target_rva: 0x2DC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2508, slot: 7, byte_offset: 56, target_rva: 0x2DB40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2548, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2548, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2548, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2548, slot: 3, byte_offset: 24, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2548, slot: 4, byte_offset: 32, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2548, slot: 5, byte_offset: 40, target_rva: 0x201A0, target_id: Some("?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::UCBreakCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2548, slot: 6, byte_offset: 48, target_rva: 0x779D0, target_id: Some("?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::UCEstablishCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2548, slot: 7, byte_offset: 56, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2548, slot: 8, byte_offset: 64, target_rva: 0x77A30, target_id: Some("?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 3, byte_offset: 24, target_rva: 0x73010, target_id: Some("?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 4, byte_offset: 32, target_rva: 0x72480, target_id: Some("?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsTest(struct DXGI_FRAME_STATISTICS_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 5, byte_offset: 40, target_rva: 0x702B0, target_id: Some("?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::EmulateXBOXBehavior(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 6, byte_offset: 48, target_rva: 0x71210, target_id: Some("?GetColorSpace1@CDXGISwapChain@@UEAA?AW4DXGI_COLOR_SPACE_TYPE@@XZ"), target_name: Some("public: virtual enum DXGI_COLOR_SPACE_TYPE __cdecl CDXGISwapChain::GetColorSpace1(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 7, byte_offset: 56, target_rva: 0x70EB0, target_id: Some("?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::GetBufferLayoutInfoTest(struct DXGI_BUFFER_LAYOUT_INFO_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 8, byte_offset: 64, target_rva: 0x20650, target_id: Some("?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ"), target_name: Some("public: virtual struct IDXGIOutput * __cdecl CDXGISwapChain::GetDFlipOutput(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 9, byte_offset: 72, target_rva: 0x2DA60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2590, slot: 10, byte_offset: 80, target_rva: 0x70E50, target_id: Some("?GetBufferConverterInfo@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_CONVERTER_INFO@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::GetBufferConverterInfo(struct DXGI_BUFFER_CONVERTER_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 3, byte_offset: 24, target_rva: 0x2E650, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 4, byte_offset: 32, target_rva: 0x2E6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 5, byte_offset: 40, target_rva: 0x2DC80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 6, byte_offset: 48, target_rva: 0x2DC20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 7, byte_offset: 56, target_rva: 0x2DB60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 8, byte_offset: 64, target_rva: 0x2DAA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 9, byte_offset: 72, target_rva: 0x75EE0, target_id: Some("?SetAlphaMode@CDXGISwapChain@@UEAAXW4DXGI_ALPHA_MODE@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::SetAlphaMode(enum DXGI_ALPHA_MODE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 10, byte_offset: 80, target_rva: 0x72440, target_id: Some("?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsPartner(struct DXGI_FRAME_STATISTICS_PARTNER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA25E8, slot: 11, byte_offset: 88, target_rva: 0x2DBC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 3, byte_offset: 24, target_rva: 0x74150, target_id: Some("?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 4, byte_offset: 32, target_rva: 0x76BF0, target_id: Some("?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 5, byte_offset: 40, target_rva: 0x76E50, target_id: Some("?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetTargetRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 6, byte_offset: 48, target_rva: 0x763A0, target_id: Some("?SetDestSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetDestSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 7, byte_offset: 56, target_rva: 0x72CA0, target_id: Some("?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 8, byte_offset: 64, target_rva: 0x72F50, target_id: Some("?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetTargetRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 9, byte_offset: 72, target_rva: 0x71A90, target_id: Some("?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDestSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 10, byte_offset: 80, target_rva: 0x76120, target_id: Some("?SetColorSpace@CDXGISwapChain@@UEAAJW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace(enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2648, slot: 11, byte_offset: 88, target_rva: 0x71220, target_id: Some("?GetColorSpace@CDXGISwapChain@@UEAA?AW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@XZ"), target_name: Some("public: virtual enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS __cdecl CDXGISwapChain::GetColorSpace(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 3, byte_offset: 24, target_rva: 0x2E610, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 4, byte_offset: 32, target_rva: 0x2E670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 5, byte_offset: 40, target_rva: 0x2DC40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 6, byte_offset: 48, target_rva: 0x2DBE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 7, byte_offset: 56, target_rva: 0x2DB20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 8, byte_offset: 64, target_rva: 0x2DCF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 9, byte_offset: 72, target_rva: 0x2DA80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 10, byte_offset: 80, target_rva: 0x2DB00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 11, byte_offset: 88, target_rva: 0x2E5D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 12, byte_offset: 96, target_rva: 0x2E5F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 13, byte_offset: 104, target_rva: 0x2DAC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 14, byte_offset: 112, target_rva: 0x2DB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 15, byte_offset: 120, target_rva: 0x2DBA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 16, byte_offset: 128, target_rva: 0x22290, target_id: Some("?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentDWM(unsigned int, unsigned int, unsigned int, struct tagRECT const *, unsigned int, struct DXGI_SCROLL_RECT const *, struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 17, byte_offset: 136, target_rva: 0x2B60, target_id: Some("?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetLogicalSurfaceHandle(uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 18, byte_offset: 144, target_rva: 0x794A0, target_id: Some("?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 19, byte_offset: 152, target_rva: 0x79820, target_id: Some("?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 20, byte_offset: 160, target_rva: 0x10F90, target_id: Some("?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 21, byte_offset: 168, target_rva: 0x26910, target_id: Some("?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMultiplaneOverlayCaps(struct DXGI_MULTIPLANE_OVERLAY_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 22, byte_offset: 176, target_rva: 0x79590, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 23, byte_offset: 184, target_rva: 0x10D40, target_id: Some("?PresentMultiplaneOverlay@CDXGISwapChain@@UEAAJIIW4DXGI_HDR_METADATA_TYPE@@PEBXIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentMultiplaneOverlay(unsigned int, unsigned int, enum DXGI_HDR_METADATA_TYPE, void const *, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 24, byte_offset: 192, target_rva: 0x6E600, target_id: Some("?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckPresentDurationSupport(unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 25, byte_offset: 200, target_rva: 0x208B0, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 26, byte_offset: 208, target_rva: 0x79A20, target_id: Some("?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 27, byte_offset: 216, target_rva: 0x26F50, target_id: Some("?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 28, byte_offset: 224, target_rva: 0x79B50, target_id: Some("?SetLatencyHint@CDXGISwapChain@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 29, byte_offset: 232, target_rva: 0x79C40, target_id: Some("?SwapBuffers@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 30, byte_offset: 240, target_rva: 0x21D90, target_id: Some("?CheckDwmVidPnOwnership@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckDwmVidPnOwnership(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 31, byte_offset: 248, target_rva: 0x2DAE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 32, byte_offset: 256, target_rva: 0x1AB70, target_id: Some("?GetBackBufferImplicitRotationCount@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetBackBufferImplicitRotationCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 33, byte_offset: 264, target_rva: 0x26CF0, target_id: Some("?GetFrontBufferRenderingCapability@CDXGISwapChain@@UEAA?AW4DXGI_FRONT_BUFFER_RENDERING_CAPABILITY@@XZ"), target_name: Some("public: virtual enum DXGI_FRONT_BUFFER_RENDERING_CAPABILITY __cdecl CDXGISwapChain::GetFrontBufferRenderingCapability(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26A8, slot: 34, byte_offset: 272, target_rva: 0x206E0, target_id: Some("?SetFrontBufferRenderingMode@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetFrontBufferRenderingMode(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 3, byte_offset: 24, target_rva: 0x2FC0, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 4, byte_offset: 32, target_rva: 0x6C1F0, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 5, byte_offset: 40, target_rva: 0x33C70, target_id: Some("?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 6, byte_offset: 48, target_rva: 0x72B10, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 7, byte_offset: 56, target_rva: 0x344D0, target_id: Some("?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 8, byte_offset: 64, target_rva: 0x347B0, target_id: Some("?Present@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::Present(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 9, byte_offset: 72, target_rva: 0x43A0, target_id: Some("?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBuffer(unsigned int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 10, byte_offset: 80, target_rva: 0x23E80, target_id: Some("?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetFullscreenState(int, struct IDXGIOutput *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 11, byte_offset: 88, target_rva: 0x23720, target_id: Some("?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenState(int *, struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 12, byte_offset: 96, target_rva: 0x1F7C0, target_id: Some("?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDesc(struct DXGI_SWAP_CHAIN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 13, byte_offset: 104, target_rva: 0x23820, target_id: Some("?ResizeBuffers@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 14, byte_offset: 112, target_rva: 0x75630, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 15, byte_offset: 120, target_rva: 0x71450, target_id: Some("?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetContainingOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 16, byte_offset: 128, target_rva: 0x34500, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 17, byte_offset: 136, target_rva: 0x1A870, target_id: Some("?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetLastPresentCount(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 18, byte_offset: 144, target_rva: 0x343B0, target_id: Some("?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 19, byte_offset: 152, target_rva: 0x724C0, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 20, byte_offset: 160, target_rva: 0x725E0, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 21, byte_offset: 168, target_rva: 0x71720, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 22, byte_offset: 176, target_rva: 0x1540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 23, byte_offset: 184, target_rva: 0x732F0, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 24, byte_offset: 192, target_rva: 0x72B60, target_id: Some("?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 25, byte_offset: 200, target_rva: 0x75F20, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 26, byte_offset: 208, target_rva: 0x70DC0, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 27, byte_offset: 216, target_rva: 0x76AD0, target_id: Some("?SetRotation@CDXGISwapChain@@UEAAJW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetRotation(enum DXGI_MODE_ROTATION)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 28, byte_offset: 224, target_rva: 0x72BB0, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 29, byte_offset: 232, target_rva: 0x76CD0, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 30, byte_offset: 240, target_rva: 0x72D60, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 31, byte_offset: 248, target_rva: 0x76860, target_id: Some("?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetMaximumFrameLatency(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 32, byte_offset: 256, target_rva: 0x727C0, target_id: Some("?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMaximumFrameLatency(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 33, byte_offset: 264, target_rva: 0x71B70, target_id: Some("?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGISwapChain::GetFrameLatencyWaitableObject(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 34, byte_offset: 272, target_rva: 0x76600, target_id: Some("?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetMatrixTransform(struct DXGI_MATRIX_3X2_F const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 35, byte_offset: 280, target_rva: 0x72630, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 36, byte_offset: 288, target_rva: 0x342A0, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 37, byte_offset: 296, target_rva: 0x6DC90, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 38, byte_offset: 304, target_rva: 0x2FE0, target_id: Some("?SetColorSpace1@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace1(enum DXGI_COLOR_SPACE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 39, byte_offset: 312, target_rva: 0x75120, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 40, byte_offset: 320, target_rva: 0x76470, target_id: Some("?SetHDRMetaData@CDXGISwapChain@@UEAAJW4DXGI_HDR_METADATA_TYPE@@IPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHDRMetaData(enum DXGI_HDR_METADATA_TYPE, unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27C0, slot: 41, byte_offset: 328, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2910, slot: 0, byte_offset: 0, target_rva: 0x50DC0, target_id: Some("?ProcessCommand@CDXGIMutexInSeparateThread@@MEAAJW4MUTEX_COMMANDS@@@Z"), target_name: Some("protected: virtual long __cdecl CDXGIMutexInSeparateThread::ProcessCommand(enum MUTEX_COMMANDS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2910, slot: 1, byte_offset: 8, target_rva: 0x20550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2920, slot: 0, byte_offset: 0, target_rva: 0x60B40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2920, slot: 1, byte_offset: 8, target_rva: 0x20530, target_id: Some("?Lock@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::Lock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2920, slot: 2, byte_offset: 16, target_rva: 0x20560, target_id: Some("?Unlock@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::Unlock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2920, slot: 3, byte_offset: 24, target_rva: 0x20520, target_id: Some("?GetLockCount@CAtlModule@ATL@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::GetLockCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2920, slot: 4, byte_offset: 32, target_rva: 0x62310, target_id: Some("?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z"), target_name: Some("public: virtual long __cdecl ATL::CAtlModule::GetGITPtr(struct IGlobalInterfaceTable * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2920, slot: 5, byte_offset: 40, target_rva: 0x60C40, target_id: Some("?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z"), target_name: Some("public: virtual long __cdecl ATL::CAtlModuleT<class CModule>::AddCommonRGSReplacements(struct IRegistrarBase *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2950, slot: 0, byte_offset: 0, target_rva: 0x800F0, target_id: Some("?Register@CDXGITelemetryHelper@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGITelemetryHelper::Register(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2950, slot: 1, byte_offset: 8, target_rva: 0x63C00, target_id: Some("?UnRegister@CTelemetryHelper@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CTelemetryHelper::UnRegister(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2960, slot: 0, byte_offset: 0, target_rva: 0x1F0B0, target_id: Some("?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@UEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGKernelEnumeration::DisplayConfigGetDeviceInfo(struct DISPLAYCONFIG_DEVICE_INFO_HEADER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2960, slot: 1, byte_offset: 8, target_rva: 0x339E0, target_id: Some("?D3DKMTEscape@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_ESCAPE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTEscape(struct _D3DKMT_ESCAPE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2960, slot: 2, byte_offset: 16, target_rva: 0x61340, target_id: Some("?D3DKMTGetCachedHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTGetCachedHybridQueryValue(struct _D3DKMT_HYBRID_LIST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2960, slot: 3, byte_offset: 24, target_rva: 0x612F0, target_id: Some("?D3DKMTCacheHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTCacheHybridQueryValue(struct _D3DKMT_HYBRID_LIST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2960, slot: 4, byte_offset: 32, target_rva: 0x61390, target_id: Some("?D3DKMTQueryAdapterInfo@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGKernelEnumeration::D3DKMTQueryAdapterInfo(struct _D3DKMT_QUERYADAPTERINFO const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2A98, slot: 0, byte_offset: 0, target_rva: 0x2E070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2A98, slot: 1, byte_offset: 8, target_rva: 0x2D4B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2A98, slot: 2, byte_offset: 16, target_rva: 0x2E4D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2A98, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2A98, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AC0, slot: 0, byte_offset: 0, target_rva: 0x2E0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AC0, slot: 1, byte_offset: 8, target_rva: 0x2D530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AC0, slot: 2, byte_offset: 16, target_rva: 0x2E550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AC0, slot: 3, byte_offset: 24, target_rva: 0x72400, target_id: Some("?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsMedia(struct DXGI_FRAME_STATISTICS_MEDIA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AC0, slot: 4, byte_offset: 32, target_rva: 0x76A10, target_id: Some("?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPresentDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AC0, slot: 5, byte_offset: 40, target_rva: 0x2DA40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 0, byte_offset: 0, target_rva: 0x2E110, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 1, byte_offset: 8, target_rva: 0x2D550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 2, byte_offset: 16, target_rva: 0x2E570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 3, byte_offset: 24, target_rva: 0x1800, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 4, byte_offset: 32, target_rva: 0x26E10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 5, byte_offset: 40, target_rva: 0x34320, target_id: Some("?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B20, slot: 0, byte_offset: 0, target_rva: 0x2E0B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B20, slot: 1, byte_offset: 8, target_rva: 0x2D4F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B20, slot: 2, byte_offset: 16, target_rva: 0x2E510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B20, slot: 3, byte_offset: 24, target_rva: 0x2E630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B20, slot: 4, byte_offset: 32, target_rva: 0x2E690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B20, slot: 5, byte_offset: 40, target_rva: 0x2DC60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B20, slot: 6, byte_offset: 48, target_rva: 0x2DC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B20, slot: 7, byte_offset: 56, target_rva: 0x2DB40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B60, slot: 0, byte_offset: 0, target_rva: 0x2E050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B60, slot: 1, byte_offset: 8, target_rva: 0x2D490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B60, slot: 2, byte_offset: 16, target_rva: 0x2E4B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B60, slot: 3, byte_offset: 24, target_rva: 0x206F0, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B60, slot: 4, byte_offset: 32, target_rva: 0x2700, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B60, slot: 5, byte_offset: 40, target_rva: 0x201A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B60, slot: 6, byte_offset: 48, target_rva: 0x779D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B60, slot: 7, byte_offset: 56, target_rva: 0x6C380, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2B60, slot: 8, byte_offset: 64, target_rva: 0x77A30, target_id: Some("?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 0, byte_offset: 0, target_rva: 0x2E150, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 1, byte_offset: 8, target_rva: 0x2D590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 2, byte_offset: 16, target_rva: 0x2E5B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 3, byte_offset: 24, target_rva: 0x73010, target_id: Some("?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 4, byte_offset: 32, target_rva: 0x72480, target_id: Some("?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsTest(struct DXGI_FRAME_STATISTICS_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 5, byte_offset: 40, target_rva: 0x702B0, target_id: Some("?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::EmulateXBOXBehavior(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 6, byte_offset: 48, target_rva: 0x71210, target_id: Some("?GetColorSpace1@CDXGISwapChain@@UEAA?AW4DXGI_COLOR_SPACE_TYPE@@XZ"), target_name: Some("public: virtual enum DXGI_COLOR_SPACE_TYPE __cdecl CDXGISwapChain::GetColorSpace1(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 7, byte_offset: 56, target_rva: 0x70EB0, target_id: Some("?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::GetBufferLayoutInfoTest(struct DXGI_BUFFER_LAYOUT_INFO_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 8, byte_offset: 64, target_rva: 0x20650, target_id: Some("?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ"), target_name: Some("public: virtual struct IDXGIOutput * __cdecl CDXGISwapChain::GetDFlipOutput(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 9, byte_offset: 72, target_rva: 0x2DA60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BA8, slot: 10, byte_offset: 80, target_rva: 0x70E50, target_id: Some("?GetBufferConverterInfo@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_CONVERTER_INFO@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::GetBufferConverterInfo(struct DXGI_BUFFER_CONVERTER_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 0, byte_offset: 0, target_rva: 0x2E0D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 1, byte_offset: 8, target_rva: 0x2D510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 2, byte_offset: 16, target_rva: 0x2E530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 3, byte_offset: 24, target_rva: 0x2E650, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 4, byte_offset: 32, target_rva: 0x2E6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 5, byte_offset: 40, target_rva: 0x2DC80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 6, byte_offset: 48, target_rva: 0x2DC20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 7, byte_offset: 56, target_rva: 0x2DB60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 8, byte_offset: 64, target_rva: 0x2DAA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 9, byte_offset: 72, target_rva: 0x75EE0, target_id: Some("?SetAlphaMode@CDXGISwapChain@@UEAAXW4DXGI_ALPHA_MODE@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::SetAlphaMode(enum DXGI_ALPHA_MODE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 10, byte_offset: 80, target_rva: 0x72440, target_id: Some("?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsPartner(struct DXGI_FRAME_STATISTICS_PARTNER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C00, slot: 11, byte_offset: 88, target_rva: 0x2DBC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 0, byte_offset: 0, target_rva: 0x2E130, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 1, byte_offset: 8, target_rva: 0x2D570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 2, byte_offset: 16, target_rva: 0x2E590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 3, byte_offset: 24, target_rva: 0x74150, target_id: Some("?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 4, byte_offset: 32, target_rva: 0x76BF0, target_id: Some("?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 5, byte_offset: 40, target_rva: 0x76E50, target_id: Some("?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetTargetRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 6, byte_offset: 48, target_rva: 0x763A0, target_id: Some("?SetDestSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetDestSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 7, byte_offset: 56, target_rva: 0x72CA0, target_id: Some("?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 8, byte_offset: 64, target_rva: 0x72F50, target_id: Some("?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetTargetRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 9, byte_offset: 72, target_rva: 0x71A90, target_id: Some("?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDestSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 10, byte_offset: 80, target_rva: 0x76120, target_id: Some("?SetColorSpace@CDXGISwapChain@@UEAAJW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace(enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C60, slot: 11, byte_offset: 88, target_rva: 0x71220, target_id: Some("?GetColorSpace@CDXGISwapChain@@UEAA?AW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@XZ"), target_name: Some("public: virtual enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS __cdecl CDXGISwapChain::GetColorSpace(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 0, byte_offset: 0, target_rva: 0x2E090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 1, byte_offset: 8, target_rva: 0x2D4D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 2, byte_offset: 16, target_rva: 0x2E4F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 3, byte_offset: 24, target_rva: 0x2E610, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 4, byte_offset: 32, target_rva: 0x2E670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 5, byte_offset: 40, target_rva: 0x2DC40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 6, byte_offset: 48, target_rva: 0x2DBE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 7, byte_offset: 56, target_rva: 0x2DB20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 8, byte_offset: 64, target_rva: 0x2DCF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 9, byte_offset: 72, target_rva: 0x2DA80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 10, byte_offset: 80, target_rva: 0x2DB00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 11, byte_offset: 88, target_rva: 0x2E5D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 12, byte_offset: 96, target_rva: 0x2E5F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 13, byte_offset: 104, target_rva: 0x2DAC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 14, byte_offset: 112, target_rva: 0x2DB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 15, byte_offset: 120, target_rva: 0x2DBA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 16, byte_offset: 128, target_rva: 0x22290, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 17, byte_offset: 136, target_rva: 0x2B60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 18, byte_offset: 144, target_rva: 0x794A0, target_id: Some("?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 19, byte_offset: 152, target_rva: 0x79820, target_id: Some("?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 20, byte_offset: 160, target_rva: 0x10F90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 21, byte_offset: 168, target_rva: 0x26910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 22, byte_offset: 176, target_rva: 0x79590, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 23, byte_offset: 184, target_rva: 0x10D40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 24, byte_offset: 192, target_rva: 0x6E600, target_id: Some("?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckPresentDurationSupport(unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 25, byte_offset: 200, target_rva: 0x208B0, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 26, byte_offset: 208, target_rva: 0x79A20, target_id: Some("?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 27, byte_offset: 216, target_rva: 0x26F50, target_id: Some("?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 28, byte_offset: 224, target_rva: 0x79B50, target_id: Some("?SetLatencyHint@CDXGISwapChain@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 29, byte_offset: 232, target_rva: 0x79C40, target_id: Some("?SwapBuffers@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 30, byte_offset: 240, target_rva: 0x21D90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 31, byte_offset: 248, target_rva: 0x2DAE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 32, byte_offset: 256, target_rva: 0x1AB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 33, byte_offset: 264, target_rva: 0x26CF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2CC0, slot: 34, byte_offset: 272, target_rva: 0x206E0, target_id: Some("?SetFrontBufferRenderingMode@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetFrontBufferRenderingMode(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 3, byte_offset: 24, target_rva: 0x2FC0, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 4, byte_offset: 32, target_rva: 0x6C1F0, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 5, byte_offset: 40, target_rva: 0x33C70, target_id: Some("?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 6, byte_offset: 48, target_rva: 0x72B10, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 7, byte_offset: 56, target_rva: 0x344D0, target_id: Some("?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 8, byte_offset: 64, target_rva: 0x347B0, target_id: Some("?Present@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::Present(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 9, byte_offset: 72, target_rva: 0x43A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 10, byte_offset: 80, target_rva: 0x23E80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 11, byte_offset: 88, target_rva: 0x23720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 12, byte_offset: 96, target_rva: 0x1F7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 13, byte_offset: 104, target_rva: 0x23820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 14, byte_offset: 112, target_rva: 0x75630, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 15, byte_offset: 120, target_rva: 0x71450, target_id: Some("?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetContainingOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 16, byte_offset: 128, target_rva: 0x34500, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 17, byte_offset: 136, target_rva: 0x1A870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 18, byte_offset: 144, target_rva: 0x343B0, target_id: Some("?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 19, byte_offset: 152, target_rva: 0x724C0, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 20, byte_offset: 160, target_rva: 0x725E0, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 21, byte_offset: 168, target_rva: 0x71720, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 22, byte_offset: 176, target_rva: 0x1540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 23, byte_offset: 184, target_rva: 0x732F0, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 24, byte_offset: 192, target_rva: 0x72B60, target_id: Some("?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 25, byte_offset: 200, target_rva: 0x75F20, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 26, byte_offset: 208, target_rva: 0x70DC0, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 27, byte_offset: 216, target_rva: 0x76AD0, target_id: Some("?SetRotation@CDXGISwapChain@@UEAAJW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetRotation(enum DXGI_MODE_ROTATION)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 28, byte_offset: 224, target_rva: 0x72BB0, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 29, byte_offset: 232, target_rva: 0x76CD0, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 30, byte_offset: 240, target_rva: 0x72D60, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 31, byte_offset: 248, target_rva: 0x76860, target_id: Some("?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetMaximumFrameLatency(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 32, byte_offset: 256, target_rva: 0x727C0, target_id: Some("?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMaximumFrameLatency(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 33, byte_offset: 264, target_rva: 0x71B70, target_id: Some("?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGISwapChain::GetFrameLatencyWaitableObject(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 34, byte_offset: 272, target_rva: 0x76600, target_id: Some("?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetMatrixTransform(struct DXGI_MATRIX_3X2_F const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 35, byte_offset: 280, target_rva: 0x72630, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 36, byte_offset: 288, target_rva: 0x342A0, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 37, byte_offset: 296, target_rva: 0x6DC90, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 38, byte_offset: 304, target_rva: 0x2FE0, target_id: Some("?SetColorSpace1@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace1(enum DXGI_COLOR_SPACE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 39, byte_offset: 312, target_rva: 0x75120, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 40, byte_offset: 320, target_rva: 0x76470, target_id: Some("?SetHDRMetaData@CDXGISwapChain@@UEAAJW4DXGI_HDR_METADATA_TYPE@@IPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHDRMetaData(enum DXGI_HDR_METADATA_TYPE, unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 41, byte_offset: 328, target_rva: 0x79230, target_id: Some("?ApplySwapChainCreationStateFullScreen@CDXGISwapChainApplicationClass@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainApplicationClass::ApplySwapChainCreationStateFullScreen(struct DXGI_SWAP_CHAIN_DESC_INTERNAL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2DD8, slot: 42, byte_offset: 336, target_rva: 0x20630, target_id: Some("?GetControllingUnknown@CDXGISwapChainApplicationClass@@UEAAPEAUIUnknown@@XZ"), target_name: Some("public: virtual struct IUnknown * __cdecl CDXGISwapChainApplicationClass::GetControllingUnknown(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 0, byte_offset: 0, target_rva: 0x4060, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 1, byte_offset: 8, target_rva: 0x1DD0, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 2, byte_offset: 16, target_rva: 0x19F0, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 3, byte_offset: 24, target_rva: 0x2FC0, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 4, byte_offset: 32, target_rva: 0x6C1F0, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 5, byte_offset: 40, target_rva: 0x33C70, target_id: Some("?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 6, byte_offset: 48, target_rva: 0x72B10, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 7, byte_offset: 56, target_rva: 0x344D0, target_id: Some("?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 8, byte_offset: 64, target_rva: 0x347B0, target_id: Some("?Present@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::Present(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 9, byte_offset: 72, target_rva: 0x43A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 10, byte_offset: 80, target_rva: 0x23E80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 11, byte_offset: 88, target_rva: 0x23720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 12, byte_offset: 96, target_rva: 0x1F7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 13, byte_offset: 104, target_rva: 0x23820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 14, byte_offset: 112, target_rva: 0x75630, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 15, byte_offset: 120, target_rva: 0x71450, target_id: Some("?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetContainingOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 16, byte_offset: 128, target_rva: 0x34500, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 17, byte_offset: 136, target_rva: 0x1A870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 18, byte_offset: 144, target_rva: 0x343B0, target_id: Some("?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 19, byte_offset: 152, target_rva: 0x724C0, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 20, byte_offset: 160, target_rva: 0x725E0, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 21, byte_offset: 168, target_rva: 0x71720, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 22, byte_offset: 176, target_rva: 0x1540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 23, byte_offset: 184, target_rva: 0x732F0, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 24, byte_offset: 192, target_rva: 0x72B60, target_id: Some("?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 25, byte_offset: 200, target_rva: 0x75F20, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 26, byte_offset: 208, target_rva: 0x70DC0, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 27, byte_offset: 216, target_rva: 0x76AD0, target_id: Some("?SetRotation@CDXGISwapChain@@UEAAJW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetRotation(enum DXGI_MODE_ROTATION)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 28, byte_offset: 224, target_rva: 0x72BB0, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 29, byte_offset: 232, target_rva: 0x76CD0, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 30, byte_offset: 240, target_rva: 0x72D60, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 31, byte_offset: 248, target_rva: 0x76860, target_id: Some("?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetMaximumFrameLatency(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 32, byte_offset: 256, target_rva: 0x727C0, target_id: Some("?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMaximumFrameLatency(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 33, byte_offset: 264, target_rva: 0x71B70, target_id: Some("?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGISwapChain::GetFrameLatencyWaitableObject(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 34, byte_offset: 272, target_rva: 0x76600, target_id: Some("?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetMatrixTransform(struct DXGI_MATRIX_3X2_F const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 35, byte_offset: 280, target_rva: 0x72630, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 36, byte_offset: 288, target_rva: 0x342A0, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 37, byte_offset: 296, target_rva: 0x6DC90, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 38, byte_offset: 304, target_rva: 0x2FE0, target_id: Some("?SetColorSpace1@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace1(enum DXGI_COLOR_SPACE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 39, byte_offset: 312, target_rva: 0x75120, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 40, byte_offset: 320, target_rva: 0x76470, target_id: Some("?SetHDRMetaData@CDXGISwapChain@@UEAAJW4DXGI_HDR_METADATA_TYPE@@IPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHDRMetaData(enum DXGI_HDR_METADATA_TYPE, unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 41, byte_offset: 328, target_rva: 0x79230, target_id: Some("?ApplySwapChainCreationStateFullScreen@CDXGISwapChainApplicationClass@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainApplicationClass::ApplySwapChainCreationStateFullScreen(struct DXGI_SWAP_CHAIN_DESC_INTERNAL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 42, byte_offset: 336, target_rva: 0x20630, target_id: Some("?GetControllingUnknown@CDXGISwapChainApplicationClass@@UEAAPEAUIUnknown@@XZ"), target_name: Some("public: virtual struct IUnknown * __cdecl CDXGISwapChainApplicationClass::GetControllingUnknown(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 43, byte_offset: 344, target_rva: 0x3DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 44, byte_offset: 352, target_rva: 0x206D0, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2F30, slot: 45, byte_offset: 360, target_rva: 0x206C0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainApplicationClass>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA30A0, slot: 0, byte_offset: 0, target_rva: 0x2DEF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30A0, slot: 1, byte_offset: 8, target_rva: 0x2D4B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30A0, slot: 2, byte_offset: 16, target_rva: 0x2E350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30A0, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA30A0, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA30C8, slot: 0, byte_offset: 0, target_rva: 0x2DF70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30C8, slot: 1, byte_offset: 8, target_rva: 0x2D530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30C8, slot: 2, byte_offset: 16, target_rva: 0x2E3D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30C8, slot: 3, byte_offset: 24, target_rva: 0x72400, target_id: Some("?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsMedia(struct DXGI_FRAME_STATISTICS_MEDIA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA30C8, slot: 4, byte_offset: 32, target_rva: 0x76A10, target_id: Some("?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPresentDuration(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA30C8, slot: 5, byte_offset: 40, target_rva: 0x2DA40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30F8, slot: 0, byte_offset: 0, target_rva: 0x2DF90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30F8, slot: 1, byte_offset: 8, target_rva: 0x2D550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30F8, slot: 2, byte_offset: 16, target_rva: 0x2E3F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30F8, slot: 3, byte_offset: 24, target_rva: 0x1800, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30F8, slot: 4, byte_offset: 32, target_rva: 0x26E10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA30F8, slot: 5, byte_offset: 40, target_rva: 0x34320, target_id: Some("?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCurrentCommandQueue(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3128, slot: 0, byte_offset: 0, target_rva: 0x2DF30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3128, slot: 1, byte_offset: 8, target_rva: 0x2D4F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3128, slot: 2, byte_offset: 16, target_rva: 0x2E390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3128, slot: 3, byte_offset: 24, target_rva: 0x2E630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3128, slot: 4, byte_offset: 32, target_rva: 0x2E690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3128, slot: 5, byte_offset: 40, target_rva: 0x2DC60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3128, slot: 6, byte_offset: 48, target_rva: 0x2DC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3128, slot: 7, byte_offset: 56, target_rva: 0x2DB40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3168, slot: 0, byte_offset: 0, target_rva: 0x2DED0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3168, slot: 1, byte_offset: 8, target_rva: 0x2D490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3168, slot: 2, byte_offset: 16, target_rva: 0x2E330, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3168, slot: 3, byte_offset: 24, target_rva: 0x206F0, target_id: Some("?UCAddUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3168, slot: 4, byte_offset: 32, target_rva: 0x22220, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3168, slot: 5, byte_offset: 40, target_rva: 0x201A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3168, slot: 6, byte_offset: 48, target_rva: 0x779D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3168, slot: 7, byte_offset: 56, target_rva: 0x6C380, target_id: Some("?UCDestroy@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3168, slot: 8, byte_offset: 64, target_rva: 0x77A30, target_id: Some("?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 0, byte_offset: 0, target_rva: 0x2DFD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 1, byte_offset: 8, target_rva: 0x2D590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 2, byte_offset: 16, target_rva: 0x2E430, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 3, byte_offset: 24, target_rva: 0x73010, target_id: Some("?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::HasProxyFrontBufferSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 4, byte_offset: 32, target_rva: 0x72480, target_id: Some("?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsTest(struct DXGI_FRAME_STATISTICS_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 5, byte_offset: 40, target_rva: 0x702B0, target_id: Some("?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::EmulateXBOXBehavior(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 6, byte_offset: 48, target_rva: 0x71210, target_id: Some("?GetColorSpace1@CDXGISwapChain@@UEAA?AW4DXGI_COLOR_SPACE_TYPE@@XZ"), target_name: Some("public: virtual enum DXGI_COLOR_SPACE_TYPE __cdecl CDXGISwapChain::GetColorSpace1(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 7, byte_offset: 56, target_rva: 0x70EB0, target_id: Some("?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::GetBufferLayoutInfoTest(struct DXGI_BUFFER_LAYOUT_INFO_TEST *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 8, byte_offset: 64, target_rva: 0x20650, target_id: Some("?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ"), target_name: Some("public: virtual struct IDXGIOutput * __cdecl CDXGISwapChain::GetDFlipOutput(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 9, byte_offset: 72, target_rva: 0x2DA60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA31B0, slot: 10, byte_offset: 80, target_rva: 0x70E50, target_id: Some("?GetBufferConverterInfo@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_CONVERTER_INFO@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::GetBufferConverterInfo(struct DXGI_BUFFER_CONVERTER_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 0, byte_offset: 0, target_rva: 0x2DF50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 1, byte_offset: 8, target_rva: 0x2D510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 2, byte_offset: 16, target_rva: 0x2E3B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 3, byte_offset: 24, target_rva: 0x2E650, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 4, byte_offset: 32, target_rva: 0x2E6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 5, byte_offset: 40, target_rva: 0x2DC80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 6, byte_offset: 48, target_rva: 0x2DC20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 7, byte_offset: 56, target_rva: 0x2DB60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 8, byte_offset: 64, target_rva: 0x2DAA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 9, byte_offset: 72, target_rva: 0x75EE0, target_id: Some("?SetAlphaMode@CDXGISwapChain@@UEAAXW4DXGI_ALPHA_MODE@@@Z"), target_name: Some("public: virtual void __cdecl CDXGISwapChain::SetAlphaMode(enum DXGI_ALPHA_MODE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 10, byte_offset: 80, target_rva: 0x72440, target_id: Some("?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatisticsPartner(struct DXGI_FRAME_STATISTICS_PARTNER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3208, slot: 11, byte_offset: 88, target_rva: 0x2DBC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 0, byte_offset: 0, target_rva: 0x2DFB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 1, byte_offset: 8, target_rva: 0x2D570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 2, byte_offset: 16, target_rva: 0x2E410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 3, byte_offset: 24, target_rva: 0x74150, target_id: Some("?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::PresentBuffer(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 4, byte_offset: 32, target_rva: 0x76BF0, target_id: Some("?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 5, byte_offset: 40, target_rva: 0x76E50, target_id: Some("?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetTargetRect(struct tagRECT const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 6, byte_offset: 48, target_rva: 0x763A0, target_id: Some("?SetDestSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetDestSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 7, byte_offset: 56, target_rva: 0x72CA0, target_id: Some("?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 8, byte_offset: 64, target_rva: 0x72F50, target_id: Some("?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetTargetRect(struct tagRECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 9, byte_offset: 72, target_rva: 0x71A90, target_id: Some("?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDestSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 10, byte_offset: 80, target_rva: 0x76120, target_id: Some("?SetColorSpace@CDXGISwapChain@@UEAAJW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace(enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3268, slot: 11, byte_offset: 88, target_rva: 0x71220, target_id: Some("?GetColorSpace@CDXGISwapChain@@UEAA?AW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@XZ"), target_name: Some("public: virtual enum DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS __cdecl CDXGISwapChain::GetColorSpace(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 0, byte_offset: 0, target_rva: 0x2DF10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 1, byte_offset: 8, target_rva: 0x2D4D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 2, byte_offset: 16, target_rva: 0x2E370, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 3, byte_offset: 24, target_rva: 0x2E610, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 4, byte_offset: 32, target_rva: 0x2E670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 5, byte_offset: 40, target_rva: 0x2DC40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 6, byte_offset: 48, target_rva: 0x2DBE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 7, byte_offset: 56, target_rva: 0x2DB20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 8, byte_offset: 64, target_rva: 0x2DCF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 9, byte_offset: 72, target_rva: 0x2DA80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 10, byte_offset: 80, target_rva: 0x2DB00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 11, byte_offset: 88, target_rva: 0x2E5D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 12, byte_offset: 96, target_rva: 0x2E5F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 13, byte_offset: 104, target_rva: 0x2DAC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 14, byte_offset: 112, target_rva: 0x2DB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 15, byte_offset: 120, target_rva: 0x2DBA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 16, byte_offset: 128, target_rva: 0x22290, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 17, byte_offset: 136, target_rva: 0x2B60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 18, byte_offset: 144, target_rva: 0x794A0, target_id: Some("?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 19, byte_offset: 152, target_rva: 0x79820, target_id: Some("?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 20, byte_offset: 160, target_rva: 0x10F90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 21, byte_offset: 168, target_rva: 0x26910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 22, byte_offset: 176, target_rva: 0x79590, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 23, byte_offset: 184, target_rva: 0x10D40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 24, byte_offset: 192, target_rva: 0x6E600, target_id: Some("?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckPresentDurationSupport(unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 25, byte_offset: 200, target_rva: 0x208B0, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 26, byte_offset: 208, target_rva: 0x79A20, target_id: Some("?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 27, byte_offset: 216, target_rva: 0x26F50, target_id: Some("?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 28, byte_offset: 224, target_rva: 0x79B50, target_id: Some("?SetLatencyHint@CDXGISwapChain@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 29, byte_offset: 232, target_rva: 0x79C40, target_id: Some("?SwapBuffers@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 30, byte_offset: 240, target_rva: 0x21D90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 31, byte_offset: 248, target_rva: 0x2DAE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 32, byte_offset: 256, target_rva: 0x1AB70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 33, byte_offset: 264, target_rva: 0x26CF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA32C8, slot: 34, byte_offset: 272, target_rva: 0x6BDE0, target_id: Some("?SetFrontBufferRenderingMode@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy>::SetFrontBufferRenderingMode(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 0, byte_offset: 0, target_rva: 0x233B0, target_id: Some("?QueryInterface@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 1, byte_offset: 8, target_rva: 0x1DD0, target_id: Some("?AddRef@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 2, byte_offset: 16, target_rva: 0x25FD0, target_id: Some("?Release@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 3, byte_offset: 24, target_rva: 0x2FC0, target_id: Some("?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 4, byte_offset: 32, target_rva: 0x6C1F0, target_id: Some("?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 5, byte_offset: 40, target_rva: 0x33C70, target_id: Some("?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 6, byte_offset: 48, target_rva: 0x72B10, target_id: Some("?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 7, byte_offset: 56, target_rva: 0x344D0, target_id: Some("?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 8, byte_offset: 64, target_rva: 0x347B0, target_id: Some("?Present@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::Present(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 9, byte_offset: 72, target_rva: 0x43A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 10, byte_offset: 80, target_rva: 0x23E80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 11, byte_offset: 88, target_rva: 0x23720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 12, byte_offset: 96, target_rva: 0x1F7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 13, byte_offset: 104, target_rva: 0x23820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 14, byte_offset: 112, target_rva: 0x75630, target_id: Some("?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 15, byte_offset: 120, target_rva: 0x71450, target_id: Some("?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetContainingOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 16, byte_offset: 128, target_rva: 0x34500, target_id: Some("?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 17, byte_offset: 136, target_rva: 0x1A870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 18, byte_offset: 144, target_rva: 0x343B0, target_id: Some("?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetDesc1(struct DXGI_SWAP_CHAIN_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 19, byte_offset: 152, target_rva: 0x724C0, target_id: Some("?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetFullscreenDesc(struct DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 20, byte_offset: 160, target_rva: 0x725E0, target_id: Some("?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetHwnd(struct HWND__* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 21, byte_offset: 168, target_rva: 0x71720, target_id: Some("?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetCoreWindow(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 22, byte_offset: 176, target_rva: 0x1540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 23, byte_offset: 184, target_rva: 0x732F0, target_id: Some("?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGISwapChain::IsTemporaryMonoSupported(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 24, byte_offset: 192, target_rva: 0x72B60, target_id: Some("?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRestrictToOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 25, byte_offset: 200, target_rva: 0x75F20, target_id: Some("?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetBackgroundColor(struct _D3DCOLORVALUE const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 26, byte_offset: 208, target_rva: 0x70DC0, target_id: Some("?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetBackgroundColor(struct _D3DCOLORVALUE *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 27, byte_offset: 216, target_rva: 0x76AD0, target_id: Some("?SetRotation@CDXGISwapChain@@UEAAJW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetRotation(enum DXGI_MODE_ROTATION)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 28, byte_offset: 224, target_rva: 0x72BB0, target_id: Some("?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetRotation(enum DXGI_MODE_ROTATION *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 29, byte_offset: 232, target_rva: 0x76CD0, target_id: Some("?SetSourceSize@CDXGISwapChain@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetSourceSize(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 30, byte_offset: 240, target_rva: 0x72D60, target_id: Some("?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetSourceSize(unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 31, byte_offset: 248, target_rva: 0x76860, target_id: Some("?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetMaximumFrameLatency(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 32, byte_offset: 256, target_rva: 0x727C0, target_id: Some("?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMaximumFrameLatency(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 33, byte_offset: 264, target_rva: 0x71B70, target_id: Some("?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGISwapChain::GetFrameLatencyWaitableObject(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 34, byte_offset: 272, target_rva: 0x76600, target_id: Some("?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetMatrixTransform(struct DXGI_MATRIX_3X2_F const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 35, byte_offset: 280, target_rva: 0x72630, target_id: Some("?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::GetMatrixTransform(struct DXGI_MATRIX_3X2_F *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 36, byte_offset: 288, target_rva: 0x342A0, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChain::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 37, byte_offset: 296, target_rva: 0x6DC90, target_id: Some("?CheckColorSpaceSupport@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::CheckColorSpaceSupport(enum DXGI_COLOR_SPACE_TYPE, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 38, byte_offset: 304, target_rva: 0x2FE0, target_id: Some("?SetColorSpace1@CDXGISwapChain@@UEAAJW4DXGI_COLOR_SPACE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetColorSpace1(enum DXGI_COLOR_SPACE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 39, byte_offset: 312, target_rva: 0x75120, target_id: Some("?ResizeBuffers1@CDXGISwapChain@@UEAAJIIIW4DXGI_FORMAT@@IPEBIPEBQEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::ResizeBuffers1(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int, unsigned int const *, struct IUnknown * const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 40, byte_offset: 320, target_rva: 0x76470, target_id: Some("?SetHDRMetaData@CDXGISwapChain@@UEAAJW4DXGI_HDR_METADATA_TYPE@@IPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChain::SetHDRMetaData(enum DXGI_HDR_METADATA_TYPE, unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 41, byte_offset: 328, target_rva: 0x23400, target_id: Some("?ApplySwapChainCreationStateFullScreen@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy>::ApplySwapChainCreationStateFullScreen(struct DXGI_SWAP_CHAIN_DESC_INTERNAL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 42, byte_offset: 336, target_rva: 0x20620, target_id: Some("?GetControllingUnknown@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAPEAUIUnknown@@XZ"), target_name: Some("public: virtual struct IUnknown * __cdecl CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy>::GetControllingUnknown(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 43, byte_offset: 344, target_rva: 0x21420, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 44, byte_offset: 352, target_rva: 0x206D0, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA33E0, slot: 45, byte_offset: 360, target_rva: 0x206C0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy> >::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3550, slot: 0, byte_offset: 0, target_rva: 0x26640, target_id: Some("?QueryInterface@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3550, slot: 1, byte_offset: 8, target_rva: 0x26FE0, target_id: Some("?AddRef@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3550, slot: 2, byte_offset: 16, target_rva: 0x21CE0, target_id: Some("?Release@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComCachedTearOffObject<class CDXGISwapChainDWMLegacy>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 0, byte_offset: 0, target_rva: 0x26E50, target_id: Some("?QueryInterface@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 1, byte_offset: 8, target_rva: 0x26A10, target_id: Some("?AddRef@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 2, byte_offset: 16, target_rva: 0x26A40, target_id: Some("?Release@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComContainedObject<class CDXGISwapChainDWMLegacy>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 3, byte_offset: 24, target_rva: 0x79BA0, target_id: Some("?SetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 4, byte_offset: 32, target_rva: 0x79BD0, target_id: Some("?SetPrivateDataInterface@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 5, byte_offset: 40, target_rva: 0x79940, target_id: Some("?GetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 6, byte_offset: 48, target_rva: 0x79910, target_id: Some("?GetParent@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 7, byte_offset: 56, target_rva: 0x798B0, target_id: Some("?GetDevice@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 8, byte_offset: 64, target_rva: 0x79970, target_id: Some("?Present@CDXGISwapChainDWMLegacy@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::Present(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 9, byte_offset: 72, target_rva: 0x26EB0, target_id: Some("?GetBuffer@CDXGISwapChainDWMLegacy@@UEAAJIAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetBuffer(unsigned int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 10, byte_offset: 80, target_rva: 0x27010, target_id: Some("?GetDesc@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetDesc(struct DXGI_SWAP_CHAIN_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 11, byte_offset: 88, target_rva: 0x799A0, target_id: Some("?ResizeBuffers@CDXGISwapChainDWMLegacy@@UEAAJIIIW4DXGI_FORMAT@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::ResizeBuffers(unsigned int, unsigned int, unsigned int, enum DXGI_FORMAT, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 12, byte_offset: 96, target_rva: 0x799C0, target_id: Some("?ResizeTarget@CDXGISwapChainDWMLegacy@@UEAAJPEBUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::ResizeTarget(struct DXGI_MODE_DESC const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 13, byte_offset: 104, target_rva: 0x79880, target_id: Some("?GetContainingOutput@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAUIDXGIOutput@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetContainingOutput(struct IDXGIOutput * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 14, byte_offset: 112, target_rva: 0x34E50, target_id: Some("?GetFrameStatistics@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 15, byte_offset: 120, target_rva: 0x1B310, target_id: Some("?GetLastPresentCount@CDXGISwapChainDWMLegacy@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetLastPresentCount(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 16, byte_offset: 128, target_rva: 0x21C50, target_id: Some("?PresentDWM@CDXGISwapChainDWMLegacy@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::PresentDWM(unsigned int, unsigned int, unsigned int, struct tagRECT const *, unsigned int, struct DXGI_SCROLL_RECT const *, struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 17, byte_offset: 136, target_rva: 0x798E0, target_id: Some("?GetLogicalSurfaceHandle@CDXGISwapChainDWMLegacy@@UEAAJPEA_K@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetLogicalSurfaceHandle(uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 18, byte_offset: 144, target_rva: 0x79550, target_id: Some("?CheckDirectFlipSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAUIDXGIResource@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 19, byte_offset: 152, target_rva: 0x79850, target_id: Some("?GetCompositionSurface@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetCompositionSurface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 20, byte_offset: 160, target_rva: 0x1B2E0, target_id: Some("?GetFrameStatisticsDWM@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 21, byte_offset: 168, target_rva: 0x268F0, target_id: Some("?GetMultiplaneOverlayCaps@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetMultiplaneOverlayCaps(struct DXGI_MULTIPLANE_OVERLAY_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 22, byte_offset: 176, target_rva: 0x79790, target_id: Some("?CheckMultiplaneOverlaySupport@CDXGISwapChainDWMLegacy@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckMultiplaneOverlaySupport(unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 23, byte_offset: 184, target_rva: 0x10D20, target_id: Some("?PresentMultiplaneOverlay@CDXGISwapChainDWMLegacy@@UEAAJIIW4DXGI_HDR_METADATA_TYPE@@PEBXIPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::PresentMultiplaneOverlay(unsigned int, unsigned int, enum DXGI_HDR_METADATA_TYPE, void const *, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 24, byte_offset: 192, target_rva: 0x797E0, target_id: Some("?CheckPresentDurationSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckPresentDurationSupport(unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 25, byte_offset: 200, target_rva: 0x79C10, target_id: Some("?SetPrivateFrameDuration@CDXGISwapChainDWMLegacy@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetPrivateFrameDuration(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 26, byte_offset: 208, target_rva: 0x79B20, target_id: Some("?SetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetHardwareProtection(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 27, byte_offset: 216, target_rva: 0x26FB0, target_id: Some("?GetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::GetHardwareProtection(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 28, byte_offset: 224, target_rva: 0x79B70, target_id: Some("?SetLatencyHint@CDXGISwapChainDWMLegacy@@UEAAJW4DXGI_LATENCY_HINT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetLatencyHint(enum DXGI_LATENCY_HINT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 29, byte_offset: 232, target_rva: 0x79D40, target_id: Some("?SwapBuffers@CDXGISwapChainDWMLegacy@@UEAAJII@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SwapBuffers(unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 30, byte_offset: 240, target_rva: 0x221F0, target_id: Some("?CheckDwmVidPnOwnership@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::CheckDwmVidPnOwnership(int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 31, byte_offset: 248, target_rva: 0x208A0, target_id: Some("?GetCurrentBackBufferIndex@CDXGISwapChainDWMLegacy@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChainDWMLegacy::GetCurrentBackBufferIndex(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 32, byte_offset: 256, target_rva: 0x1CA20, target_id: Some("?GetBackBufferImplicitRotationCount@CDXGISwapChainDWMLegacy@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CDXGISwapChainDWMLegacy::GetBackBufferImplicitRotationCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 33, byte_offset: 264, target_rva: 0x26F80, target_id: Some("?GetFrontBufferRenderingCapability@CDXGISwapChainDWMLegacy@@UEAA?AW4DXGI_FRONT_BUFFER_RENDERING_CAPABILITY@@XZ"), target_name: Some("public: virtual enum DXGI_FRONT_BUFFER_RENDERING_CAPABILITY __cdecl CDXGISwapChainDWMLegacy::GetFrontBufferRenderingCapability(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3568, slot: 34, byte_offset: 272, target_rva: 0x799F0, target_id: Some("?SetFrontBufferRenderingMode@CDXGISwapChainDWMLegacy@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetFrontBufferRenderingMode(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3698, slot: 0, byte_offset: 0, target_rva: 0x27B40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3838, slot: 0, byte_offset: 0, target_rva: 0x4B310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3838, slot: 1, byte_offset: 8, target_rva: 0x4DE70, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3850, slot: 0, byte_offset: 0, target_rva: 0x4B310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3850, slot: 1, byte_offset: 8, target_rva: 0x4DE70, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3868, slot: 0, byte_offset: 0, target_rva: 0x4B310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3868, slot: 1, byte_offset: 8, target_rva: 0x4DE70, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3878, slot: 0, byte_offset: 0, target_rva: 0x4B250, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3878, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3878, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3878, slot: 3, byte_offset: 24, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3878, slot: 4, byte_offset: 32, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3960, slot: 0, byte_offset: 0, target_rva: 0x58550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3960, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3960, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3960, slot: 3, byte_offset: 24, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3960, slot: 4, byte_offset: 32, target_rva: 0x204E0, target_id: Some("?Rotation@CSourceBits@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBits::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B58, slot: 0, byte_offset: 0, target_rva: 0x80120, target_id: Some("?Register@CTelemetryHelper@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTelemetryHelper::Register(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B58, slot: 1, byte_offset: 8, target_rva: 0x63C00, target_id: Some("?UnRegister@CTelemetryHelper@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CTelemetryHelper::UnRegister(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 0, byte_offset: 0, target_rva: 0x2ACE0, target_id: Some("?QueryInterface@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl SwapChainAssistant::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 1, byte_offset: 8, target_rva: 0x205E0, target_id: Some("?AddRef@SwapChainAssistant@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl SwapChainAssistant::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 2, byte_offset: 16, target_rva: 0x2AD50, target_id: Some("?Release@SwapChainAssistant@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl SwapChainAssistant::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 3, byte_offset: 24, target_rva: 0x2AA80, target_id: Some("?GetLUID@SwapChainAssistant@@UEAA?AU_LUID@@XZ"), target_name: Some("public: virtual struct _LUID __cdecl SwapChainAssistant::GetLUID(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 4, byte_offset: 32, target_rva: 0x2AAA0, target_id: Some("?GetSwapChainObject@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl SwapChainAssistant::GetSwapChainObject(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 5, byte_offset: 40, target_rva: 0x2AA70, target_id: Some("?GetCurrentResourceAndCommandQueue@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX01@Z"), target_name: Some("public: virtual long __cdecl SwapChainAssistant::GetCurrentResourceAndCommandQueue(struct _GUID const &, void * *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 6, byte_offset: 48, target_rva: 0x2AAB0, target_id: Some("?InsertImplicitSync@SwapChainAssistant@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl SwapChainAssistant::InsertImplicitSync(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 7, byte_offset: 56, target_rva: 0x8E490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 8, byte_offset: 64, target_rva: 0x8FB10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 9, byte_offset: 72, target_rva: 0x8FB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 10, byte_offset: 80, target_rva: 0x201F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3B68, slot: 11, byte_offset: 88, target_rva: 0x8E3E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3BC8, slot: 0, byte_offset: 0, target_rva: 0x8E590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3BC8, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3BC8, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3BC8, slot: 3, byte_offset: 24, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3BC8, slot: 4, byte_offset: 32, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3BC8, slot: 5, byte_offset: 40, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3BF8, slot: 0, byte_offset: 0, target_rva: 0x8E5D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C00, slot: 0, byte_offset: 0, target_rva: 0x93BB0, target_id: Some("?_Destroy@?$_Ref_count_obj2@VCGrfxPipelineState@RenderPassDx12@@@std@@EEAAXXZ"), target_name: Some("private: virtual void __cdecl std::_Ref_count_obj2<class RenderPassDx12::CGrfxPipelineState>::_Destroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C00, slot: 1, byte_offset: 8, target_rva: 0x93B70, target_id: Some("?_Delete_this@?$_Ref_count_obj2@VCGrfxPipelineState@RenderPassDx12@@@std@@EEAAXXZ"), target_name: Some("private: virtual void __cdecl std::_Ref_count_obj2<class RenderPassDx12::CGrfxPipelineState>::_Delete_this(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C00, slot: 2, byte_offset: 16, target_rva: 0x90980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C00, slot: 3, byte_offset: 24, target_rva: 0x20BF0, target_id: Some("?_Get_deleter@_Ref_count_base@std@@UEBAPEAXAEBVtype_info@@@Z"), target_name: Some("public: virtual void * __cdecl std::_Ref_count_base::_Get_deleter(class type_info const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C20, slot: 0, byte_offset: 0, target_rva: 0x93BD0, target_id: Some("?_Destroy@?$_Ref_count_obj2@VCShaderResourceBuilderDx12@RenderPassDx12@@@std@@EEAAXXZ"), target_name: Some("private: virtual void __cdecl std::_Ref_count_obj2<class RenderPassDx12::CShaderResourceBuilderDx12>::_Destroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C20, slot: 1, byte_offset: 8, target_rva: 0x93B70, target_id: Some("?_Delete_this@?$_Ref_count_obj2@VCShaderResourceBuilderDx12@RenderPassDx12@@@std@@EEAAXXZ"), target_name: Some("private: virtual void __cdecl std::_Ref_count_obj2<class RenderPassDx12::CShaderResourceBuilderDx12>::_Delete_this(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C20, slot: 2, byte_offset: 16, target_rva: 0x909C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C20, slot: 3, byte_offset: 24, target_rva: 0x20BF0, target_id: Some("?_Get_deleter@_Ref_count_base@std@@UEBAPEAXAEBVtype_info@@@Z"), target_name: Some("public: virtual void * __cdecl std::_Ref_count_base::_Get_deleter(class type_info const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C20, slot: 4, byte_offset: 32, target_rva: 0x8E490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C20, slot: 5, byte_offset: 40, target_rva: 0x96AD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C20, slot: 6, byte_offset: 48, target_rva: 0x96AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C20, slot: 7, byte_offset: 56, target_rva: 0x201F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA3C20, slot: 8, byte_offset: 64, target_rva: 0x966B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA45C0, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA45C0, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA45D0, slot: 0, byte_offset: 0, target_rva: 0x1AEC0, target_id: Some("?TakeLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45D0, slot: 1, byte_offset: 8, target_rva: 0x1E900, target_id: Some("?ReleaseLock@CLockedFactoryChild@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedFactoryChild::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA49E8, slot: 0, byte_offset: 0, target_rva: 0x4B2D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA49E8, slot: 1, byte_offset: 8, target_rva: 0x4DDB0, target_id: Some("?what@ResultException@wil@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl wil::ResultException::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA49F8, slot: 0, byte_offset: 0, target_rva: 0x1AFA0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA49F8, slot: 1, byte_offset: 8, target_rva: 0x335B0, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIOutput>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A08, slot: 0, byte_offset: 0, target_rva: 0x1AFA0, target_id: Some("?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::TakeLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A08, slot: 1, byte_offset: 8, target_rva: 0x1B3A0, target_id: Some("?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockedIndirectFactoryChild<class CDXGIAdapter>::ReleaseLock(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A18, slot: 0, byte_offset: 0, target_rva: 0x2CCA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A18, slot: 1, byte_offset: 8, target_rva: 0x2CC40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A18, slot: 2, byte_offset: 16, target_rva: 0x2CD60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A18, slot: 3, byte_offset: 24, target_rva: 0x5DD90, target_id: Some("?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::ModifyGammaControl(struct DXGI_RGB const *, struct DXGI_RGB const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 0, byte_offset: 0, target_rva: 0x2CC80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 1, byte_offset: 8, target_rva: 0x2CC20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 2, byte_offset: 16, target_rva: 0x2CD40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 3, byte_offset: 24, target_rva: 0x5DBE0, target_id: Some("?HasDDAClient@CDXGIOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIOutput::HasDDAClient(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 4, byte_offset: 32, target_rva: 0x24800, target_id: Some("?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDesc(struct DXGI_OUTPUT_DWM_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 5, byte_offset: 40, target_rva: 0x5AF80, target_id: Some("?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingModeFromDesktop(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 6, byte_offset: 48, target_rva: 0x21E50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 7, byte_offset: 56, target_rva: 0x1AC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 8, byte_offset: 64, target_rva: 0x5CB40, target_id: Some("?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatisticsDWM(struct DXGI_FRAME_STATISTICS_DWM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 9, byte_offset: 72, target_rva: 0x26D80, target_id: Some("?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetVBlankEvent(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 10, byte_offset: 80, target_rva: 0x26C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 11, byte_offset: 88, target_rva: 0x16620, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A38, slot: 12, byte_offset: 96, target_rva: 0x5DB70, target_id: Some("?GetStereoCaps@CDXGIOutput@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetStereoCaps(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AA0, slot: 0, byte_offset: 0, target_rva: 0x2CC60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AA0, slot: 1, byte_offset: 8, target_rva: 0x2CC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AA0, slot: 2, byte_offset: 16, target_rva: 0x2CD20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AA0, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AA0, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 0, byte_offset: 0, target_rva: 0x51DA0, target_id: Some("?QueryInterface@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIHMDEmulatedOutput>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 1, byte_offset: 8, target_rva: 0x20230, target_id: Some("?AddRef@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIHMDEmulatedOutput>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 2, byte_offset: 16, target_rva: 0x51EA0, target_id: Some("?Release@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIHMDEmulatedOutput>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 3, byte_offset: 24, target_rva: 0x52370, target_id: Some("?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 4, byte_offset: 32, target_rva: 0x52640, target_id: Some("?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 5, byte_offset: 40, target_rva: 0x51BA0, target_id: Some("?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIObjectImpl<class ATL::CComMultiThreadModelNoCS, struct IDXGIOutput6>::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 6, byte_offset: 48, target_rva: 0x26E80, target_id: Some("?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 7, byte_offset: 56, target_rva: 0x5B990, target_id: Some("?GetDesc@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIHMDEmulatedOutput::GetDesc(struct DXGI_OUTPUT_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 8, byte_offset: 64, target_rva: 0x5BA60, target_id: Some("?GetDisplayModeList@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 9, byte_offset: 72, target_rva: 0x5ADC0, target_id: Some("?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::FindClosestMatchingMode(struct DXGI_MODE_DESC const *, struct DXGI_MODE_DESC *, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 10, byte_offset: 80, target_rva: 0x1AEE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 11, byte_offset: 88, target_rva: 0x5EB80, target_id: Some("?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::TakeOwnership(struct IUnknown *, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 12, byte_offset: 96, target_rva: 0x5E1C0, target_id: Some("?ReleaseOwnership@CDXGIOutput@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGIOutput::ReleaseOwnership(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 13, byte_offset: 104, target_rva: 0x5D010, target_id: Some("?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControlCapabilities(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 14, byte_offset: 112, target_rva: 0x5E5B0, target_id: Some("?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetGammaControl(struct DXGI_GAMMA_CONTROL const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 15, byte_offset: 120, target_rva: 0x5CED0, target_id: Some("?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetGammaControl(struct DXGI_GAMMA_CONTROL *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 16, byte_offset: 128, target_rva: 0x5E420, target_id: Some("?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::SetDisplaySurface(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 17, byte_offset: 136, target_rva: 0x5BB20, target_id: Some("?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData(struct IDXGISurface *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 18, byte_offset: 144, target_rva: 0x5CA00, target_id: Some("?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetFrameStatistics(struct DXGI_FRAME_STATISTICS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 19, byte_offset: 152, target_rva: 0x5BA00, target_id: Some("?GetDisplayModeList1@CDXGIOutput@@UEAAJW4DXGI_FORMAT@@IPEAIPEAUDXGI_MODE_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplayModeList1(enum DXGI_FORMAT, unsigned int, unsigned int *, struct DXGI_MODE_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 20, byte_offset: 160, target_rva: 0x5AC90, target_id: Some("?FindClosestMatchingMode1@CDXGIHMDEmulatedOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIHMDEmulatedOutput::FindClosestMatchingMode1(struct DXGI_MODE_DESC1const *, struct DXGI_MODE_DESC1*, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 21, byte_offset: 168, target_rva: 0x5BB00, target_id: Some("?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::GetDisplaySurfaceData1(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 22, byte_offset: 176, target_rva: 0x5A6E0, target_id: Some("?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput(struct IUnknown *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 23, byte_offset: 184, target_rva: 0x20500, target_id: Some("?SupportsOverlays@CDXGIHMDEmulatedOutput@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CDXGIHMDEmulatedOutput::SupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 24, byte_offset: 192, target_rva: 0x58650, target_id: Some("?CheckOverlaySupport@CDXGIHMDEmulatedOutput@@UEAAJW4DXGI_FORMAT@@PEAUIUnknown@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIHMDEmulatedOutput::CheckOverlaySupport(enum DXGI_FORMAT, struct IUnknown *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 25, byte_offset: 200, target_rva: 0x58610, target_id: Some("?CheckOverlayColorSpaceSupport@CDXGIHMDEmulatedOutput@@UEAAJW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAUIUnknown@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIHMDEmulatedOutput::CheckOverlayColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, struct IUnknown *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 26, byte_offset: 208, target_rva: 0x5A6B0, target_id: Some("?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutput::DuplicateOutput1(struct IUnknown *, unsigned int, unsigned int, enum DXGI_FORMAT const *, struct IDXGIOutputDuplication * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 27, byte_offset: 216, target_rva: 0x5B960, target_id: Some("?GetDesc1@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIHMDEmulatedOutput::GetDesc1(struct DXGI_OUTPUT_DESC1*)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 28, byte_offset: 224, target_rva: 0x2C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 29, byte_offset: 232, target_rva: 0x202D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 30, byte_offset: 240, target_rva: 0x202F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 31, byte_offset: 248, target_rva: 0x202C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 32, byte_offset: 256, target_rva: 0x20300, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 33, byte_offset: 264, target_rva: 0x204B0, target_id: Some("?GetHMonitor@CDXGIHMDEmulatedOutput@@UEAAPEAUHMONITOR__@@XZ"), target_name: Some("public: virtual struct HMONITOR__* __cdecl CDXGIHMDEmulatedOutput::GetHMonitor(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AC8, slot: 34, byte_offset: 272, target_rva: 0x51900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C10, slot: 0, byte_offset: 0, target_rva: 0x51940, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C18, slot: 0, byte_offset: 0, target_rva: 0x2CE20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C18, slot: 1, byte_offset: 8, target_rva: 0x2CC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C18, slot: 2, byte_offset: 16, target_rva: 0x2CE40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C18, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C18, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 0, byte_offset: 0, target_rva: 0x5E090, target_id: Some("?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 1, byte_offset: 8, target_rva: 0x20230, target_id: Some("?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 2, byte_offset: 16, target_rva: 0x5E120, target_id: Some("?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGIOutputDuplication>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 3, byte_offset: 24, target_rva: 0x5E740, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 4, byte_offset: 32, target_rva: 0x5EA10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 5, byte_offset: 40, target_rva: 0x5DA60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 6, byte_offset: 48, target_rva: 0x4F950, target_id: Some("?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 7, byte_offset: 56, target_rva: 0x20200, target_id: Some("?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIOutputDuplication::GetDesc(struct DXGI_OUTDUPL_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 8, byte_offset: 64, target_rva: 0x4E910, target_id: Some("?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::AcquireNextFrame(unsigned int, struct DXGI_OUTDUPL_FRAME_INFO *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 9, byte_offset: 72, target_rva: 0x4F5B0, target_id: Some("?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFrameDirtyRects(unsigned int, struct tagRECT *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 10, byte_offset: 80, target_rva: 0x4F750, target_id: Some("?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFrameMoveRects(unsigned int, struct DXGI_OUTDUPL_MOVE_RECT *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 11, byte_offset: 88, target_rva: 0x4F7A0, target_id: Some("?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::GetFramePointerShape(unsigned int, void *, unsigned int *, struct DXGI_OUTDUPL_POINTER_SHAPE_INFO *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 12, byte_offset: 96, target_rva: 0x502A0, target_id: Some("?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::MapDesktopSurface(struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 13, byte_offset: 104, target_rva: 0x50660, target_id: Some("?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::UnMapDesktopSurface(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 14, byte_offset: 112, target_rva: 0x50430, target_id: Some("?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIOutputDuplication::ReleaseFrame(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C40, slot: 15, byte_offset: 120, target_rva: 0x58510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D08, slot: 0, byte_offset: 0, target_rva: 0x58590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D08, slot: 1, byte_offset: 8, target_rva: 0x204C0, target_id: Some("?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::Map(unsigned int, struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D08, slot: 2, byte_offset: 16, target_rva: 0x20510, target_id: Some("?Unmap@CSourceBitsDIBSection@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D08, slot: 3, byte_offset: 24, target_rva: 0x20490, target_id: Some("?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsDIBSection::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D08, slot: 4, byte_offset: 32, target_rva: 0x204E0, target_id: Some("?Rotation@CSourceBits@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBits::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D30, slot: 0, byte_offset: 0, target_rva: 0x585D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D30, slot: 1, byte_offset: 8, target_rva: 0x5DD30, target_id: Some("?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::Map(unsigned int, struct DXGI_MAPPED_RECT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D30, slot: 2, byte_offset: 16, target_rva: 0x5EC80, target_id: Some("?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D30, slot: 3, byte_offset: 24, target_rva: 0x5B9C0, target_id: Some("?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual void __cdecl CSourceBitsExistingDXGISurface::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D30, slot: 4, byte_offset: 32, target_rva: 0x204F0, target_id: Some("?Rotation@CSourceBitsExistingDXGISurface@@UEAA?AW4DXGI_MODE_ROTATION@@XZ"), target_name: Some("public: virtual enum DXGI_MODE_ROTATION __cdecl CSourceBitsExistingDXGISurface::Rotation(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D58, slot: 0, byte_offset: 0, target_rva: 0x587D0, target_id: Some("?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<4>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D60, slot: 0, byte_offset: 0, target_rva: 0x58730, target_id: Some("?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<3>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D68, slot: 0, byte_offset: 0, target_rva: 0x586B0, target_id: Some("?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<2>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D70, slot: 0, byte_offset: 0, target_rva: 0x58690, target_id: Some("?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<1>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 0, byte_offset: 0, target_rva: 0x58850, target_id: Some("?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z"), target_name: Some("public: virtual bool __cdecl CCloserDMF<0>::CloserDMF(class CDXGIModeDesc const &, class CDXGIModeDesc const &) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 1, byte_offset: 8, target_rva: 0x55840, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 2, byte_offset: 16, target_rva: 0x557D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 3, byte_offset: 24, target_rva: 0x557F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 4, byte_offset: 32, target_rva: 0x55810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 5, byte_offset: 40, target_rva: 0x55820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 6, byte_offset: 48, target_rva: 0x52F40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 7, byte_offset: 56, target_rva: 0x52EB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 8, byte_offset: 64, target_rva: 0x52ED0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 9, byte_offset: 72, target_rva: 0x52EF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 10, byte_offset: 80, target_rva: 0x52F10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 11, byte_offset: 88, target_rva: 0x52E90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 12, byte_offset: 96, target_rva: 0x52E30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 13, byte_offset: 104, target_rva: 0x52E40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 14, byte_offset: 112, target_rva: 0x52E50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4D78, slot: 15, byte_offset: 120, target_rva: 0x52E70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DF8, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DF8, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DF8, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DF8, slot: 3, byte_offset: 24, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E18, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E18, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E18, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E18, slot: 3, byte_offset: 24, target_rva: 0x626E0, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E18, slot: 4, byte_offset: 32, target_rva: 0x62370, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E18, slot: 5, byte_offset: 40, target_rva: 0x62BB0, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E18, slot: 6, byte_offset: 48, target_rva: 0x63C30, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E18, slot: 7, byte_offset: 56, target_rva: 0x62EF0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E18, slot: 8, byte_offset: 64, target_rva: 0x61730, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E60, slot: 0, byte_offset: 0, target_rva: 0x2D2F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E60, slot: 1, byte_offset: 8, target_rva: 0x2CE60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E60, slot: 2, byte_offset: 16, target_rva: 0x2D310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E60, slot: 3, byte_offset: 24, target_rva: 0x626E0, target_id: Some("?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E60, slot: 4, byte_offset: 32, target_rva: 0x62370, target_id: Some("?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E60, slot: 5, byte_offset: 40, target_rva: 0x62BB0, target_id: Some("?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E60, slot: 6, byte_offset: 48, target_rva: 0x63C30, target_id: Some("?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E60, slot: 7, byte_offset: 56, target_rva: 0x62EF0, target_id: Some("?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E60, slot: 8, byte_offset: 64, target_rva: 0x61730, target_id: Some("?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::FtmBase::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EA8, slot: 0, byte_offset: 0, target_rva: 0x62D90, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EA8, slot: 1, byte_offset: 8, target_rva: 0x60C80, target_id: Some("?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EA8, slot: 2, byte_offset: 16, target_rva: 0x62E80, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EA8, slot: 3, byte_offset: 24, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EA8, slot: 4, byte_offset: 32, target_rva: 0x60AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EA8, slot: 5, byte_offset: 40, target_rva: 0x62D90, target_id: Some("?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EA8, slot: 6, byte_offset: 48, target_rva: 0x60C80, target_id: Some("?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EA8, slot: 7, byte_offset: 56, target_rva: 0x62E80, target_id: Some("?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl Microsoft::WRL::Details::RuntimeClassImpl<struct Microsoft::WRL::RuntimeClassFlags<2>, 1, 0, 0, struct Microsoft::WRL::Implements<struct Microsoft::WRL::RuntimeClassFlags<2>, struct Windows::Foundation::ITypedEventHandler<class Windows::UI::Composition::Core::CompositorController *, struct IInspectable *>, class Microsoft::WRL::FtmBase> >::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EA8, slot: 8, byte_offset: 64, target_rva: 0x62840, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EA8, slot: 9, byte_offset: 72, target_rva: 0x60AA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4F78, slot: 0, byte_offset: 0, target_rva: 0x2E030, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4F78, slot: 1, byte_offset: 8, target_rva: 0x2D5F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4F78, slot: 2, byte_offset: 16, target_rva: 0x2E490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4F78, slot: 3, byte_offset: 24, target_rva: 0x7C2F0, target_id: Some("?Abandon@CDXGIIndirectSwapChain@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::Abandon(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4F78, slot: 4, byte_offset: 32, target_rva: 0x208E0, target_id: Some("?GetHandle@CDXGIIndirectSwapChain@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGIIndirectSwapChain::GetHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4F78, slot: 5, byte_offset: 40, target_rva: 0x35DE0, target_id: Some("?SetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXH@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::SetMetaData(unsigned int, void *, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4F78, slot: 6, byte_offset: 48, target_rva: 0x7DF10, target_id: Some("?SetForOutput@CDXGIIndirectSwapChain@@UEAAJIII@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::SetForOutput(unsigned int, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4F78, slot: 7, byte_offset: 56, target_rva: 0x7DF90, target_id: Some("?StopIndirectDisplaySession@CDXGIIndirectSwapChain@@UEAAXPEAUIDXGIOutput@@PEAUIUnknown@@@Z"), target_name: Some("public: virtual void __cdecl CDXGIIndirectSwapChain::StopIndirectDisplaySession(struct IDXGIOutput *, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FB8, slot: 0, byte_offset: 0, target_rva: 0x2E010, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FB8, slot: 1, byte_offset: 8, target_rva: 0x2D5D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FB8, slot: 2, byte_offset: 16, target_rva: 0x2E470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FB8, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FB8, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FE0, slot: 0, byte_offset: 0, target_rva: 0x2DFF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FE0, slot: 1, byte_offset: 8, target_rva: 0x2D5B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FE0, slot: 2, byte_offset: 16, target_rva: 0x2E450, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FE0, slot: 3, byte_offset: 24, target_rva: 0x206F0, target_id: Some("?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FE0, slot: 4, byte_offset: 32, target_rva: 0x6C3A0, target_id: Some("?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FE0, slot: 5, byte_offset: 40, target_rva: 0x201A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FE0, slot: 6, byte_offset: 48, target_rva: 0x779D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FE0, slot: 7, byte_offset: 56, target_rva: 0x6C380, target_id: Some("?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4FE0, slot: 8, byte_offset: 64, target_rva: 0x7E010, target_id: Some("?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 0, byte_offset: 0, target_rva: 0x6BAA0, target_id: Some("?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 1, byte_offset: 8, target_rva: 0x67880, target_id: Some("?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 2, byte_offset: 16, target_rva: 0x6BBB0, target_id: Some("?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 3, byte_offset: 24, target_rva: 0x6BE90, target_id: Some("?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CDXGIUseCountedObjectImpl<struct ILockOwner, struct IDXGIIndirectSwapChain>::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 4, byte_offset: 32, target_rva: 0x6C190, target_id: Some("?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIUseCountedObjectImpl<struct ILockOwner, struct IDXGIIndirectSwapChain>::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 5, byte_offset: 40, target_rva: 0x6AB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 6, byte_offset: 48, target_rva: 0x7D2D0, target_id: Some("?GetParent@?QIDXGIIndirectSwapChain@@CDXGIIndirectSwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::[IDXGIIndirectSwapChain]::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 7, byte_offset: 56, target_rva: 0x358F0, target_id: Some("?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::AcquireBuffer(unsigned int *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 8, byte_offset: 64, target_rva: 0x7DB10, target_id: Some("?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseBuffer(unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 9, byte_offset: 72, target_rva: 0x7D8E0, target_id: Some("?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::ReleaseAndAcquireBuffer(unsigned int, void *, unsigned int *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 10, byte_offset: 80, target_rva: 0x35A70, target_id: Some("?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::GetMetaData(unsigned int, void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 11, byte_offset: 88, target_rva: 0x35A50, target_id: Some("?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::GetGlobalMetaData(unsigned int, void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 12, byte_offset: 96, target_rva: 0x35DA0, target_id: Some("?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::SetGlobalMetaData(unsigned int, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 13, byte_offset: 104, target_rva: 0x7C340, target_id: Some("?AddBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::AddBuffer(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 14, byte_offset: 112, target_rva: 0x7DDA0, target_id: Some("?RemoveBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::RemoveBuffer(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 15, byte_offset: 120, target_rva: 0x7E150, target_id: Some("?UnOrderedPresent@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@IPEAX1_K@Z"), target_name: Some("public: virtual long __cdecl CDXGIIndirectSwapChain::UnOrderedPresent(struct IDXGIResource *, unsigned int, void *, void *, uint64_t)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 16, byte_offset: 128, target_rva: 0x6A620, target_id: Some("?GetDevice@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDXGIUseCountedDeviceSubObjectImpl<struct IDXGIIndirectSwapChain>::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 17, byte_offset: 136, target_rva: 0x67840, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 18, byte_offset: 144, target_rva: 0x206D0, target_id: Some("?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5028, slot: 19, byte_offset: 152, target_rva: 0x206C0, target_id: Some("?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CMTUseCountedObject<class CDXGIIndirectSwapChain>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50C8, slot: 0, byte_offset: 0, target_rva: 0x6BAC0, target_id: Some("?QueryInterface@CLockOwner@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CLockOwner::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50C8, slot: 1, byte_offset: 8, target_rva: 0x205E0, target_id: Some("?AddRef@CLockOwner@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CLockOwner::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50C8, slot: 2, byte_offset: 16, target_rva: 0x6BD90, target_id: Some("?Release@CLockOwner@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CLockOwner::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50C8, slot: 3, byte_offset: 24, target_rva: 0x33CD0, target_id: Some("?LOEnter@CLockOwner@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockOwner::LOEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50C8, slot: 4, byte_offset: 32, target_rva: 0x33CF0, target_id: Some("?LOLeave@CLockOwner@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CLockOwner::LOLeave(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50C8, slot: 5, byte_offset: 40, target_rva: 0x6B0D0, target_id: Some("?LOTryEnter@CLockOwner@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CLockOwner::LOTryEnter(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F8, slot: 0, byte_offset: 0, target_rva: 0x74560, target_id: Some("?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPublicUseCountWatcher::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F8, slot: 1, byte_offset: 8, target_rva: 0x1AA90, target_id: Some("?AddRef@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F8, slot: 2, byte_offset: 16, target_rva: 0x1AB00, target_id: Some("?Release@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F8, slot: 3, byte_offset: 24, target_rva: 0x1F0D0, target_id: Some("?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F8, slot: 4, byte_offset: 32, target_rva: 0x1F100, target_id: Some("?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPublicUseCountWatcher::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F8, slot: 5, byte_offset: 40, target_rva: 0x779A0, target_id: Some("?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCBreakCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F8, slot: 6, byte_offset: 48, target_rva: 0x77A00, target_id: Some("?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCEstablishCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F8, slot: 7, byte_offset: 56, target_rva: 0x20740, target_id: Some("?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPublicUseCountWatcher::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F8, slot: 8, byte_offset: 64, target_rva: 0x77B70, target_id: Some("?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPublicUseCountWatcher::UCQueryInterface(unsigned long, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 0, byte_offset: 0, target_rva: 0x79350, target_id: Some("?QueryInterface@?$TComObject@VCD3D12Device@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl TComObject<class CD3D12Device>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 1, byte_offset: 8, target_rva: 0x20750, target_id: Some("?AddRef@?$TComObject@VCD3D12Device@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl TComObject<class CD3D12Device>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 2, byte_offset: 16, target_rva: 0x79370, target_id: Some("?Release@?$TComObject@VCD3D12Device@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl TComObject<class CD3D12Device>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 3, byte_offset: 24, target_rva: 0x847B0, target_id: Some("?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 4, byte_offset: 32, target_rva: 0x20860, target_id: Some("?RotateResourceIdentities@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::RotateResourceIdentities(struct IDXGIResource *, struct IDXGIResource * const *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 5, byte_offset: 40, target_rva: 0x207F0, target_id: Some("?GetContextResolver@CD3D12Device@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetContextResolver(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 6, byte_offset: 48, target_rva: 0x82A00, target_id: Some("?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAXPEBUDXGI_SURFACE_DESC@@IIII2PEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, void *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 7, byte_offset: 56, target_rva: 0x82010, target_id: Some("?Blt@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBUtagRECT@@1I01PEBUSUBRESOURCE_BLT_MAP@@_KII@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Blt(struct IDXGIResource *, struct tagRECT const *, struct tagRECT const *, unsigned int, struct IDXGIResource *, struct tagRECT const *, struct SUBRESOURCE_BLT_MAP const *, uint64_t, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 8, byte_offset: 64, target_rva: 0x20A70, target_id: Some("?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::SetDisplayMode(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 9, byte_offset: 72, target_rva: 0x83BB0, target_id: Some("?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 10, byte_offset: 80, target_rva: 0x846C0, target_id: Some("?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource(void *, int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 11, byte_offset: 88, target_rva: 0x84290, target_id: Some("?IsValidScanoutFormat@CD3D12Device@@UEAAJW4DXGI_FORMAT@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::IsValidScanoutFormat(enum DXGI_FORMAT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 12, byte_offset: 96, target_rva: 0x207E0, target_id: Some("?FlushDeletion@CD3D12Device@@UEAAXPEAUIDXGIResource@@PEBQEAU2@IW4DXGI_INTERNAL_FLUSH_DELETION_REASON@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::FlushDeletion(struct IDXGIResource *, struct IDXGIResource * const *, unsigned int, enum DXGI_INTERNAL_FLUSH_DELETION_REASON)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 13, byte_offset: 104, target_rva: 0x35F70, target_id: Some("?GetContentProtection@CD3D12Device@@UEAA?AUDXGI_INTERNAL_CONTENT_PROTECTION@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_CONTENT_PROTECTION __cdecl CD3D12Device::GetContentProtection(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 14, byte_offset: 112, target_rva: 0x83640, target_id: Some("?Flush@CD3D12Device@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12Device::Flush(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 15, byte_offset: 120, target_rva: 0x35E70, target_id: Some("?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 16, byte_offset: 128, target_rva: 0x20A60, target_id: Some("?ReleaseResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::ReleaseResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 17, byte_offset: 136, target_rva: 0x83780, target_id: Some("?GetCaps@CD3D12Device@@UEAA?AUDXGI_INTERNAL_DEVICE_CAPS@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_DEVICE_CAPS __cdecl CD3D12Device::GetCaps(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 18, byte_offset: 144, target_rva: 0x83A20, target_id: Some("?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 19, byte_offset: 152, target_rva: 0x20830, target_id: Some("?Map@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Map(struct IDXGIResource *, unsigned int, struct DXGI_MAPPED_RECT *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 20, byte_offset: 160, target_rva: 0x20890, target_id: Some("?Unmap@CD3D12Device@@UEAAXPEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::Unmap(struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 21, byte_offset: 168, target_rva: 0x82390, target_id: Some("?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 22, byte_offset: 176, target_rva: 0x83AD0, target_id: Some("?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 23, byte_offset: 184, target_rva: 0x83B00, target_id: Some("?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 24, byte_offset: 192, target_rva: 0x20B30, target_id: Some("?ValidateGetDisplaySurfaceDataDest@CD3D12Device@@UEAAJPEAUIDXGIDebugProducer@@W4DXGI_GETDISPLAYSURFACEDATA_VERSION@@PEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::ValidateGetDisplaySurfaceDataDest(struct IDXGIDebugProducer *, enum DXGI_GETDISPLAYSURFACEDATA_VERSION, struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 25, byte_offset: 200, target_rva: 0x83360, target_id: Some("?EnsureChildDevice@CD3D12Device@@UEAAJPEAUIDXGIAdapter@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::EnsureChildDevice(struct IDXGIAdapter *, enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 26, byte_offset: 208, target_rva: 0x20930, target_id: Some("?GetChildDevice@CD3D12Device@@UEAAPEAUIDXGIDeviceInternal3@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual struct IDXGIDeviceInternal3* __cdecl CD3D12Device::GetChildDevice(enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 27, byte_offset: 216, target_rva: 0x83BF0, target_id: Some("?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 28, byte_offset: 224, target_rva: 0x83C30, target_id: Some("?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 29, byte_offset: 232, target_rva: 0x207B0, target_id: Some("?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 30, byte_offset: 240, target_rva: 0x20840, target_id: Some("?PresentMultiplaneOverlay@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::PresentMultiplaneOverlay(struct IDXGIResource *, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 31, byte_offset: 248, target_rva: 0x845C0, target_id: Some("?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 32, byte_offset: 256, target_rva: 0x20900, target_id: Some("?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 33, byte_offset: 264, target_rva: 0x85190, target_id: Some("?RemoveDevice@CD3D12Device@@UEAAXJ@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::RemoveDevice(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 34, byte_offset: 272, target_rva: 0x20A90, target_id: Some("?SetMarkerIfRenderInstrumentationEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetMarkerIfRenderInstrumentationEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 35, byte_offset: 280, target_rva: 0x20A40, target_id: Some("?LogDroppedAPICallIfEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::LogDroppedAPICallIfEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 36, byte_offset: 288, target_rva: 0x832F0, target_id: Some("?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 37, byte_offset: 296, target_rva: 0x207D0, target_id: Some("?DeviceCompletedHWNDFullscreenTransition@CD3D12Device@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CD3D12Device::DeviceCompletedHWNDFullscreenTransition(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 38, byte_offset: 304, target_rva: 0x20870, target_id: Some("?SetHardwareProtection@CD3D12Device@@UEAAJPEAUIDXGIResource@@H@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::SetHardwareProtection(struct IDXGIResource *, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 39, byte_offset: 312, target_rva: 0x20770, target_id: Some("?CheckCompositionColorSpaceSupport@CD3D12Device@@UEAAXW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@01PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckCompositionColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 40, byte_offset: 320, target_rva: 0x20790, target_id: Some("?CheckMultiPlaneOverlayColorSpaceSupport@CD3D12Device@@UEAAXIW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckMultiPlaneOverlayColorSpaceSupport(unsigned int, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 41, byte_offset: 328, target_rva: 0x84320, target_id: Some("?IsXBOX@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::IsXBOX(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 42, byte_offset: 336, target_rva: 0x20800, target_id: Some("?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 43, byte_offset: 344, target_rva: 0x20880, target_id: Some("?SetTransitionalPrimaryResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetTransitionalPrimaryResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 44, byte_offset: 352, target_rva: 0x793D0, target_id: Some("?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 45, byte_offset: 360, target_rva: 0x20820, target_id: Some("?IsMaximumFrameLatencyReached@CD3D12Device@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12Device::IsMaximumFrameLatencyReached(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 46, byte_offset: 368, target_rva: 0x826A0, target_id: Some("?CreateFence@CD3D12Device@@UEAAJ_KIPEAPEAUIDXGIFenceInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateFence(uint64_t, unsigned int, struct IDXGIFenceInternal * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 47, byte_offset: 376, target_rva: 0x844D0, target_id: Some("?OpenFence@CD3D12Device@@UEAAJPEAXPEAPEAUIDXGIFenceInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenFence(void *, struct IDXGIFenceInternal * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 48, byte_offset: 384, target_rva: 0x36180, target_id: Some("?WaitForFence@CD3D12Device@@UEAAJPEAUIDXGIFenceInternal@@_KI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::WaitForFence(struct IDXGIFenceInternal *, uint64_t, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 49, byte_offset: 392, target_rva: 0x854A0, target_id: Some("?SetPresentPostSignal@CD3D12Device@@UEAAXPEAUIDXGIFenceInternal@@_KH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetPresentPostSignal(struct IDXGIFenceInternal *, uint64_t, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 50, byte_offset: 400, target_rva: 0x20850, target_id: Some("?QueryScanoutCaps@CD3D12Device@@UEAAJPEAUIDXGIResource@@IIIPEAW4DXGI_INTERNAL_SCANOUT_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::QueryScanoutCaps(struct IDXGIResource *, unsigned int, unsigned int, unsigned int, enum DXGI_INTERNAL_SCANOUT_FLAGS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5140, slot: 51, byte_offset: 408, target_rva: 0x791F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA52E0, slot: 0, byte_offset: 0, target_rva: 0x2E710, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA52E0, slot: 1, byte_offset: 8, target_rva: 0x2E6D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA52E0, slot: 2, byte_offset: 16, target_rva: 0x2E750, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA52E0, slot: 3, byte_offset: 24, target_rva: 0x84390, target_id: Some("?LifetimeStateUpdated@CD3D12Device@@UEAAXW4D3D12_LIFETIME_STATE@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::LifetimeStateUpdated(enum D3D12_LIFETIME_STATE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5300, slot: 0, byte_offset: 0, target_rva: 0x2E730, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5300, slot: 1, byte_offset: 8, target_rva: 0x2E6F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5300, slot: 2, byte_offset: 16, target_rva: 0x2E770, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5300, slot: 3, byte_offset: 24, target_rva: 0x20970, target_id: Some("?GetLUID@CD3D12Device@@UEAA?AU_LUID@@XZ"), target_name: Some("public: virtual struct _LUID __cdecl CD3D12Device::GetLUID(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5300, slot: 4, byte_offset: 32, target_rva: 0x83C50, target_id: Some("?GetSwapChainObject@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetSwapChainObject(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5300, slot: 5, byte_offset: 40, target_rva: 0x35FB0, target_id: Some("?GetCurrentResourceAndCommandQueue@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX01@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetCurrentResourceAndCommandQueue(struct _GUID const &, void * *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5300, slot: 6, byte_offset: 48, target_rva: 0x84160, target_id: Some("?InsertImplicitSync@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::InsertImplicitSync(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA53A0, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53A0, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53A0, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53A0, slot: 3, byte_offset: 24, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53A0, slot: 4, byte_offset: 32, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53A0, slot: 5, byte_offset: 40, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53A0, slot: 6, byte_offset: 48, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53A0, slot: 7, byte_offset: 56, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53A0, slot: 8, byte_offset: 64, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53A0, slot: 9, byte_offset: 72, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53F0, slot: 0, byte_offset: 0, target_rva: 0x2E790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53F0, slot: 1, byte_offset: 8, target_rva: 0x2CC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53F0, slot: 2, byte_offset: 16, target_rva: 0x2E7B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA53F0, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA53F0, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 0, byte_offset: 0, target_rva: 0x7D820, target_id: Some("?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl ATL::CComObject<class CDXGILightweightDevice>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 1, byte_offset: 8, target_rva: 0x20230, target_id: Some("?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 2, byte_offset: 16, target_rva: 0x7D840, target_id: Some("?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl ATL::CComObject<class CDXGILightweightDevice>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 3, byte_offset: 24, target_rva: 0x5E740, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 4, byte_offset: 32, target_rva: 0x5EA10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 5, byte_offset: 40, target_rva: 0x5DA60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 6, byte_offset: 48, target_rva: 0x20670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 7, byte_offset: 56, target_rva: 0x7D210, target_id: Some("?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 8, byte_offset: 64, target_rva: 0x208F0, target_id: Some("?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 9, byte_offset: 72, target_rva: 0x7DD00, target_id: Some("?ReleaseFromSwapChain@CDXGILightweightDevice@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGILightweightDevice::ReleaseFromSwapChain(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5418, slot: 10, byte_offset: 80, target_rva: 0x7C2B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5470, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5470, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5470, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5470, slot: 3, byte_offset: 24, target_rva: 0x51DC0, target_id: Some("?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::RegisterDestructionCallback(void (__cdecl *)(void *), void *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5470, slot: 4, byte_offset: 32, target_rva: 0x526E0, target_id: Some("?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CDestructionNotifier::UnregisterDestructionCallback(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5498, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5498, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5498, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5498, slot: 3, byte_offset: 24, target_rva: 0x5E740, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5498, slot: 4, byte_offset: 32, target_rva: 0x5EA10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5498, slot: 5, byte_offset: 40, target_rva: 0x5DA60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5498, slot: 6, byte_offset: 48, target_rva: 0x20670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5498, slot: 7, byte_offset: 56, target_rva: 0x7D210, target_id: Some("?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDXGILightweightDevice::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5498, slot: 8, byte_offset: 64, target_rva: 0x208F0, target_id: Some("?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CDXGILightweightDevice::GetKernelContextHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5498, slot: 9, byte_offset: 72, target_rva: 0x7DD00, target_id: Some("?ReleaseFromSwapChain@CDXGILightweightDevice@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDXGILightweightDevice::ReleaseFromSwapChain(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5598, slot: 0, byte_offset: 0, target_rva: 0x2E970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5598, slot: 1, byte_offset: 8, target_rva: 0x2E830, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5598, slot: 2, byte_offset: 16, target_rva: 0x2E9F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5598, slot: 3, byte_offset: 24, target_rva: 0x85BB0, target_id: Some("?CreateSharedHandle@CD3D12Fence@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Fence::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5598, slot: 4, byte_offset: 32, target_rva: 0x20AB0, target_id: Some("?SetVSyncInterruptControlData@CD3D12Fence@@UEAAJU_LUID@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Fence::SetVSyncInterruptControlData(struct _LUID)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 0, byte_offset: 0, target_rva: 0x84F90, target_id: Some("?QueryInterface@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Fence>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 1, byte_offset: 8, target_rva: 0x81EF0, target_id: Some("?AddRef@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 2, byte_offset: 16, target_rva: 0x84FB0, target_id: Some("?Release@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 3, byte_offset: 24, target_rva: 0x20AC0, target_id: Some("?UCAddUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 4, byte_offset: 32, target_rva: 0x855C0, target_id: Some("?UCReleaseUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Fence>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 5, byte_offset: 40, target_rva: 0x20B00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 6, byte_offset: 48, target_rva: 0x20B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 7, byte_offset: 56, target_rva: 0x85570, target_id: Some("?UCDestroy@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Fence>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 8, byte_offset: 64, target_rva: 0x81E70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 9, byte_offset: 72, target_rva: 0x20A30, target_id: Some("?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Fence>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA55C0, slot: 10, byte_offset: 80, target_rva: 0x20A10, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Fence>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5618, slot: 0, byte_offset: 0, target_rva: 0x2E950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5618, slot: 1, byte_offset: 8, target_rva: 0x2E890, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5618, slot: 2, byte_offset: 16, target_rva: 0x2EA50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5618, slot: 3, byte_offset: 24, target_rva: 0x20B40, target_id: Some("?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDDIHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5618, slot: 4, byte_offset: 32, target_rva: 0x20990, target_id: Some("?GetPrimaryDesc@CD3D12Resource@@UEAAJPEAXPEA_K@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrimaryDesc(void *, uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5618, slot: 5, byte_offset: 40, target_rva: 0x209F0, target_id: Some("?IsDCOutstanding@CD3D12Resource@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Resource::IsDCOutstanding(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5618, slot: 6, byte_offset: 48, target_rva: 0x209C0, target_id: Some("?GetSharedHandleInternal@CD3D12Resource@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Resource::GetSharedHandleInternal(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5618, slot: 7, byte_offset: 56, target_rva: 0x858E0, target_id: Some("?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandleInternal(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5618, slot: 8, byte_offset: 64, target_rva: 0x20AA0, target_id: Some("?SetSwapChainInternal@CD3D12Resource@@UEAAJPEAUIDXGISwapChainInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetSwapChainInternal(struct IDXGISwapChainInternal *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 0, byte_offset: 0, target_rva: 0x2E930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 1, byte_offset: 8, target_rva: 0x2E870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 2, byte_offset: 16, target_rva: 0x2EA30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 3, byte_offset: 24, target_rva: 0x2EA70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 4, byte_offset: 32, target_rva: 0x2EA90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 5, byte_offset: 40, target_rva: 0x2E8F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 6, byte_offset: 48, target_rva: 0x2E8D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 7, byte_offset: 56, target_rva: 0x2E8B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 8, byte_offset: 64, target_rva: 0x85920, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 9, byte_offset: 72, target_rva: 0x20A50, target_id: Some("?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::Map(struct DXGI_MAPPED_RECT *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5660, slot: 10, byte_offset: 80, target_rva: 0x20B20, target_id: Some("?Unmap@CD3D12Resource@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Resource::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 0, byte_offset: 0, target_rva: 0x2E910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 1, byte_offset: 8, target_rva: 0x2E850, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 2, byte_offset: 16, target_rva: 0x2EA10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 3, byte_offset: 24, target_rva: 0x85AD0, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 4, byte_offset: 32, target_rva: 0x85B60, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 5, byte_offset: 40, target_rva: 0x85A20, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 6, byte_offset: 48, target_rva: 0x859D0, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 7, byte_offset: 56, target_rva: 0x859A0, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 8, byte_offset: 64, target_rva: 0x209A0, target_id: Some("?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetSharedHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 9, byte_offset: 72, target_rva: 0x209D0, target_id: Some("?GetUsage@CD3D12Resource@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetUsage(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 10, byte_offset: 80, target_rva: 0x20A80, target_id: Some("?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetEvictionPriority(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 11, byte_offset: 88, target_rva: 0x20950, target_id: Some("?GetEvictionPriority@CD3D12Resource@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetEvictionPriority(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 12, byte_offset: 96, target_rva: 0x20920, target_id: Some("?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSubresourceSurface(unsigned int, struct IDXGISurface2* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA56B8, slot: 13, byte_offset: 104, target_rva: 0x85880, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 0, byte_offset: 0, target_rva: 0x36130, target_id: Some("?QueryInterface@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 1, byte_offset: 8, target_rva: 0x81F30, target_id: Some("?AddRef@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 2, byte_offset: 16, target_rva: 0x850A0, target_id: Some("?Release@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 3, byte_offset: 24, target_rva: 0x20AE0, target_id: Some("?UCAddUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 4, byte_offset: 32, target_rva: 0x85600, target_id: Some("?UCReleaseUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CUseCountedObject<class CD3D12Resource>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 5, byte_offset: 40, target_rva: 0x20B00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 6, byte_offset: 48, target_rva: 0x20B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 7, byte_offset: 56, target_rva: 0x85570, target_id: Some("?UCDestroy@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 8, byte_offset: 64, target_rva: 0x81EB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 9, byte_offset: 72, target_rva: 0x20A30, target_id: Some("?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5728, slot: 10, byte_offset: 80, target_rva: 0x20A10, target_id: Some("?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5840, slot: 0, byte_offset: 0, target_rva: 0x2E950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5840, slot: 1, byte_offset: 8, target_rva: 0x2E810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5840, slot: 2, byte_offset: 16, target_rva: 0x2E9D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5840, slot: 3, byte_offset: 24, target_rva: 0x20B40, target_id: Some("?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDDIHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5840, slot: 4, byte_offset: 32, target_rva: 0x20990, target_id: Some("?GetPrimaryDesc@CD3D12Resource@@UEAAJPEAXPEA_K@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrimaryDesc(void *, uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5840, slot: 5, byte_offset: 40, target_rva: 0x209F0, target_id: Some("?IsDCOutstanding@CD3D12Resource@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Resource::IsDCOutstanding(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5840, slot: 6, byte_offset: 48, target_rva: 0x209C0, target_id: Some("?GetSharedHandleInternal@CD3D12Resource@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Resource::GetSharedHandleInternal(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5840, slot: 7, byte_offset: 56, target_rva: 0x858E0, target_id: Some("?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandleInternal(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5840, slot: 8, byte_offset: 64, target_rva: 0x20AA0, target_id: Some("?SetSwapChainInternal@CD3D12Resource@@UEAAJPEAUIDXGISwapChainInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetSwapChainInternal(struct IDXGISwapChainInternal *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 0, byte_offset: 0, target_rva: 0x2E930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 1, byte_offset: 8, target_rva: 0x2E7F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 2, byte_offset: 16, target_rva: 0x2E9B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 3, byte_offset: 24, target_rva: 0x2EA70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 4, byte_offset: 32, target_rva: 0x2EA90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 5, byte_offset: 40, target_rva: 0x2E8F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 6, byte_offset: 48, target_rva: 0x2E8D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 7, byte_offset: 56, target_rva: 0x2E8B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 8, byte_offset: 64, target_rva: 0x85920, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 9, byte_offset: 72, target_rva: 0x20A50, target_id: Some("?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::Map(struct DXGI_MAPPED_RECT *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5888, slot: 10, byte_offset: 80, target_rva: 0x20B20, target_id: Some("?Unmap@CD3D12Resource@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Resource::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 0, byte_offset: 0, target_rva: 0x2E910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 1, byte_offset: 8, target_rva: 0x2E7D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 2, byte_offset: 16, target_rva: 0x2E990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 3, byte_offset: 24, target_rva: 0x85AD0, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 4, byte_offset: 32, target_rva: 0x85B60, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 5, byte_offset: 40, target_rva: 0x85A20, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 6, byte_offset: 48, target_rva: 0x859D0, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 7, byte_offset: 56, target_rva: 0x859A0, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 8, byte_offset: 64, target_rva: 0x209A0, target_id: Some("?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetSharedHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 9, byte_offset: 72, target_rva: 0x209D0, target_id: Some("?GetUsage@CD3D12Resource@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetUsage(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 10, byte_offset: 80, target_rva: 0x20A80, target_id: Some("?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetEvictionPriority(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 11, byte_offset: 88, target_rva: 0x20950, target_id: Some("?GetEvictionPriority@CD3D12Resource@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetEvictionPriority(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 12, byte_offset: 96, target_rva: 0x20920, target_id: Some("?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSubresourceSurface(unsigned int, struct IDXGISurface2* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA58E0, slot: 13, byte_offset: 104, target_rva: 0x85880, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 0, byte_offset: 0, target_rva: 0x36130, target_id: Some("?QueryInterface@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 1, byte_offset: 8, target_rva: 0x35EB0, target_id: Some("?AddRef@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 2, byte_offset: 16, target_rva: 0x36150, target_id: Some("?Release@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 3, byte_offset: 24, target_rva: 0x85500, target_id: Some("?UCAddUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCAddUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 4, byte_offset: 32, target_rva: 0x85590, target_id: Some("?UCReleaseUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCReleaseUse(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 5, byte_offset: 40, target_rva: 0x20B00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 6, byte_offset: 48, target_rva: 0x20B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 7, byte_offset: 56, target_rva: 0x85530, target_id: Some("?UCDestroy@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::UCDestroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 8, byte_offset: 64, target_rva: 0x81E30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 9, byte_offset: 72, target_rva: 0x20A20, target_id: Some("?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCCompleteLayerConstruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5950, slot: 10, byte_offset: 80, target_rva: 0x20A00, target_id: Some("?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CDelegatingUseCountedObject<class CD3D12Resource>::LUCBeginLayerDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA59A8, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA59A8, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA59A8, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA59A8, slot: 3, byte_offset: 24, target_rva: 0x20970, target_id: Some("?GetLUID@CD3D12Device@@UEAA?AU_LUID@@XZ"), target_name: Some("public: virtual struct _LUID __cdecl CD3D12Device::GetLUID(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA59A8, slot: 4, byte_offset: 32, target_rva: 0x83C50, target_id: Some("?GetSwapChainObject@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetSwapChainObject(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA59A8, slot: 5, byte_offset: 40, target_rva: 0x35FB0, target_id: Some("?GetCurrentResourceAndCommandQueue@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX01@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetCurrentResourceAndCommandQueue(struct _GUID const &, void * *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA59A8, slot: 6, byte_offset: 48, target_rva: 0x84160, target_id: Some("?InsertImplicitSync@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::InsertImplicitSync(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA59E0, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA59E0, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA59E0, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA59E0, slot: 3, byte_offset: 24, target_rva: 0x84390, target_id: Some("?LifetimeStateUpdated@CD3D12Device@@UEAAXW4D3D12_LIFETIME_STATE@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::LifetimeStateUpdated(enum D3D12_LIFETIME_STATE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 3, byte_offset: 24, target_rva: 0x847B0, target_id: Some("?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Present(struct DXGI_PRESENTSURFACE const *, unsigned int, struct IDXGIResource *, void *, unsigned int, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 4, byte_offset: 32, target_rva: 0x20860, target_id: Some("?RotateResourceIdentities@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::RotateResourceIdentities(struct IDXGIResource *, struct IDXGIResource * const *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 5, byte_offset: 40, target_rva: 0x207F0, target_id: Some("?GetContextResolver@CD3D12Device@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetContextResolver(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 6, byte_offset: 48, target_rva: 0x82A00, target_id: Some("?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAXPEBUDXGI_SURFACE_DESC@@IIII2PEAPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateSurfaceInternal(struct IDXGISwapChainInternal *, struct IUseCounted2*, void *, struct DXGI_SURFACE_DESC const *, unsigned int, unsigned int, unsigned int, unsigned int, void *, struct IDXGIResource * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 7, byte_offset: 56, target_rva: 0x82010, target_id: Some("?Blt@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBUtagRECT@@1I01PEBUSUBRESOURCE_BLT_MAP@@_KII@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Blt(struct IDXGIResource *, struct tagRECT const *, struct tagRECT const *, unsigned int, struct IDXGIResource *, struct tagRECT const *, struct SUBRESOURCE_BLT_MAP const *, uint64_t, unsigned int, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 8, byte_offset: 64, target_rva: 0x20A70, target_id: Some("?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::SetDisplayMode(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 9, byte_offset: 72, target_rva: 0x83BB0, target_id: Some("?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetGammaCaps(struct DXGI_GAMMA_CONTROL_CAPABILITIES *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 10, byte_offset: 80, target_rva: 0x846C0, target_id: Some("?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource(void *, int, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 11, byte_offset: 88, target_rva: 0x84290, target_id: Some("?IsValidScanoutFormat@CD3D12Device@@UEAAJW4DXGI_FORMAT@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::IsValidScanoutFormat(enum DXGI_FORMAT)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 12, byte_offset: 96, target_rva: 0x207E0, target_id: Some("?FlushDeletion@CD3D12Device@@UEAAXPEAUIDXGIResource@@PEBQEAU2@IW4DXGI_INTERNAL_FLUSH_DELETION_REASON@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::FlushDeletion(struct IDXGIResource *, struct IDXGIResource * const *, unsigned int, enum DXGI_INTERNAL_FLUSH_DELETION_REASON)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 13, byte_offset: 104, target_rva: 0x35F70, target_id: Some("?GetContentProtection@CD3D12Device@@UEAA?AUDXGI_INTERNAL_CONTENT_PROTECTION@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_CONTENT_PROTECTION __cdecl CD3D12Device::GetContentProtection(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 14, byte_offset: 112, target_rva: 0x83640, target_id: Some("?Flush@CD3D12Device@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12Device::Flush(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 15, byte_offset: 120, target_rva: 0x35E70, target_id: Some("?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::AcquireResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 16, byte_offset: 128, target_rva: 0x20A60, target_id: Some("?ReleaseResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::ReleaseResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 17, byte_offset: 136, target_rva: 0x83780, target_id: Some("?GetCaps@CD3D12Device@@UEAA?AUDXGI_INTERNAL_DEVICE_CAPS@@XZ"), target_name: Some("public: virtual struct DXGI_INTERNAL_DEVICE_CAPS __cdecl CD3D12Device::GetCaps(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 18, byte_offset: 144, target_rva: 0x83A20, target_id: Some("?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDesc(struct IDXGIResource *, struct DXGI_SURFACE_DESC *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 19, byte_offset: 152, target_rva: 0x20830, target_id: Some("?Map@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::Map(struct IDXGIResource *, unsigned int, struct DXGI_MAPPED_RECT *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 20, byte_offset: 160, target_rva: 0x20890, target_id: Some("?Unmap@CD3D12Device@@UEAAXPEAUIDXGIResource@@I@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::Unmap(struct IDXGIResource *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 21, byte_offset: 168, target_rva: 0x82390, target_id: Some("?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, struct IDXGIResource *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 22, byte_offset: 176, target_rva: 0x83AD0, target_id: Some("?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetDeviceRemovedReason(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 23, byte_offset: 184, target_rva: 0x83B00, target_id: Some("?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Device::GetFlipExSemaphoreHandle(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 24, byte_offset: 192, target_rva: 0x20B30, target_id: Some("?ValidateGetDisplaySurfaceDataDest@CD3D12Device@@UEAAJPEAUIDXGIDebugProducer@@W4DXGI_GETDISPLAYSURFACEDATA_VERSION@@PEAUIDXGIResource@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::ValidateGetDisplaySurfaceDataDest(struct IDXGIDebugProducer *, enum DXGI_GETDISPLAYSURFACEDATA_VERSION, struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 25, byte_offset: 200, target_rva: 0x83360, target_id: Some("?EnsureChildDevice@CD3D12Device@@UEAAJPEAUIDXGIAdapter@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::EnsureChildDevice(struct IDXGIAdapter *, enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 26, byte_offset: 208, target_rva: 0x20930, target_id: Some("?GetChildDevice@CD3D12Device@@UEAAPEAUIDXGIDeviceInternal3@@W4DXGI_INTERNAL_CHILD_DEVICE_TYPE@@@Z"), target_name: Some("public: virtual struct IDXGIDeviceInternal3* __cdecl CD3D12Device::GetChildDevice(enum DXGI_INTERNAL_CHILD_DEVICE_TYPE)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 27, byte_offset: 216, target_rva: 0x83BF0, target_id: Some("?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayCaps(unsigned int, struct DXGI_MULTIPLANE_OVERLAY_CAPS *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 28, byte_offset: 224, target_rva: 0x83C30, target_id: Some("?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::GetMultiplaneOverlayGroupCaps(unsigned int, unsigned int, struct DXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 29, byte_offset: 232, target_rva: 0x207B0, target_id: Some("?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckMultiplaneOverlaySupport(struct IDXGIResource *, unsigned int, struct DXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO const *, int *, int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 30, byte_offset: 240, target_rva: 0x20840, target_id: Some("?PresentMultiplaneOverlay@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::PresentMultiplaneOverlay(struct IDXGIResource *, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 31, byte_offset: 248, target_rva: 0x845C0, target_id: Some("?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenSharedResource1(void *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 32, byte_offset: 256, target_rva: 0x20900, target_id: Some("?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CheckPresentDurationSupport(unsigned int, unsigned int, unsigned int *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 33, byte_offset: 264, target_rva: 0x85190, target_id: Some("?RemoveDevice@CD3D12Device@@UEAAXJ@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::RemoveDevice(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 34, byte_offset: 272, target_rva: 0x20A90, target_id: Some("?SetMarkerIfRenderInstrumentationEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetMarkerIfRenderInstrumentationEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 35, byte_offset: 280, target_rva: 0x20A40, target_id: Some("?LogDroppedAPICallIfEnabled@CD3D12Device@@UEAAXW4DXGI_INTERNAL_MARKER_OP@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::LogDroppedAPICallIfEnabled(enum DXGI_INTERNAL_MARKER_OP)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 36, byte_offset: 288, target_rva: 0x832F0, target_id: Some("?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::DriverSupportsOverlays(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 37, byte_offset: 296, target_rva: 0x207D0, target_id: Some("?DeviceCompletedHWNDFullscreenTransition@CD3D12Device@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CD3D12Device::DeviceCompletedHWNDFullscreenTransition(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 38, byte_offset: 304, target_rva: 0x20870, target_id: Some("?SetHardwareProtection@CD3D12Device@@UEAAJPEAUIDXGIResource@@H@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::SetHardwareProtection(struct IDXGIResource *, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 39, byte_offset: 312, target_rva: 0x20770, target_id: Some("?CheckCompositionColorSpaceSupport@CD3D12Device@@UEAAXW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@01PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckCompositionColorSpaceSupport(enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 40, byte_offset: 320, target_rva: 0x20790, target_id: Some("?CheckMultiPlaneOverlayColorSpaceSupport@CD3D12Device@@UEAAXIW4DXGI_FORMAT@@W4DXGI_COLOR_SPACE_TYPE@@PEAH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::CheckMultiPlaneOverlayColorSpaceSupport(unsigned int, enum DXGI_FORMAT, enum DXGI_COLOR_SPACE_TYPE, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 41, byte_offset: 328, target_rva: 0x84320, target_id: Some("?IsXBOX@CD3D12Device@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Device::IsXBOX(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 42, byte_offset: 336, target_rva: 0x20800, target_id: Some("?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::GetHardwareProtectionCaps(int *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 43, byte_offset: 344, target_rva: 0x20880, target_id: Some("?SetTransitionalPrimaryResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetTransitionalPrimaryResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 44, byte_offset: 352, target_rva: 0x793D0, target_id: Some("?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::ResolveSharedResource(struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 45, byte_offset: 360, target_rva: 0x20820, target_id: Some("?IsMaximumFrameLatencyReached@CD3D12Device@@UEAAHI@Z"), target_name: Some("public: virtual int __cdecl CD3D12Device::IsMaximumFrameLatencyReached(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 46, byte_offset: 368, target_rva: 0x826A0, target_id: Some("?CreateFence@CD3D12Device@@UEAAJ_KIPEAPEAUIDXGIFenceInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::CreateFence(uint64_t, unsigned int, struct IDXGIFenceInternal * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 47, byte_offset: 376, target_rva: 0x844D0, target_id: Some("?OpenFence@CD3D12Device@@UEAAJPEAXPEAPEAUIDXGIFenceInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::OpenFence(void *, struct IDXGIFenceInternal * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 48, byte_offset: 384, target_rva: 0x36180, target_id: Some("?WaitForFence@CD3D12Device@@UEAAJPEAUIDXGIFenceInternal@@_KI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::WaitForFence(struct IDXGIFenceInternal *, uint64_t, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 49, byte_offset: 392, target_rva: 0x854A0, target_id: Some("?SetPresentPostSignal@CD3D12Device@@UEAAXPEAUIDXGIFenceInternal@@_KH@Z"), target_name: Some("public: virtual void __cdecl CD3D12Device::SetPresentPostSignal(struct IDXGIFenceInternal *, uint64_t, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5A00, slot: 50, byte_offset: 400, target_rva: 0x20850, target_id: Some("?QueryScanoutCaps@CD3D12Device@@UEAAJPEAUIDXGIResource@@IIIPEAW4DXGI_INTERNAL_SCANOUT_FLAGS@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Device::QueryScanoutCaps(struct IDXGIResource *, unsigned int, unsigned int, unsigned int, enum DXGI_INTERNAL_SCANOUT_FLAGS *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5B98, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5B98, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5B98, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5B98, slot: 3, byte_offset: 24, target_rva: 0x20B40, target_id: Some("?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDDIHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5B98, slot: 4, byte_offset: 32, target_rva: 0x20990, target_id: Some("?GetPrimaryDesc@CD3D12Resource@@UEAAJPEAXPEA_K@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrimaryDesc(void *, uint64_t *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5B98, slot: 5, byte_offset: 40, target_rva: 0x209F0, target_id: Some("?IsDCOutstanding@CD3D12Resource@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl CD3D12Resource::IsDCOutstanding(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5B98, slot: 6, byte_offset: 48, target_rva: 0x209C0, target_id: Some("?GetSharedHandleInternal@CD3D12Resource@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CD3D12Resource::GetSharedHandleInternal(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5B98, slot: 7, byte_offset: 56, target_rva: 0x858E0, target_id: Some("?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandleInternal(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5B98, slot: 8, byte_offset: 64, target_rva: 0x20AA0, target_id: Some("?SetSwapChainInternal@CD3D12Resource@@UEAAJPEAUIDXGISwapChainInternal@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetSwapChainInternal(struct IDXGISwapChainInternal *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 3, byte_offset: 24, target_rva: 0x2EA70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 4, byte_offset: 32, target_rva: 0x2EA90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 5, byte_offset: 40, target_rva: 0x2E8F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 6, byte_offset: 48, target_rva: 0x2E8D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 7, byte_offset: 56, target_rva: 0x2E8B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 8, byte_offset: 64, target_rva: 0x85920, target_id: Some("?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDesc(struct DXGI_SURFACE_DESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 9, byte_offset: 72, target_rva: 0x20A50, target_id: Some("?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::Map(struct DXGI_MAPPED_RECT *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5BE0, slot: 10, byte_offset: 80, target_rva: 0x20B20, target_id: Some("?Unmap@CD3D12Resource@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CD3D12Resource::Unmap(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 3, byte_offset: 24, target_rva: 0x85AD0, target_id: Some("?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateData(struct _GUID const &, unsigned int, void const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 4, byte_offset: 32, target_rva: 0x85B60, target_id: Some("?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetPrivateDataInterface(struct _GUID const &, struct IUnknown const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 5, byte_offset: 40, target_rva: 0x85A20, target_id: Some("?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetPrivateData(struct _GUID const &, unsigned int *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 6, byte_offset: 48, target_rva: 0x859D0, target_id: Some("?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetParent(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 7, byte_offset: 56, target_rva: 0x859A0, target_id: Some("?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetDevice(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 8, byte_offset: 64, target_rva: 0x209A0, target_id: Some("?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetSharedHandle(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 9, byte_offset: 72, target_rva: 0x209D0, target_id: Some("?GetUsage@CD3D12Resource@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetUsage(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 10, byte_offset: 80, target_rva: 0x20A80, target_id: Some("?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::SetEvictionPriority(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 11, byte_offset: 88, target_rva: 0x20950, target_id: Some("?GetEvictionPriority@CD3D12Resource@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::GetEvictionPriority(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 12, byte_offset: 96, target_rva: 0x20920, target_id: Some("?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSubresourceSurface(unsigned int, struct IDXGISurface2* *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5C38, slot: 13, byte_offset: 104, target_rva: 0x85880, target_id: Some("?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Resource::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CA8, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CA8, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CA8, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CA8, slot: 3, byte_offset: 24, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CA8, slot: 4, byte_offset: 32, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CA8, slot: 5, byte_offset: 40, target_rva: 0x20B00, target_id: Some("?UCBreakCyclicReferences@CD3D12Fence@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CD3D12Fence::UCBreakCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CA8, slot: 6, byte_offset: 48, target_rva: 0x20B10, target_id: Some("?UCEstablishCyclicReferences@CD3D12Fence@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CD3D12Fence::UCEstablishCyclicReferences(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CA8, slot: 7, byte_offset: 56, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CE8, slot: 0, byte_offset: 0, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CE8, slot: 1, byte_offset: 8, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CE8, slot: 2, byte_offset: 16, target_rva: 0x28270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CE8, slot: 3, byte_offset: 24, target_rva: 0x85BB0, target_id: Some("?CreateSharedHandle@CD3D12Fence@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CD3D12Fence::CreateSharedHandle(struct _SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5CE8, slot: 4, byte_offset: 32, target_rva: 0x20AB0, target_id: Some("?SetVSyncInterruptControlData@CD3D12Fence@@UEAAJU_LUID@@@Z"), target_name: Some("public: virtual long __cdecl CD3D12Fence::SetVSyncInterruptControlData(struct _LUID)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6150, slot: 0, byte_offset: 0, target_rva: 0x8E4D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6150, slot: 1, byte_offset: 8, target_rva: 0x20B80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6150, slot: 2, byte_offset: 16, target_rva: 0x20BB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6150, slot: 3, byte_offset: 24, target_rva: 0x8FAB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6150, slot: 4, byte_offset: 32, target_rva: 0x20BD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6150, slot: 5, byte_offset: 40, target_rva: 0x8FA90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6150, slot: 6, byte_offset: 48, target_rva: 0x20BA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6188, slot: 0, byte_offset: 0, target_rva: 0x8E510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6188, slot: 1, byte_offset: 8, target_rva: 0x94B30, target_id: Some("?Initialize@CHDRConverterDx11@@UEAAJ_NPEAUIUnknown@@PEAUID3D12CommandQueue@@AEBW4DXGI_FORMAT@@3I_KPEBE45@Z"), target_name: Some("public: virtual long __cdecl CHDRConverterDx11::Initialize(bool, struct IUnknown *, struct ID3D12CommandQueue *, enum DXGI_FORMAT const &, enum DXGI_FORMAT const &, unsigned int, uint64_t, unsigned char const *, uint64_t, unsigned char const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6188, slot: 2, byte_offset: 16, target_rva: 0x94970, target_id: Some("?Convert@CHDRConverterDx11@@UEAAJPEAUID3D12CommandQueue@@PEAUIDXGIResource@@II1@Z"), target_name: Some("public: virtual long __cdecl CHDRConverterDx11::Convert(struct ID3D12CommandQueue *, struct IDXGIResource *, unsigned int, unsigned int, struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6188, slot: 3, byte_offset: 24, target_rva: 0x95F50, target_id: Some("?UpdateHDRConvertCB@CHDRConverterDx11@@UEAAJ_NPEBUHDRConvertCb@@@Z"), target_name: Some("public: virtual long __cdecl CHDRConverterDx11::UpdateHDRConvertCB(bool, struct HDRConvertCb const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6188, slot: 4, byte_offset: 32, target_rva: 0x95FF0, target_id: Some("?WaitForAll@CHDRConverterDx11@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CHDRConverterDx11::WaitForAll(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6188, slot: 5, byte_offset: 40, target_rva: 0x947F0, target_id: Some("?Cleanup@CHDRConverterDx11@@UEAAX_N@Z"), target_name: Some("public: virtual void __cdecl CHDRConverterDx11::Cleanup(bool)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61B8, slot: 0, byte_offset: 0, target_rva: 0x8E550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA61B8, slot: 1, byte_offset: 8, target_rva: 0x921F0, target_id: Some("?Initialize@CHDRConverterDx12@@UEAAJ_NPEAUIUnknown@@PEAUID3D12CommandQueue@@AEBW4DXGI_FORMAT@@3I_KPEBE45@Z"), target_name: Some("public: virtual long __cdecl CHDRConverterDx12::Initialize(bool, struct IUnknown *, struct ID3D12CommandQueue *, enum DXGI_FORMAT const &, enum DXGI_FORMAT const &, unsigned int, uint64_t, unsigned char const *, uint64_t, unsigned char const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61B8, slot: 2, byte_offset: 16, target_rva: 0x90D60, target_id: Some("?Convert@CHDRConverterDx12@@UEAAJPEAUID3D12CommandQueue@@PEAUIDXGIResource@@II1@Z"), target_name: Some("public: virtual long __cdecl CHDRConverterDx12::Convert(struct ID3D12CommandQueue *, struct IDXGIResource *, unsigned int, unsigned int, struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61B8, slot: 3, byte_offset: 24, target_rva: 0x93770, target_id: Some("?UpdateHDRConvertCB@CHDRConverterDx12@@UEAAJ_NPEBUHDRConvertCb@@@Z"), target_name: Some("public: virtual long __cdecl CHDRConverterDx12::UpdateHDRConvertCB(bool, struct HDRConvertCb const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61B8, slot: 4, byte_offset: 32, target_rva: 0x938B0, target_id: Some("?WaitForAll@CHDRConverterDx12@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CHDRConverterDx12::WaitForAll(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61B8, slot: 5, byte_offset: 40, target_rva: 0x90A80, target_id: Some("?Cleanup@CHDRConverterDx12@@UEAAX_N@Z"), target_name: Some("public: virtual void __cdecl CHDRConverterDx12::Cleanup(bool)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61E8, slot: 0, byte_offset: 0, target_rva: 0x8F7B0, target_id: Some("?QueryInterface@CHDRConverter@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CHDRConverter::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61E8, slot: 1, byte_offset: 8, target_rva: 0x20B60, target_id: Some("?AddRef@CHDRConverter@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CHDRConverter::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61E8, slot: 2, byte_offset: 16, target_rva: 0x8F920, target_id: Some("?Release@CHDRConverter@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CHDRConverter::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61E8, slot: 3, byte_offset: 24, target_rva: 0x8E630, target_id: Some("?CheckSupport@CHDRConverter@@UEAAJAEAU_LUID@@IPEAUIUnknown@@AEBW4DXGI_FORMAT@@AEBW4DXGI_COLOR_SPACE_TYPE@@AEAW44@AEAW45@@Z"), target_name: Some("public: virtual long __cdecl CHDRConverter::CheckSupport(struct _LUID &, unsigned int, struct IUnknown *, enum DXGI_FORMAT const &, enum DXGI_COLOR_SPACE_TYPE const &, enum DXGI_FORMAT &, enum DXGI_COLOR_SPACE_TYPE &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61E8, slot: 4, byte_offset: 32, target_rva: 0x8EEC0, target_id: Some("?Initialize@CHDRConverter@@UEAAJPEAUIUnknown@@PEAUID3D12CommandQueue@@AEBW4DXGI_FORMAT@@2I@Z"), target_name: Some("public: virtual long __cdecl CHDRConverter::Initialize(struct IUnknown *, struct ID3D12CommandQueue *, enum DXGI_FORMAT const &, enum DXGI_FORMAT const &, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61E8, slot: 5, byte_offset: 40, target_rva: 0x8E900, target_id: Some("?Convert@CHDRConverter@@UEAAJPEAUIUnknown@@PEAUID3D12CommandQueue@@PEAUIDXGIResource@@II2@Z"), target_name: Some("public: virtual long __cdecl CHDRConverter::Convert(struct IUnknown *, struct ID3D12CommandQueue *, struct IDXGIResource *, unsigned int, unsigned int, struct IDXGIResource *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61E8, slot: 6, byte_offset: 48, target_rva: 0x8EB80, target_id: Some("?Flush@CHDRConverter@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CHDRConverter::Flush(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA61E8, slot: 7, byte_offset: 56, target_rva: 0x8F9F0, target_id: Some("?Reset@CHDRConverter@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CHDRConverter::Reset(void)"), ambiguous: false, this_adjustment: None },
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

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__clone(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_1_clone(this: *const c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 2: public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__move(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_2_move_(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::destroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_3_destroy(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual bool __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::operator()(void * &&, uint64_t &&, void * &&, uint64_t &&, unsigned int &&)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_4_operator(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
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

/// Slot 3: public: virtual long __cdecl CDXGIFactory::CreateSwapChainForCompositionSurfaceHandle(struct IUnknown *, void *, struct DXGI_SWAP_CHAIN_DESC1const *, struct IDXGIOutput *, struct IDXGISwapChain1* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactoryMedia_vslot_3_CreateSwapChainForCompositionSurfaceHandle(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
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

/// Slot 19: public: virtual long __cdecl CDXGIFactory::RegisterStereoStatusEvent(void *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIFactory7_vslot_19_RegisterStereoStatusEvent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 12: public: virtual long __cdecl CDXGIAdapter::RegisterHardwareContentProtectionTeardownStatusEvent(void *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter4_vslot_12_RegisterHardwareContentProtectionTeardownStatusEvent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 23: public: virtual struct IDXGIAdapter1* __cdecl CDXGIAdapter::GetRdpAdapter(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIAdapter4_vslot_23_GetRdpAdapter(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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
pub unsafe fn IDXGISwapChainInternal_vslot_5_GetCurrentCommandQueue(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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
pub unsafe fn IUseCounted2_vslot_8_UCQueryInterface(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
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

/// Slot 10: public: virtual void __cdecl CDXGISwapChain::GetBufferConverterInfo(struct DXGI_BUFFER_CONVERTER_INFO *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_10_GetBufferConverterInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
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
pub unsafe fn IDXGISwapChainDWM1_vslot_22_CheckMultiplaneOverlaySupport(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 25: public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_25_SetPrivateFrameDuration(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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
pub unsafe fn IDXGISwapChainDWM1_vslot_32_GetBackBufferImplicitRotationCount(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 34: public: virtual long __cdecl CDXGISwapChain::SetFrontBufferRenderingMode(int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_34_SetFrontBufferRenderingMode(this: *mut c_void, p0: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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
pub unsafe fn IDXGISwapChain4_vslot_14_ResizeTarget(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_16_GetFrameStatistics(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 1: public: virtual void __cdecl CTelemetryHelper::UnRegister(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDXGITelemetryHelper_vslot_1_UnRegister(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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
pub unsafe fn IUseCounted2_vslot_8_UCQueryInterface_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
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

/// Slot 10: public: virtual void __cdecl CDXGISwapChain::GetBufferConverterInfo(struct DXGI_BUFFER_CONVERTER_INFO *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_10_GetBufferConverterInfo_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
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

/// Slot 18: public: virtual long __cdecl CDXGISwapChain::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_18_CheckDirectFlipSupport_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChainDWM1_vslot_24_CheckPresentDurationSupport_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 25: public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_25_SetPrivateFrameDuration_2(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 34: public: virtual long __cdecl CDXGISwapChain::SetFrontBufferRenderingMode(int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_34_SetFrontBufferRenderingMode_2(this: *mut c_void, p0: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 7: public: virtual long __cdecl CDXGISwapChain::GetDevice(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_7_GetDevice_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_8_Present_2(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_14_ResizeTarget_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_15_GetContainingOutput_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 31: public: virtual long __cdecl CDXGISwapChain::SetMaximumFrameLatency(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_31_SetMaximumFrameLatency_2(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_32_GetMaximumFrameLatency_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_33_GetFrameLatencyWaitableObject_2(this: *mut c_void) -> *mut ::core::ffi::c_void {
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
pub unsafe fn IDXGISwapChain4_vslot_34_SetMatrixTransform_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_41_ApplySwapChainCreationStateFullScreen(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 7: public: virtual long __cdecl CDXGISwapChain::GetDevice(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_7_GetDevice_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_8_Present_3(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_14_ResizeTarget_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_15_GetContainingOutput_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 31: public: virtual long __cdecl CDXGISwapChain::SetMaximumFrameLatency(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_31_SetMaximumFrameLatency_3(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_32_GetMaximumFrameLatency_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_33_GetFrameLatencyWaitableObject_3(this: *mut c_void) -> *mut ::core::ffi::c_void {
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
pub unsafe fn IDXGISwapChain4_vslot_34_SetMatrixTransform_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_42_GetControllingUnknown_2(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 42) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 10: public: virtual void __cdecl CDXGISwapChain::GetBufferConverterInfo(struct DXGI_BUFFER_CONVERTER_INFO *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainTest_vslot_10_GetBufferConverterInfo_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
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

/// Slot 18: public: virtual long __cdecl CDXGISwapChain::CheckDirectFlipSupport(unsigned int, struct IDXGIResource *, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_18_CheckDirectFlipSupport_3(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 24: public: virtual long __cdecl CDXGISwapChain::CheckPresentDurationSupport(unsigned int, unsigned int *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_24_CheckPresentDurationSupport_3(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 25: public: virtual long __cdecl CDXGISwapChain::SetPrivateFrameDuration(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_25_SetPrivateFrameDuration_3(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 34: public: virtual long __cdecl CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy>::SetFrontBufferRenderingMode(int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChainDWM1_vslot_34_SetFrontBufferRenderingMode_3(this: *mut c_void, p0: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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
pub unsafe fn IDXGISwapChain4_vslot_7_GetDevice_4(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_8_Present_4(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_15_GetContainingOutput_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_31_SetMaximumFrameLatency_4(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_32_GetMaximumFrameLatency_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn IDXGISwapChain4_vslot_33_GetFrameLatencyWaitableObject_4(this: *mut c_void) -> *mut ::core::ffi::c_void {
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
pub unsafe fn IDXGISwapChain4_vslot_34_SetMatrixTransform_4(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 42: public: virtual struct IUnknown * __cdecl CDXGISwapChainDWMClass<class CDXGISwapChainDWMLegacy>::GetControllingUnknown(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISwapChain4_vslot_42_GetControllingUnknown_3(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 42) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 25: public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetPrivateFrameDuration(unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_25_SetPrivateFrameDuration(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 31: public: virtual unsigned int __cdecl CDXGISwapChainDWMLegacy::GetCurrentBackBufferIndex(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_31_GetCurrentBackBufferIndex(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 34: public: virtual long __cdecl CDXGISwapChainDWMLegacy::SetFrontBufferRenderingMode(int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ATL__CComContainedObject_class_CDXGISwapChainDWMLegacy_vslot_34_SetFrontBufferRenderingMode(this: *mut c_void, p0: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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
pub unsafe fn std__exception_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::exception::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__exception_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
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
pub unsafe fn std__bad_alloc_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::exception::what(void) const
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

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_array_new_length_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::exception::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_array_new_length_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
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
pub unsafe fn wistd____function____base_void___cdecl__struct_AUTOHDR_STRENGTH_WNF_const_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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

/// Slot 1: public: virtual void __cdecl CTelemetryHelper::UnRegister(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CTelemetryHelper_vslot_1_UnRegister(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl SwapChainAssistant::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn SwapChainAssistant_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl SwapChainAssistant::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn SwapChainAssistant_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl SwapChainAssistant::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn SwapChainAssistant_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl SwapChainAssistant::GetSwapChainObject(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn SwapChainAssistant_vslot_4_GetSwapChainObject(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl SwapChainAssistant::GetCurrentResourceAndCommandQueue(struct _GUID const &, void * *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn SwapChainAssistant_vslot_5_GetCurrentResourceAndCommandQueue(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 6: public: virtual long __cdecl SwapChainAssistant::InsertImplicitSync(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn SwapChainAssistant_vslot_6_InsertImplicitSync(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverterImpl_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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
pub unsafe fn wil__details__wnf_subscription_state_base_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: private: virtual void __cdecl std::_Ref_count_obj2<class RenderPassDx12::CGrfxPipelineState>::_Destroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Ref_count_obj2_class_RenderPassDx12__CGrfxPipelineState_vslot_0_Destroy(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: private: virtual void __cdecl std::_Ref_count_obj2<class RenderPassDx12::CGrfxPipelineState>::_Delete_this(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Ref_count_obj2_class_RenderPassDx12__CGrfxPipelineState_vslot_1_Delete_this(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Ref_count_obj2_class_RenderPassDx12__CGrfxPipelineState_vslot_2_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual void * __cdecl std::_Ref_count_base::_Get_deleter(class type_info const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Ref_count_obj2_class_RenderPassDx12__CGrfxPipelineState_vslot_3_Get_deleter(this: *const c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: private: virtual void __cdecl std::_Ref_count_obj2<class RenderPassDx12::CShaderResourceBuilderDx12>::_Destroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Ref_count_obj2_class_RenderPassDx12__CShaderResourceBuilderDx12_vslot_0_Destroy(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: private: virtual void __cdecl std::_Ref_count_obj2<class RenderPassDx12::CShaderResourceBuilderDx12>::_Delete_this(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Ref_count_obj2_class_RenderPassDx12__CShaderResourceBuilderDx12_vslot_1_Delete_this(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Ref_count_obj2_class_RenderPassDx12__CShaderResourceBuilderDx12_vslot_2_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual void * __cdecl std::_Ref_count_base::_Get_deleter(class type_info const &) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std___Ref_count_obj2_class_RenderPassDx12__CShaderResourceBuilderDx12_vslot_3_Get_deleter(this: *const c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 23: public: virtual int __cdecl CDXGIHMDEmulatedOutput::SupportsOverlays(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIOutput6_vslot_23_SupportsOverlays_2(this: *mut c_void) -> i32 {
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
pub unsafe fn IDXGIOutput6_vslot_27_GetDesc1(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 3: public: virtual long __cdecl CDXGIIndirectSwapChain::Abandon(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_vslot_3_Abandon(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual void * __cdecl CDXGIIndirectSwapChain::GetHandle(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_vslot_4_GetHandle(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CDXGIIndirectSwapChain::SetMetaData(unsigned int, void *, int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_vslot_5_SetMetaData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 6: public: virtual long __cdecl CDXGIIndirectSwapChain::SetForOutput(unsigned int, unsigned int, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_vslot_6_SetForOutput(this: *mut c_void, p0: u32, p1: u32, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 7: public: virtual void __cdecl CDXGIIndirectSwapChain::StopIndirectDisplaySession(struct IDXGIOutput *, struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CMTUseCountedObject_class_CDXGIIndirectSwapChain_vslot_7_StopIndirectDisplaySession(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 6: public: virtual long __cdecl CDXGIIndirectSwapChain::[IDXGIIndirectSwapChain]::GetParent(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_6_GetParent(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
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

/// Slot 16: public: virtual long __cdecl CDXGIUseCountedDeviceSubObjectImpl<struct IDXGIIndirectSwapChain>::GetDevice(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIIndirectSwapChain_vslot_16_GetDevice(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 0: public: virtual long __cdecl CLockOwner::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockOwner_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CLockOwner::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockOwner_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CLockOwner::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockOwner_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual void __cdecl CLockOwner::LOEnter(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockOwner_vslot_3_LOEnter(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual void __cdecl CLockOwner::LOLeave(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockOwner_vslot_4_LOLeave(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual int __cdecl CLockOwner::LOTryEnter(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CLockOwner_vslot_5_LOTryEnter(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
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

/// Slot 4: public: virtual long __cdecl CD3D12Device::RotateResourceIdentities(struct IDXGIResource *, struct IDXGIResource * const *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_4_RotateResourceIdentities(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 5: public: virtual long __cdecl CD3D12Device::GetContextResolver(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_5_GetContextResolver(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 8: public: virtual long __cdecl CD3D12Device::SetDisplayMode(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_8_SetDisplayMode(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 16: public: virtual void __cdecl CD3D12Device::ReleaseResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_16_ReleaseResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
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

/// Slot 19: public: virtual long __cdecl CD3D12Device::Map(struct IDXGIResource *, unsigned int, struct DXGI_MAPPED_RECT *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_19_Map(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 20: public: virtual void __cdecl CD3D12Device::Unmap(struct IDXGIResource *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_20_Unmap(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 30: public: virtual long __cdecl CD3D12Device::PresentMultiplaneOverlay(struct IDXGIResource *, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_30_PresentMultiplaneOverlay(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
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

/// Slot 37: public: virtual void __cdecl CD3D12Device::DeviceCompletedHWNDFullscreenTransition(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_37_DeviceCompletedHWNDFullscreenTransition(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 37) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 38: public: virtual long __cdecl CD3D12Device::SetHardwareProtection(struct IDXGIResource *, int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_38_SetHardwareProtection(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 38) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 43: public: virtual void __cdecl CD3D12Device::SetTransitionalPrimaryResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_43_SetTransitionalPrimaryResource(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 43) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 45: public: virtual int __cdecl CD3D12Device::IsMaximumFrameLatencyReached(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_45_IsMaximumFrameLatencyReached(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 45) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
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

/// Slot 50: public: virtual long __cdecl CD3D12Device::QueryScanoutCaps(struct IDXGIResource *, unsigned int, unsigned int, unsigned int, enum DXGI_INTERNAL_SCANOUT_FLAGS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_50_QueryScanoutCaps(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 50) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 51: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_51_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 51) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 9: public: virtual void __cdecl CDXGILightweightDevice::ReleaseFromSwapChain(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGILightweightDevice_vslot_9_ReleaseFromSwapChain(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 10: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGILightweightDevice_vslot_10_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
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

/// Slot 9: public: virtual void __cdecl CDXGILightweightDevice::ReleaseFromSwapChain(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGILightweightDevice_vslot_9_ReleaseFromSwapChain_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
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

/// Slot 4: public: virtual long __cdecl CD3D12Resource::GetPrimaryDesc(void *, uint64_t *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_4_GetPrimaryDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual int __cdecl CD3D12Resource::IsDCOutstanding(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_5_IsDCOutstanding(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual void * __cdecl CD3D12Resource::GetSharedHandleInternal(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_6_GetSharedHandleInternal(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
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

/// Slot 8: public: virtual long __cdecl CD3D12Resource::SetSwapChainInternal(struct IDXGISwapChainInternal *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_8_SetSwapChainInternal(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 9: public: virtual long __cdecl CD3D12Resource::Map(struct DXGI_MAPPED_RECT *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISurface_vslot_9_Map(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 10: public: virtual long __cdecl CD3D12Resource::Unmap(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISurface_vslot_10_Unmap(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 9: public: virtual long __cdecl CD3D12Resource::GetUsage(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_9_GetUsage(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CD3D12Resource::SetEvictionPriority(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_10_SetEvictionPriority(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 11: public: virtual long __cdecl CD3D12Resource::GetEvictionPriority(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_11_GetEvictionPriority(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 12: public: virtual long __cdecl CD3D12Resource::CreateSubresourceSurface(unsigned int, struct IDXGISurface2* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_12_CreateSubresourceSurface(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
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

/// Slot 4: public: virtual long __cdecl CD3D12Resource::GetPrimaryDesc(void *, uint64_t *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_4_GetPrimaryDesc_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual int __cdecl CD3D12Resource::IsDCOutstanding(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_5_IsDCOutstanding_2(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual void * __cdecl CD3D12Resource::GetSharedHandleInternal(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_6_GetSharedHandleInternal_2(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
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

/// Slot 8: public: virtual long __cdecl CD3D12Resource::SetSwapChainInternal(struct IDXGISwapChainInternal *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_8_SetSwapChainInternal_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 9: public: virtual long __cdecl CD3D12Resource::Map(struct DXGI_MAPPED_RECT *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISurface_vslot_9_Map_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 10: public: virtual long __cdecl CD3D12Resource::Unmap(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISurface_vslot_10_Unmap_2(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 9: public: virtual long __cdecl CD3D12Resource::GetUsage(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_9_GetUsage_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CD3D12Resource::SetEvictionPriority(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_10_SetEvictionPriority_2(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 11: public: virtual long __cdecl CD3D12Resource::GetEvictionPriority(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_11_GetEvictionPriority_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 12: public: virtual long __cdecl CD3D12Resource::CreateSubresourceSurface(unsigned int, struct IDXGISurface2* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_12_CreateSubresourceSurface_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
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
pub unsafe fn ID3D12SwapChainAssistant_vslot_4_GetSwapChainObject_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 4: public: virtual long __cdecl CD3D12Device::RotateResourceIdentities(struct IDXGIResource *, struct IDXGIResource * const *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_4_RotateResourceIdentities_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 5: public: virtual long __cdecl CD3D12Device::GetContextResolver(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_5_GetContextResolver_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 8: public: virtual long __cdecl CD3D12Device::SetDisplayMode(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_8_SetDisplayMode_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 16: public: virtual void __cdecl CD3D12Device::ReleaseResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_16_ReleaseResource_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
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

/// Slot 19: public: virtual long __cdecl CD3D12Device::Map(struct IDXGIResource *, unsigned int, struct DXGI_MAPPED_RECT *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_19_Map_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 20: public: virtual void __cdecl CD3D12Device::Unmap(struct IDXGIResource *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_20_Unmap_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 30: public: virtual long __cdecl CD3D12Device::PresentMultiplaneOverlay(struct IDXGIResource *, unsigned int, struct _DXGI_PRESENT_MULTIPLANE_OVERLAY const *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_30_PresentMultiplaneOverlay_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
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

/// Slot 37: public: virtual void __cdecl CD3D12Device::DeviceCompletedHWNDFullscreenTransition(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_37_DeviceCompletedHWNDFullscreenTransition_2(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 37) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 38: public: virtual long __cdecl CD3D12Device::SetHardwareProtection(struct IDXGIResource *, int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_38_SetHardwareProtection_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 38) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 43: public: virtual void __cdecl CD3D12Device::SetTransitionalPrimaryResource(struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_43_SetTransitionalPrimaryResource_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 43) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 45: public: virtual int __cdecl CD3D12Device::IsMaximumFrameLatencyReached(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_45_IsMaximumFrameLatencyReached_2(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 45) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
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

/// Slot 50: public: virtual long __cdecl CD3D12Device::QueryScanoutCaps(struct IDXGIResource *, unsigned int, unsigned int, unsigned int, enum DXGI_INTERNAL_SCANOUT_FLAGS *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIDeviceInternal3_vslot_50_QueryScanoutCaps_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 50) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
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

/// Slot 4: public: virtual long __cdecl CD3D12Resource::GetPrimaryDesc(void *, uint64_t *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_4_GetPrimaryDesc_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual int __cdecl CD3D12Resource::IsDCOutstanding(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_5_IsDCOutstanding_3(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual void * __cdecl CD3D12Resource::GetSharedHandleInternal(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_6_GetSharedHandleInternal_3(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 8: public: virtual long __cdecl CD3D12Resource::SetSwapChainInternal(struct IDXGISwapChainInternal *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResourceInternal2_vslot_8_SetSwapChainInternal_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 9: public: virtual long __cdecl CD3D12Resource::Map(struct DXGI_MAPPED_RECT *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISurface_vslot_9_Map_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 10: public: virtual long __cdecl CD3D12Resource::Unmap(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGISurface_vslot_10_Unmap_3(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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

/// Slot 9: public: virtual long __cdecl CD3D12Resource::GetUsage(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_9_GetUsage_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CD3D12Resource::SetEvictionPriority(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_10_SetEvictionPriority_3(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 11: public: virtual long __cdecl CD3D12Resource::GetEvictionPriority(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_11_GetEvictionPriority_3(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 12: public: virtual long __cdecl CD3D12Resource::CreateSubresourceSurface(unsigned int, struct IDXGISurface2* *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IDXGIResource1_vslot_12_CreateSubresourceSurface_3(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 5: public: virtual void __cdecl CD3D12Fence::UCBreakCyclicReferences(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_5_UCBreakCyclicReferences(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual void __cdecl CD3D12Fence::UCEstablishCyclicReferences(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IUseCounted_vslot_6_UCEstablishCyclicReferences(this: *mut c_void) -> () {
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

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wil__details__wnf_subscription_state_struct_AUTOHDR_STRENGTH_WNF_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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
pub unsafe fn CHDRConverterDx11_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 2: public: virtual long __cdecl CHDRConverterDx11::Convert(struct ID3D12CommandQueue *, struct IDXGIResource *, unsigned int, unsigned int, struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverterDx11_vslot_2_Convert(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 3: public: virtual long __cdecl CHDRConverterDx11::UpdateHDRConvertCB(bool, struct HDRConvertCb const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverterDx11_vslot_3_UpdateHDRConvertCB(this: *mut c_void, p0: bool, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, bool, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: public: virtual long __cdecl CHDRConverterDx11::WaitForAll(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverterDx11_vslot_4_WaitForAll(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual void __cdecl CHDRConverterDx11::Cleanup(bool)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverterDx11_vslot_5_Cleanup(this: *mut c_void, p0: bool) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, bool) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverterDx12_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 2: public: virtual long __cdecl CHDRConverterDx12::Convert(struct ID3D12CommandQueue *, struct IDXGIResource *, unsigned int, unsigned int, struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverterDx12_vslot_2_Convert(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 3: public: virtual long __cdecl CHDRConverterDx12::UpdateHDRConvertCB(bool, struct HDRConvertCb const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverterDx12_vslot_3_UpdateHDRConvertCB(this: *mut c_void, p0: bool, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, bool, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 4: public: virtual long __cdecl CHDRConverterDx12::WaitForAll(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverterDx12_vslot_4_WaitForAll(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual void __cdecl CHDRConverterDx12::Cleanup(bool)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverterDx12_vslot_5_Cleanup(this: *mut c_void, p0: bool) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, bool) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CHDRConverter::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverter_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CHDRConverter::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverter_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CHDRConverter::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverter_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CHDRConverter::CheckSupport(struct _LUID &, unsigned int, struct IUnknown *, enum DXGI_FORMAT const &, enum DXGI_COLOR_SPACE_TYPE const &, enum DXGI_FORMAT &, enum DXGI_COLOR_SPACE_TYPE &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverter_vslot_3_CheckSupport(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 4: public: virtual long __cdecl CHDRConverter::Initialize(struct IUnknown *, struct ID3D12CommandQueue *, enum DXGI_FORMAT const &, enum DXGI_FORMAT const &, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverter_vslot_4_Initialize(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 5: public: virtual long __cdecl CHDRConverter::Convert(struct IUnknown *, struct ID3D12CommandQueue *, struct IDXGIResource *, unsigned int, unsigned int, struct IDXGIResource *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverter_vslot_5_Convert(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 6: public: virtual long __cdecl CHDRConverter::Flush(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverter_vslot_6_Flush(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual void __cdecl CHDRConverter::Reset(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CHDRConverter_vslot_7_Reset(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}
