// Windissect exact-build RVA call helpers. DO NOT EDIT.
// Configure set_resolver() with a loader that validates the expected build.
#pragma once
#include <cstddef>
#include <cstdint>
#include <cstdlib>

#if defined(_M_IX86) || defined(__i386__)
#error "Windissect typed direct calls currently require the Windows x64 ABI"
#endif

namespace windissect_calls {
using ResolveRva = const void* (*)(std::uint32_t);
#if defined(_WIN32)
extern "C" __declspec(dllimport) void* __stdcall GetModuleHandleW(const wchar_t*);
[[nodiscard]] inline const void* default_resolver(std::uint32_t rva) {
static constexpr wchar_t module_name[9] = {0x0064, 0x0078, 0x0067, 0x0069, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000};
const auto base = static_cast<const std::uint8_t*>(GetModuleHandleW(module_name));
if (base == nullptr) return nullptr;
const auto pe = *reinterpret_cast<const std::uint32_t*>(base + 0x3c);
const auto live_timestamp = *reinterpret_cast<const std::uint32_t*>(base + pe + 8);
const auto image_size = *reinterpret_cast<const std::uint32_t*>(base + pe + 80);
if (live_timestamp != 1192095361U || rva >= image_size) return nullptr;
return base + rva;
}
inline ResolveRva resolver = nullptr; // Explicit identity/lifetime-validating resolver required.
#else
inline ResolveRva resolver = nullptr;
#endif
inline void set_resolver(ResolveRva value) noexcept { resolver = value; }
[[nodiscard]] inline const void* require(std::uint32_t rva) {
if (resolver == nullptr) std::abort();
const void* address = resolver(rva);
if (address == nullptr) std::abort();
return address;
}
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "f5af9340ac3bc642fb2db6a77eb1574154fe999588556c949b73ab59da779c5a"; }

// RVA 0x2EA0; ?UCEstablishCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EA0U)));
    target(self);
}

// RVA 0x2EA0; ?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ; PDB internal.
inline void CDXGISwapChain_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EA0U)));
    target(self);
}

// RVA 0x2EBC; ?FinalConstruct@CDXGIIndirectSwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_FinalConstruct(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EBCU)));
    target(self, p0);
}

// RVA 0x326C; ?ConstructSwapChain@CDXGISwapChainDWMLegacy@@QEAAXAEBUTConstructorArgs@CDXGISwapChain@@@Z; PDB internal.
inline void CDXGISwapChainDWMLegacy_ConstructSwapChain(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x326CU)));
    target(self, p0);
}

// RVA 0x32E0; ?QueryInterface@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32E0U)));
    return target(self, p0, p1);
}

// RVA 0x3300; ?QueryInterface@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3300U)));
    return target(self, p0, p1);
}

// RVA 0x3370; ?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3370U)));
    return target(self, p0, p1);
}

// RVA 0x337C; ?_InternalQueryInterface@CDXGIOutput@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x337CU)));
    return target(self, p0, p1);
}

// RVA 0x34B0; ?QueryInterface@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDelegatingUseCountedObject_class_CD3D12Resource__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34B0U)));
    return target(self, p0, p1);
}

// RVA 0x34B0; ?QueryInterface@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Resource__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34B0U)));
    return target(self, p0, p1);
}

// RVA 0x35D0; ?InlineIsEqualUnknown@ATL@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_InlineIsEqualUnknown(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35D0U)));
    return target(self, p0);
}

// RVA 0x3600; ?AtlInternalQueryInterface@ATL@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@1@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_AtlInternalQueryInterface(void* self, void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3600U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3768; ?InitThunks@CDXGIIndirectSwapChain@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_InitThunks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3768U)));
    return target(self);
}

// RVA 0x3984; ?Open@CDXGIIndirectSwapChain@@AEAAXPEAXKHPEBG0K@Z; PDB internal.
inline void CDXGIIndirectSwapChain_Open(void* self, void* p0, std::uint32_t p1, std::int32_t p2, const void* p3, void* p4, std::uint32_t p5) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::int32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3984U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3E5C; ?CreateIndirectSwapChainImpl@CDXGIFactory@@AEAAJPEAUIDXGIDevice@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateIndirectSwapChainImpl(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E5CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F10; ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F10U)));
    return target(self, p0);
}

// RVA 0x4440; ?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4440U)));
    return target(self, p0, p1, p2);
}

// RVA 0x44D0; ?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetGlobalMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4560; ?SetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetMetaData(void* self, std::uint32_t p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4560U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45DC; ?HResultFromNT@CDXGIIndirectSwapChain@@CAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_HResultFromNT(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45DCU)));
    return target(p0);
}

// RVA 0x4650; ?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetGammaControlCapabilities(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4650U)));
    return target(self, p0);
}

// RVA 0x495C; ?PrepareIndirectPresent@CDXGISwapChain@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PrepareIndirectPresent(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x495CU)));
    return target(self, p0);
}

// RVA 0x4AB8; ?SetupIndirectSwapChain@CDXGISwapChain@@AEAAJHPEAVCDXGIOutput@@PEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetupIndirectSwapChain(void* self, std::int32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AB8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E40; ?Release@?$CComPtrBase@UID3D12CommandQueue@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12CommandQueue__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E40U)));
    target(self);
}

// RVA 0x4E40; ?Release@?$CComPtrBase@UID3D12Fence@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12Fence__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E40U)));
    target(self);
}

// RVA 0x4E40; ?Release@?$CComPtrBase@UIDXGIDeviceInternal3@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIDeviceInternal3__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E40U)));
    target(self);
}

// RVA 0x4E40; ?Release@?$CComPtrBase@UIDXGIFenceInternal@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIFenceInternal__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E40U)));
    target(self);
}

// RVA 0x4E40; ?Release@?$CComPtrBase@UIDXGIIndirectSwapChain@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIIndirectSwapChain__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E40U)));
    target(self);
}

// RVA 0x4E40; ?Release@?$CComPtrBase@UIDXGILightweightDevice@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGILightweightDevice__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E40U)));
    target(self);
}

// RVA 0x4E70; ?SetForOutput@CDXGIIndirectSwapChain@@QEAAJPEAUIDXGIOutput@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetForOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E70U)));
    return target(self, p0, p1);
}

// RVA 0x52D0; ?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CD3D12Device_GetFlipExSemaphoreHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52D0U)));
    return target(self);
}

// RVA 0x5398; ?AdjustPresentLimitSemaphore@CD3D12Device@@AEAAXI@Z; PDB internal.
inline void CD3D12Device_AdjustPresentLimitSemaphore(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5398U)));
    target(self, p0);
}

// RVA 0x5430; ?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_DriverSupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5430U)));
    return target(self);
}

// RVA 0x54A4; ?GetAdapterKernelHandle@CD3D12Device@@AEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetAdapterKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54A4U)));
    return target(self, p0);
}

// RVA 0x577C; ?GetBaseAdapter@CD3D12Device@@AEAAJAEAV?$CComPtr@UIDXGIAdapter@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetBaseAdapter(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x577CU)));
    return target(self, p0);
}

// RVA 0x57E0; ?Reset@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57E0U)));
    target(self);
}

// RVA 0x5858; ?Release@?$CComPtrBase@UID3D12Device@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12Device__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5858U)));
    target(self);
}

// RVA 0x5888; ?Cleanup@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_Cleanup(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5888U)));
    target(self);
}

// RVA 0x59AC; ?DeviceInternalPresent@CDXGISwapChain@@IEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_DeviceInternalPresent(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59ACU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5AB4; ?PresentExtended@CD3D12Device@@QEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_PresentExtended(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AB4U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x65C0; ?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C0U)));
    return target(self);
}

// RVA 0x65DC; ?MarkPresent@CD3D12Device@@QEAAXPEBUDXGI_PRESENTSURFACE@@IPEBU_D3DKMT_PRESENT@@@Z; PDB internal.
inline void CD3D12Device_MarkPresent(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65DCU)));
    target(self, p0, p1, p2);
}

// RVA 0x6660; ?InsertImplicitSync@CD3D12Device@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_InsertImplicitSync(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6660U)));
    return target(self);
}

// RVA 0x677C; ??4?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAAPEAUID3D12CommandQueue@@AEBV01@@Z; PDB internal.
[[nodiscard]] inline void* CComPtr_struct_ID3D12CommandQueue__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x677CU)));
    return target(self, p0);
}

// RVA 0x67D8; ?DestroyBackBuffers@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyBackBuffers(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67D8U)));
    target(self);
}

// RVA 0x695C; ?WaitForIdle@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_WaitForIdle(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x695CU)));
    target(self);
}

// RVA 0x6A88; ?DestroyFullscreenProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyFullscreenProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A88U)));
    target(self);
}

// RVA 0x6AD4; ?SetHybridCrossAdapterFlip@CDXGISwapChain@@AEAAJ_NAEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetHybridCrossAdapterFlip(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AD4U)));
    return target(self, p0, p1);
}

// RVA 0x6FB0; ?AtlComPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* ATL_AtlComPtrAssign(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FB0U)));
    return target(self, p0, p1);
}

// RVA 0x704C; ?GetConfigValueFromBuffer@@YAIPEBXK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_GetConfigValueFromBuffer(const void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x704CU)));
    return target(p0, p1);
}

// RVA 0x7300; ?DllMainInt@CModule@@QEAAHPEAUHINSTANCE__@@KPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CModule_DllMainInt(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7300U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7860; ?DestroyMutex@CDXGIMutexInSeparateThread@@QEAAXXZ; PDB internal.
inline void CDXGIMutexInSeparateThread_DestroyMutex(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7860U)));
    target(self);
}

// RVA 0x789C; ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAXXZ; PDB internal.
inline void ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__CleanupThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x789CU)));
    target(self);
}

// RVA 0x7930; ?Register@CDXGITelemetryHelper@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGITelemetryHelper_Register(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7930U)));
    return target(self);
}

// RVA 0x7960; ?Register@CTelemetryHelper@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTelemetryHelper_Register(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7960U)));
    return target(self);
}

// RVA 0x7AD4; ?DeInit@AdapterEnumModuleData@@QEAAXXZ; PDB internal.
inline void AdapterEnumModuleData_DeInit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD4U)));
    target(self);
}

// RVA 0x7C24; ?DeInit@OcclusionModuleData@@QEAAXXZ; PDB internal.
inline void OcclusionModuleData_DeInit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C24U)));
    target(self);
}

// RVA 0x7C6C; ?DeInit@StereoModuleData@@QEAAXXZ; PDB internal.
inline void StereoModuleData_DeInit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C6CU)));
    target(self);
}

// RVA 0x7CF0; ?ReleaseRedirectionSurface@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_ReleaseRedirectionSurface(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CF0U)));
    target(self);
}

// RVA 0x7DA0; ?DestroyWindowedProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyWindowedProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DA0U)));
    target(self);
}

// RVA 0x7EB8; ??4?$unique_usecntptr@UIDXGIResource@@@@QEAAAEAU0@$$QEAU0@@Z; PDB internal.
[[nodiscard]] inline void* unique_usecntptr_struct_IDXGIResource__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EB8U)));
    return target(self, p0);
}

// RVA 0x7F30; ?RegisterHardwareContentProtectionTeardownStatusEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_RegisterHardwareContentProtectionTeardownStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F30U)));
    return target(self, p0, p1);
}

// RVA 0x80D4; ?Init@HardwareContentProtectionTeardownModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t HardwareContentProtectionTeardownModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80D4U)));
    return target(self);
}

// RVA 0x8198; ?Dupe@NotificationRecord@NotificationRegistry@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_Dupe(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8198U)));
    return target(self);
}

// RVA 0x8218; ?ReleaseHybridFSSurfaces@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_ReleaseHybridFSSurfaces(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8218U)));
    target(self);
}

// RVA 0x8310; ?RegisterAdaptersChangedEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterAdaptersChangedEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8310U)));
    return target(self, p0, p1);
}

// RVA 0x83A0; ?Init@AdapterEnumModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t AdapterEnumModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83A0U)));
    return target(self);
}

// RVA 0x86D0; ?IsStereoEnabled@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86D0U)));
    return target(self);
}

// RVA 0x8858; ?GetStereoConfigDefaultValue@@YAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_GetStereoConfigDefaultValue() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8858U)));
    return target();
}

// RVA 0x88A0; ?UnregisterAdaptersChangedEvent@CDXGIFactory@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_UnregisterAdaptersChangedEvent(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88A0U)));
    return target(self, p0);
}

// RVA 0x8AD0; ?ClearAllDetours@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ClearAllDetours(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AD0U)));
    return target(self);
}

// RVA 0x8B90; ?UnregisterOcclusionStatus@CDXGIFactory@@UEAAXK@Z; PDB internal.
inline void CDXGIFactory_UnregisterOcclusionStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B90U)));
    target(self, p0);
}

// RVA 0x8C00; ?Unregister@NotificationRegistry@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_Unregister(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C00U)));
    return target(self, p0);
}

// RVA 0x8C80; ?InsertNotificationRecord@NotificationRegistry@@AEAAJPEAUNotificationRecord@1@_NAEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_InsertNotificationRecord(void* self, void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8E08; ?Release@CrossAdapterFence@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CrossAdapterFence_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E08U)));
    target(self);
}

// RVA 0x8FA8; ?Close@SafeHANDLE@@QEAAXXZ; PDB internal.
inline void SafeHANDLE_Close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FA8U)));
    target(self);
}

// RVA 0x9108; ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAXXZ; PDB internal.
inline void ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__CleanupThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9108U)));
    target(self);
}

// RVA 0x9194; ?RegisterEvent@NotificationRegistry@@QEAAJPEAX_NPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_RegisterEvent(void* self, void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9194U)));
    return target(self, p0, p1, p2);
}

// RVA 0x91E0; ?RegisterOcclusionStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterOcclusionStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91E0U)));
    return target(self, p0, p1);
}

// RVA 0x92D0; ?Init@OcclusionModuleData@@QEAAXXZ; PDB internal.
inline void OcclusionModuleData_Init(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92D0U)));
    target(self);
}

// RVA 0x94E0; ?Attach@?$CComPtrBase@VCDXGISwapChain@@@ATL@@QEAAXPEAVCDXGISwapChain@@@Z; PDB internal.
inline void CComPtrBase_class_CDXGISwapChain__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94E0U)));
    target(self, p0);
}

// RVA 0x978C; ?GetSwapChain@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* CLazyModule_GetSwapChain(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x978CU)));
    return target(self, p0);
}

// RVA 0xA724; ?ClearAdapters@CDXGIFactory@@AEAAXP6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z; PDB internal.
inline void CDXGIFactory_ClearAdapters(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA724U)));
    target(self, p0);
}

// RVA 0xAABC; ?FinalRelease@CDXGIOutput@@QEAAXXZ; PDB internal.
inline void CDXGIOutput_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAABCU)));
    target(self);
}

// RVA 0xAC34; ?RemoveObjectFromDebug@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@IEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__RemoveObjectFromDebug(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAC34U)));
    target(self);
}

// RVA 0xAD68; ?FinalRelease@CDXGIAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIAdapter_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAD68U)));
    target(self);
}

// RVA 0xAE6C; ?FinalRelease@CDXGIBaseAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIBaseAdapter_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE6CU)));
    target(self);
}

// RVA 0xB044; ?Destroy@CDestructionNotifier@@QEAAXXZ; PDB internal.
inline void CDestructionNotifier_Destroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB044U)));
    target(self);
}

// RVA 0xB16C; ??4SAdapterDesc@@QEAAAEAU0@$$QEAU0@@Z; PDB internal.
[[nodiscard]] inline void* SAdapterDesc_operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB16CU)));
    return target(self, p0);
}

// RVA 0xB7C4; ?IsSoftware@SAdapterDesc@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool SAdapterDesc_IsSoftware(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7C4U)));
    return target(self);
}

// RVA 0xBD10; ?IsMultiSession0@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsMultiSession0() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBD10U)));
    return target();
}

// RVA 0xBD50; ?MakeWindowAssociation@CDXGIFactory@@UEAAJPEAUHWND__@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_MakeWindowAssociation(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBD50U)));
    return target(self, p0, p1);
}

// RVA 0xC390; ?EnumOutputs@CDXGIAdapter@@UEAAJIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC390U)));
    return target(self, p0, p1);
}

// RVA 0xC4DC; ?EnumOutputsImpl@CDXGIAdapter@@IEAAJIIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputsImpl(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC4DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xC91C; ?CreateInstance@?$CComObject@VCDXGIOutput@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutput__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC91CU)));
    return target(p0);
}

// RVA 0xCA6C; ?SetOrdinalAndTakeRef@CDXGIAdapter@@QEAAXIPEAVCDXGIFactory@@PEAUHINSTANCE__@@@Z; PDB internal.
inline void CDXGIAdapter_SetOrdinalAndTakeRef(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = void (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCA6CU)));
    target(self, p0, p1, p2);
}

// RVA 0xCF94; ?TakeRef@CDXGIOutput@@QEAAXAEBUSOutputDesc@@PEAVCDXGIAdapter@@@Z; PDB internal.
inline void CDXGIOutput_TakeRef(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCF94U)));
    target(self, p0, p1);
}

// RVA 0xD6E0; ?LoadThunks@CDXGIBaseAdapter@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_LoadThunks(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6E0U)));
    return target(self);
}

// RVA 0xDF08; ?OpenAdapter@CDXGIAdapter@@IEAAXXZ; PDB internal.
inline void CDXGIAdapter_OpenAdapter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDF08U)));
    target(self);
}

// RVA 0xE638; ?CreateInstance@?$CComObject@VCDXGIAdapter@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIAdapter__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE638U)));
    return target(p0);
}

// RVA 0xF378; ?EnumAdapterImpl@CDXGIFactory@@QEAAJIPEAPEAUIDXGIAdapter1@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapterImpl(void* self, std::uint32_t p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF378U)));
    return target(self, p0, p1, p2);
}

// RVA 0xF9D0; ?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapters1(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF9D0U)));
    return target(self, p0, p1);
}

// RVA 0xF9E0; ?EnumAdapters@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapters(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF9E0U)));
    return target(self, p0, p1);
}

// RVA 0xFB98; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFB98U)));
    target(p0);
}

// RVA 0xFBD4; ?CreateInstance@?$CComObject@VCDXGIFactory@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIFactory__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFBD4U)));
    return target(p0);
}

// RVA 0xFF2C; ?Init@CComCriticalSection@ATL@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CComCriticalSection_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFF2CU)));
    return target(self);
}

// RVA 0xFF5C; ?FinalConstruct@CDXGIFactory@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_FinalConstruct(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFF5CU)));
    return target(self);
}

// RVA 0x10154; ?CompatValueImpl@@YAHPEBDPEA_K_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CompatValueImpl(const void* p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(const void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10154U)));
    return target(p0, p1, p2);
}

// RVA 0x10220; ?CompatValue@@YAHPEBDPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t global_CompatValue(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10220U)));
    return target(p0, p1);
}

// RVA 0x103C0; ?CompatString@@YAHPEBDPEA_KPEAD_N@Z; PE export.
[[nodiscard]] inline std::int32_t global_CompatString(const void* p0, void* p1, void* p2, bool p3) {
    using Fn = std::int32_t (*)(const void*, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x103C0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x10780; ?Lock@?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CComCritSecLock_class_ATL__CComCriticalSection__Lock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10780U)));
    return target(self);
}

// RVA 0x107AC; ??$BinaryCompatValue@$0BF@@@YA_NAEAY0BF@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_21(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x107ACU)));
    return target(p0, p1, p2);
}

// RVA 0x107AC; ??$BinaryCompatValue@$0BK@@@YA_NAEAY0BK@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_26(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x107ACU)));
    return target(p0, p1, p2);
}

// RVA 0x107AC; ??$BinaryCompatValue@$0BM@@@YA_NAEAY0BM@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_28(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x107ACU)));
    return target(p0, p1, p2);
}

// RVA 0x107AC; ??$BinaryCompatValue@$0BN@@@YA_NAEAY0BN@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_29(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x107ACU)));
    return target(p0, p1, p2);
}

// RVA 0x10920; ?NotifyAll@NotificationRegistry@@QEBAXXZ; PDB internal.
inline void NotificationRegistry_NotifyAll(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10920U)));
    target(self);
}

// RVA 0x10D74; ?Notify@NotificationRecord@NotificationRegistry@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_Notify(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10D74U)));
    return target(self);
}

// RVA 0x10F80; ??$BinaryCompatValue@$0BP@@@YA_NAEAY0BP@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_31(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10F80U)));
    return target(p0, p1, p2);
}

// RVA 0x10FA4; ??$BinaryCompatValue@$0BE@@@YA_NAEAY0BE@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_20(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10FA4U)));
    return target(p0, p1, p2);
}

// RVA 0x10FA4; ??$BinaryCompatValue@$0BG@@@YA_NAEAY0BG@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_22(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10FA4U)));
    return target(p0, p1, p2);
}

// RVA 0x10FC4; ?GetContainingOutputImpl@CDXGISwapChain@@QEAAJPEAPEAUIDXGIOutput@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetContainingOutputImpl(void* self, void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10FC4U)));
    return target(self, p0, p1);
}

// RVA 0x111B0; ?IsHwndUnderlying@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHwndUnderlying(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x111B0U)));
    return target(self);
}

// RVA 0x111D0; ?GetContainedOutputHwnd@@YAJPEAUHWND__@@AEBV?$CComPtr@VCDXGIFactory@@@ATL@@PEAVCDXGIAdapter@@PEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetContainedOutputHwnd(void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x111D0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x113B4; ?IsCoreWindowDerived@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCoreWindowDerived(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x113B4U)));
    return target(self);
}

// RVA 0x11480; ?DoesProcessHaveAnyAdapterBlockList@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_DoesProcessHaveAnyAdapterBlockList() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11480U)));
    return target();
}

// RVA 0x11C1C; ?ExplicitSynch@CDXGISwapChain@@IEAAXI@Z; PDB internal.
inline void CDXGISwapChain_ExplicitSynch(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11C1CU)));
    target(self, p0);
}

// RVA 0x11ED0; ?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetContainingOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11ED0U)));
    return target(self, p0);
}

// RVA 0x1215C; ?IsHdrEnabled@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsHdrEnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1215CU)));
    return target(self);
}

// RVA 0x12230; ?GetPathId@CDXGIOutput@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIOutput_GetPathId(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12230U)));
    return target(self);
}

// RVA 0x12288; ?InitDirectFlip@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitDirectFlip(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12288U)));
    target(self);
}

// RVA 0x12780; ?InternalGetAdapterDesc@CDXGIBaseAdapter@@QEAAAEBUSAdapterDesc@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIBaseAdapter_InternalGetAdapterDesc(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12780U)));
    return target(self);
}

// RVA 0x127C0; ??$IsFlipModel@$0A@@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFlipModel_0(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x127C0U)));
    return target(self);
}

// RVA 0x12AAC; ?IsRemoteDevice@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsRemoteDevice() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12AACU)));
    return target();
}

// RVA 0x12B00; ?InitializeSwapChainDeviceState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainDeviceState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12B00U)));
    target(self);
}

// RVA 0x12BC0; ?BindToDwm@CDXGISwapChain@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_BindToDwm(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12BC0U)));
    return target(self);
}

// RVA 0x13308; ?RetrieveKMTHandle@@YAIPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_RetrieveKMTHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13308U)));
    return target(p0);
}

// RVA 0x135A4; ?DXGIThrowFailure@@YAXJ@Z; PDB internal.
inline void global_DXGIThrowFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x135A4U)));
    target(p0);
}

// RVA 0x135A4; ?ThrowFailure@@YAXJ@Z; PDB internal.
inline void global_ThrowFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x135A4U)));
    target(p0);
}

// RVA 0x13994; ?GetActivePathAndMode@CDXGIOutput@@QEAAJAEAUDISPLAYCONFIG_PATH_INFO@@AEAUDISPLAYCONFIG_MODE_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetActivePathAndMode(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13994U)));
    return target(self, p0, p1);
}

// RVA 0x13CA0; ?FillModeDescFromDesktopWithQDC@CDXGIOutput@@QEAAXAEAUDXGI_MODE_DESC1@@I@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktopWithQDC(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13CA0U)));
    target(self, p0, p1);
}

// RVA 0x13D54; ?InsertSwapChain@CLazyModule@@QEAAJPEAVCDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CLazyModule_InsertSwapChain(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13D54U)));
    return target(self, p0);
}

// RVA 0x13E28; ?BlitOcclusionWarn@CLazyModule@@QEAAXPEAVCDXGIFactory@@@Z; PDB internal.
inline void CLazyModule_BlitOcclusionWarn(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13E28U)));
    target(self, p0);
}

// RVA 0x13E74; ?IsRemoteDeviceUsingXddmOutputs@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsRemoteDeviceUsingXddmOutputs() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13E74U)));
    return target();
}

// RVA 0x13EF0; ?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_2__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13EF0U)));
    return target(self, p0, p1);
}

// RVA 0x1462C; ?FinalConstruct@CDXGISwapChainApplicationClass@@QEAAXAEBUTConstructorArgs@CDXGISwapChain@@@Z; PDB internal.
inline void CDXGISwapChainApplicationClass_FinalConstruct(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1462CU)));
    target(self, p0);
}

// RVA 0x14694; ?LogSwapChainCreationEvent@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_LogSwapChainCreationEvent(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14694U)));
    target(self);
}

// RVA 0x1497C; ?InitializeSwapChainWindowState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainWindowState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1497CU)));
    target(self);
}

// RVA 0x14AF4; ?RegisterSwapChainInGlobalModule@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_RegisterSwapChainInGlobalModule(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14AF4U)));
    target(self);
}

// RVA 0x14B40; ?InitializeSwapChainBuffers@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainBuffers(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14B40U)));
    target(self, p0);
}

// RVA 0x14C60; ?CreateBuffers@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBIPEBQEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_CreateBuffers(void* self, void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14C60U)));
    target(self, p0, p1, p2);
}

// RVA 0x15C28; ?CreateProxiesAndActivateFlip@CDXGISwapChain@@IEAAXPEBI_N1@Z; PDB internal.
inline void CDXGISwapChain_CreateProxiesAndActivateFlip(void* self, const void* p0, bool p1, bool p2) {
    using Fn = void (*)(void*, const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15C28U)));
    target(self, p0, p1, p2);
}

// RVA 0x15F3C; ?InitializeSwapChainCompositionState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainCompositionState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15F3CU)));
    target(self);
}

// RVA 0x15F90; ?InitializeSwapChainState@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainState(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15F90U)));
    target(self, p0);
}

// RVA 0x167D4; ?AcquireBufferDecode@CDXGISwapChain@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireBufferDecode(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x167D4U)));
    return target(self, p0);
}

// RVA 0x16868; ?NonDirectFlipHybridBlit@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__NonDirectFlipHybridBlit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16868U)));
    return target(self);
}

// RVA 0x16A64; ?GetCASOTelemetry@CDXGISwapChain@@QEBAXPEAW4HYBRID_DFLIP_MODE@@PEAHPEAIPEAW4CASO_FALLBACK_REASON@@@Z; PDB internal.
inline void CDXGISwapChain_GetCASOTelemetry(const void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16A64U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x16AF0; ?IsVariableRefreshRateOverrideEligible@CDXGISwapChain@@IEAA_NI@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsVariableRefreshRateOverrideEligible(void* self, std::uint32_t p0) {
    using Fn = bool (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16AF0U)));
    return target(self, p0);
}

// RVA 0x16B20; ?IsOutputVariableRefreshRate@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsOutputVariableRefreshRate(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16B20U)));
    return target(self);
}

// RVA 0x16B50; ?Set@AutoHRGN@@QEAAAEAV1@PEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline void* AutoHRGN_Set(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16B50U)));
    return target(self, p0);
}

// RVA 0x16C10; ?AcquireBufferNormal@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_AcquireBufferNormal(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16C10U)));
    target(self);
}

// RVA 0x16D00; ?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireBuffer(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16D00U)));
    return target(self, p0, p1);
}

// RVA 0x16ED0; ?UseProxyFlip@CDXGISwapChain@@AEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseProxyFlip(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16ED0U)));
    return target(self);
}

// RVA 0x17030; ?FlipPresentToDWM@CDXGISwapChain@@IEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IIAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_FlipPresentToDWM(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, const void* p5, const void* p6, const void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17030U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x185A0; ?ComposePartialPresentation@CDXGISwapChain@@QEAAJAEAU_D3DKMT_DIRTYREGIONS@@KAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ComposePartialPresentation(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, const void* p4, const void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x185A0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x19124; ?FlipPresentCore@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__FlipPresentCore(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19124U)));
    return target(self);
}

// RVA 0x19810; ?IsMaximizedWindowedFullscreenEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedFullscreenEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19810U)));
    return target(self);
}

// RVA 0x198B0; ?MaximizedWindowedModeFullscreenEnabled@@YA_NAEBUSAdapterDesc@@PEAVCDXGIFactory@@PEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline bool global_MaximizedWindowedModeFullscreenEnabled(const void* p0, void* p1, const void* p2) {
    using Fn = bool (*)(const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x198B0U)));
    return target(p0, p1, p2);
}

// RVA 0x19B60; ?IsWindowedInternal@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsWindowedInternal(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19B60U)));
    return target(self);
}

// RVA 0x19C08; ?AutomaticUnsychronizedFlips@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_AutomaticUnsychronizedFlips(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19C08U)));
    return target(self);
}

// RVA 0x19CE0; ?RotateBackBufferIdentities@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_RotateBackBufferIdentities(void* self, const void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19CE0U)));
    return target(self, p0, p1);
}

// RVA 0x1A040; ?RotateBackBufferIdentities@?$CRotateBackBufferIdentities@UCDXGISwapChainWrapper@@@@QEAAJ_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper__RotateBackBufferIdentities(void* self, bool p0) {
    using Fn = std::int32_t (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A040U)));
    return target(self, p0);
}

// RVA 0x1A80C; ?IsWaitForQueuedPresentPending@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsWaitForQueuedPresentPending(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A80CU)));
    return target(self);
}

// RVA 0x1A910; ?UseProxyFlipCore@CDXGISwapChain@@AEBA_NPEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseProxyFlipCore(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A910U)));
    return target(self, p0);
}

// RVA 0x1AA3C; ?AcquireNextIndirectBuffer@CDXGISwapChain@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireNextIndirectBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA3CU)));
    return target(self);
}

// RVA 0x1AB68; ?ApplicationPresentationModeImpl@CDXGIFactory@@QEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ApplicationPresentationModeImpl(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AB68U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1ACA0; ?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_AcquireNextFrame(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ACA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1B400; ?ConvertNTStatusToHResult@CDXGIOutputDuplication@@AEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_ConvertNTStatusToHResult(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B400U)));
    return target(self, p0);
}

// RVA 0x1B4D0; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____bec54200b2aceff7(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B4D0U)));
    return target(p0);
}

// RVA 0x1B51C; ?CheckMonitorPowerAndVidPnOwnership@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMonitorPowerAndVidPnOwnership(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B51CU)));
    return target(self);
}

// RVA 0x1B608; ?CheckExclusiveOwnership@CDXGIOutput@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckExclusiveOwnership(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B608U)));
    return target(self);
}

// RVA 0x1B69C; ?IsRemoteXddmOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsRemoteXddmOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B69CU)));
    return target(self);
}

// RVA 0x1B6BC; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0MABOAAAM@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____23f350a7f6a67631(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B6BCU)));
    return target(p0);
}

// RVA 0x1B708; ?GetMultiplaneOverlayCapsInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@PEAHPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetMultiplaneOverlayCapsInternal(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B708U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1B9D0; ?GetAdapterHandle@CDXGIOutput@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIOutput_GetAdapterHandle(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    return target(self);
}

// RVA 0x1B9F0; ?DriverSupportsKernelOverlayCaps@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_DriverSupportsKernelOverlayCaps(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9F0U)));
    return target(self);
}

// RVA 0x1BAA8; ?IsMPOAllowed@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsMPOAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA8U)));
    return target(self);
}

// RVA 0x1BC30; ?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentBuffer(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1C158; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_Valid_-2147024809__f3d0f0ae2e8998b0(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C158U)));
    return target(p0);
}

// RVA 0x1C1BC; ?SendStatusTelemetry@CDXGISwapChain@@IEBAX_N@Z; PDB internal.
inline void CDXGISwapChain_SendStatusTelemetry(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C1BCU)));
    target(self, p0);
}

// RVA 0x1C2B0; ?HRESULTFromNTSTATUS@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HRESULTFromNTSTATUS(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C2B0U)));
    return target(p0);
}

// RVA 0x1C368; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAD@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____e0249b7eca335f95(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C368U)));
    return target(p0);
}

// RVA 0x1C3A0; ?IsIndirectOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsIndirectOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C3A0U)));
    return target(self);
}

// RVA 0x1C590; ?IncrementPresentCount@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_IncrementPresentCount(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C590U)));
    target(self);
}

// RVA 0x1C910; ?PresentImplCore@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@AEAUPresentResultActions@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentImplCore(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C910U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x1FD70; ?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FD70U)));
    return target(self, p0);
}

// RVA 0x202A0; ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z; PDB internal.
inline void CModule_RecordJournalImpl(void* self, std::uint32_t p0, const void* p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202A0U)));
    target(self, p0, p1, p2);
}

// RVA 0x20480; ?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20480U)));
    return target(self, p0);
}

// RVA 0x207A0; ?NTStatusToHResult@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_NTStatusToHResult(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207A0U)));
    return target(p0);
}

// RVA 0x20B00; ?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetLastPresentCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20B00U)));
    return target(self, p0);
}

// RVA 0x20DF0; ?IsDesktopAccessible@CDXGIAdapter@@QEBAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_IsDesktopAccessible(const void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DF0U)));
    return target(self, p0);
}

// RVA 0x20E60; ?ValidatePresent@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@PEAUIDXGIResource@@AEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ValidatePresent(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, const void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20E60U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x21AC0; ?FillModeDescFromDesktopWithKernel@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktopWithKernel(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21AC0U)));
    target(self, p0, p1);
}

// RVA 0x21D10; ?FillInDesc@SAdapterDesc@@AEAAXAEBU_DISPLAYCONFIG_GET_DISPLAY_INFO@@AEBU_D3DKMT_ADAPTERINFO@@P6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@Z@Z; PDB internal.
inline void SAdapterDesc_FillInDesc(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21D10U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x23F20; ?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckPresentDurationSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23F20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x24298; ?GetAdapterAndSourceInfo@@YAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAdapterAndSourceInfo(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24298U)));
    return target(p0);
}

// RVA 0x24550; ?ReparentOutputs@@YAXPEAUSAdapterDesc@@0@Z; PDB internal.
inline void global_ReparentOutputs(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24550U)));
    target(p0, p1);
}

// RVA 0x24AB0; ?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetTargetRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24AB0U)));
    return target(self, p0);
}

// RVA 0x24BC0; ?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDestSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24BC0U)));
    return target(self, p0, p1);
}

// RVA 0x24CF0; ?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetSourceRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24CF0U)));
    return target(self, p0);
}

// RVA 0x24E20; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_NoOp__class_NoOp___bddf6ed4ca9408fd(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24E20U)));
    return target(p0);
}

// RVA 0x24E3C; ?IsRectInSize@@YA_NPEBUtagRECT@@II@Z; PDB internal.
[[nodiscard]] inline bool global_IsRectInSize(const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = bool (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24E3CU)));
    return target(p0, p1, p2);
}

// RVA 0x25280; ?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetTargetRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25280U)));
    return target(self, p0);
}

// RVA 0x253C0; ?SetDestSize@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetDestSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x253C0U)));
    return target(self, p0, p1);
}

// RVA 0x25F40; ?EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputs2(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25F40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x26120; ?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26120U)));
    return target(self, p0, p1, p2);
}

// RVA 0x26140; ?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26140U)));
    return target(self, p0, p1);
}

// RVA 0x26170; ?CreateSwapChainImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainImpl(void* self, void* p0, void* p1, bool p2, void* p3, void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, bool, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26170U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x26524; ?CreateSwapChainValidate@CDXGIFactory@@IEAAXPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@_NPEAPEAX@Z; PDB internal.
inline void CDXGIFactory_CreateSwapChainValidate(void* self, void* p0, void* p1, void* p2, bool p3, void* p4) {
    using Fn = void (*)(void*, void*, void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26524U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x26CF0; ?New@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@SAPEAV1@PEAVCDXGISwapChain@@PEAVCDXGIFactory@@P6AX10@Z@Z; PDB internal.
[[nodiscard]] inline void* CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__New(void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26CF0U)));
    return target(p0, p1, p2);
}

// RVA 0x26D70; ?InsertSwapChain@CDXGIFactory@@QEAAXPEAVCDXGISwapChain@@@Z; PDB internal.
inline void CDXGIFactory_InsertSwapChain(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26D70U)));
    target(self, p0);
}

// RVA 0x26E0C; ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain5@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain5__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26E0CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x27074; ?CreateInstance@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27074U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x27230; ?CreateSwapChainForHwndImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwndImpl(void* self, void* p0, void* p1, bool p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27230U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x27514; ?IsDriverUpdateInProgress@CDXGIBaseAdapter@@QEAAJAEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_IsDriverUpdateInProgress(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27514U)));
    return target(self, p0);
}

// RVA 0x275A0; ?RecordHRESULTAlwaysLongWideMessage@@YAJJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RecordHRESULTAlwaysLongWideMessage(std::int32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x275A0U)));
    return target(p0, p1);
}

// RVA 0x27680; ?CreateInstance@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27680U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x278D0; ?_InternalQueryInterface@CDXGISwapChainApplicationClass@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainApplicationClass__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x278D0U)));
    return target(self, p0, p1);
}

// RVA 0x28310; ?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwnd(void* self, void* p0, void* p1, const void* p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28310U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x284A4; ?ValidateSwapChainSource@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUSWAP_CHAIN_CREATION_SOURCE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ValidateSwapChainSource(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x284A4U)));
    return target(self, p0, p1);
}

// RVA 0x2863C; ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2863CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x298A0; ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChain(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x298A0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x29AA0; ?CreateSwapChainDWMImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWMImpl(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29AA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x29BE0; ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChain_2(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29BE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x29F80; ?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateDecodeSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29F80U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x2A158; ?LogCreateSwapChainForCompositionEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCompositionEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A158U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2A1A0; ?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDDA(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A1A0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2A310; ?LogCreateSwapChainDDAEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChainDWM1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainDDAEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A310U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2A600; ?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingMode(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A600U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2A714; ?FindClosestMatchingModeDwm@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeDwm(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A714U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2A834; ?FindClosestMatchingModeImpl@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeImpl(void* self, const void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A834U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2B1C0; ?GetDesc1@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B1C0U)));
    return target(self, p0);
}

// RVA 0x2B35C; ?GetDescImplFromGDI@CDXGIOutput@@AEAAXAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
inline void CDXGIOutput_GetDescImplFromGDI(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B35CU)));
    target(self, p0, p1);
}

// RVA 0x2B520; ?ApplyCompatResolutionQuirking@@YAXPEAI0@Z; PE export.
inline void global_ApplyCompatResolutionQuirking(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B520U)));
    target(p0, p1);
}

// RVA 0x2B95C; ?FillModeDescFromDesktop@CDXGIOutput@@QEAAXAEAVCDXGIModeDesc@@K@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktop(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B95CU)));
    target(self, p0, p1);
}

// RVA 0x2BA70; ?ValidModeDesc@@YA_NPEAUDXGI_MODE_DESC1@@PEAUIDXGIDeviceInternal3@@PEBDPEAUIDXGIFactory@@@Z; PDB internal.
[[nodiscard]] inline bool global_ValidModeDesc(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = bool (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BA70U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x2C494; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2005270524____c4dcc31ed7003331(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C494U)));
    return target(p0);
}

// RVA 0x2C4C8; ?IsBlockedOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsBlockedOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C4C8U)));
    return target(self);
}

// RVA 0x2C4EC; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADDD@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADEB@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____7a9e1fbf806af1ac(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C4ECU)));
    return target(p0);
}

// RVA 0x2D6A0; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADEC@@@V?$Valid@$0MABOADDJ@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____43979bc0129c1658(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D6A0U)));
    return target(p0);
}

// RVA 0x2D7E0; ?ReleaseOwnership@CDXGIOutput@@UEAAXXZ; PDB internal.
inline void CDXGIOutput_ReleaseOwnership(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D7E0U)));
    target(self);
}

// RVA 0x2D7F0; ?ReleaseOwnershipImpl@CDXGIOutput@@QEAAX_N@Z; PDB internal.
inline void CDXGIOutput_ReleaseOwnershipImpl(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D7F0U)));
    target(self, p0);
}

// RVA 0x2DDE8; ?FillModeDescFromRemoteDesktop@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromRemoteDesktop(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DDE8U)));
    target(self, p0, p1);
}

// RVA 0x2DEB0; ?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutput1(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DEB0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2DEE0; ?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DEE0U)));
    return target(self, p0, p1);
}

// RVA 0x2DF1C; ?DuplicateOutputInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@_NPEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutputInternal(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, bool p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DF1CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x2E1A8; ?Initialize@CDXGIOutputDuplication@@QEAAJPEAUIUnknown@@PEAVCDXGIBaseAdapter@@PEAVCDXGIOutput@@AEBUDXGI_OUTDUPL_DESC@@IPEBW4DXGI_FORMAT@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_Initialize(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, const void* p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E1A8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x2E8F0; ?GetDesc@CDXGIBaseAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E8F0U)));
    return target(self, p0);
}

// RVA 0x2EA38; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@V?$Valid@$0MABOADED@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____c12d58ec801f6efd(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EA38U)));
    return target(p0);
}

// RVA 0x2EBF4; ?CreateInstance@?$CComObject@VCDXGIOutputDuplication@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutputDuplication__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EBF4U)));
    return target(p0);
}

// RVA 0x2EE40; ?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIAdapter__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EE40U)));
    return target(self, p0, p1);
}

// RVA 0x2F188; ?InitEffects@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F188U)));
    target(self);
}

// RVA 0x2FFBC; ?ScenarioResizeBuffers@CDXGISwapChain@@IEAAJIPEBIPEBQEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioResizeBuffers(void* self, std::uint32_t p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FFBCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3016C; ?UnbindFromDwm@CDXGISwapChain@@QEAAX_N@Z; PDB internal.
inline void CDXGISwapChain_UnbindFromDwm(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3016CU)));
    target(self, p0);
}

// RVA 0x3045C; ?ScenarioEnterOrLeaveFullscreen@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioEnterOrLeaveFullscreen(void* self, void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3045CU)));
    return target(self, p0, p1);
}

// RVA 0x30C24; ?IsMaximizedWindowedUpgradesEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedUpgradesEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30C24U)));
    return target(self);
}

// RVA 0x30C80; ??$IsFlipModel@$00@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFlipModel_1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30C80U)));
    return target(self);
}

// RVA 0x30CA8; ?ScenarioResizeTarget@CDXGISwapChain@@IEAAJPEBUDXGI_MODE_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30CA8U)));
    return target(self, p0);
}

// RVA 0x312CC; ?ResizeWindow@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@J@Z; PDB internal.
inline void CDXGISwapChain_ResizeWindow(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x312CCU)));
    target(self, p0, p1);
}

// RVA 0x31550; ?PrepWin32AndReturnAddRefedOutput@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_NPEAPEAV3@@Z; PDB internal.
inline void CPrepWin32Sentinel_PrepWin32AndReturnAddRefedOutput(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, std::uint32_t p4, bool p5, void* p6) {
    using Fn = void (*)(void*, void*, const void*, void*, std::uint32_t, std::uint32_t, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31550U)));
    target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x31A44; ?CreateFullscreenObjects@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateFullscreenObjects(void* self, void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, const void* p4) {
    using Fn = void (*)(void*, void*, const void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31A44U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x32154; ?DestroyFocusProxyWindow@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyFocusProxyWindow(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32154U)));
    target(self);
}

// RVA 0x32318; ??4?$CComPtrEx@VCDXGIOutput@@@@QEAAPEAVCDXGIOutput@@PEAV1@@Z; PDB internal.
[[nodiscard]] inline void* CComPtrEx_class_CDXGIOutput__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32318U)));
    return target(self, p0);
}

// RVA 0x32370; ?MakeWindowAssociation@CDXGISwapChain@@QEAAXI@Z; PDB internal.
inline void CDXGISwapChain_MakeWindowAssociation(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32370U)));
    target(self, p0);
}

// RVA 0x32464; ?UpdatePrintScreenHandling@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_UpdatePrintScreenHandling(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32464U)));
    target(self);
}

// RVA 0x32588; ?RecreateWindowedBuffers@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_RecreateWindowedBuffers(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32588U)));
    target(self);
}

// RVA 0x32A24; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2005270523____aef8cb7b301dfbda(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32A24U)));
    return target(p0);
}

// RVA 0x32A58; ?DestroyPrimarySurface@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyPrimarySurface(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32A58U)));
    target(self);
}

// RVA 0x32AAC; ?DestroyOwnedBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_DestroyOwnedBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32AACU)));
    target(p0);
}

// RVA 0x32B10; ?IntermediateProxyFlipBlit@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAXXZ; PDB internal.
inline void CFlipPresentToDWM_struct_CDXGISwapChainWrapper__IntermediateProxyFlipBlit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32B10U)));
    target(self);
}

// RVA 0x32B98; ?Blt@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1K@Z; PDB internal.
inline void CDXGISwapChainWrapper_Blt(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32B98U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x32CC8; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147467263____57990cea927f39d4(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32CC8U)));
    return target(p0);
}

// RVA 0x32D14; ?BuildBackBufferPrimaryDescs@CDXGISwapChain@@KAXPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBUDXGI_MODE_DESC1@@IAEAVCDDI_PRIMARY_DESC@@3@Z; PDB internal.
inline void CDXGISwapChain_BuildBackBufferPrimaryDescs(void* p0, void* p1, const void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = void (*)(void*, void*, const void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32D14U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x33190; ?InitCrossAdapterFence@CDXGISwapChain@@AEAAJAEAUCrossAdapterFence@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_InitCrossAdapterFence(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33190U)));
    return target(self, p0);
}

// RVA 0x3329C; ?GetCrossAdapterFenceFlags@CDXGISwapChain@@AEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetCrossAdapterFenceFlags(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3329CU)));
    return target(self);
}

// RVA 0x33318; ?CreateDriverCompatiblePrimary@CDXGISwapChain@@IEAAPEAUIDXGIResource@@PEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@PEBI@Z; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_CreateDriverCompatiblePrimary(void* self, void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, const void* p6) {
    using Fn = void* (*)(void*, void*, const void*, std::uint32_t, std::uint32_t, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33318U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x338B0; ??$IsSequential@$0A@@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsSequential_0(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x338B0U)));
    return target(self);
}

// RVA 0x338D4; ?CreateAdditionalBackBuffer@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateAdditionalBackBuffer(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x338D4U)));
    target(self, p0);
}

// RVA 0x33A58; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IHKAAAE@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____51483292643d85a4(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33A58U)));
    return target(p0);
}

// RVA 0x33AB4; ?CreateSurfaceInternalExtended@CDXGISwapChain@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@_N6@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateSurfaceInternalExtended(void* self, void* p0, void* p1, const void* p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7, const void* p8, void* p9, bool p10, bool p11) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33AB4U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11);
}

// RVA 0x33D34; ?PreferPhysicallyContiguous@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_PreferPhysicallyContiguous(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33D34U)));
    return target(self);
}

// RVA 0x33DAC; ?SetPrimarySurfacePrivateData@@YAXPEAUIDXGIResource@@IAEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
inline void global_SetPrimarySurfacePrivateData(void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33DACU)));
    target(p0, p1, p2);
}

// RVA 0x33E14; ?reset@?$unique_usecntptr@UIDXGIFenceInternal@@@@QEAAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIFenceInternal__reset(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33E14U)));
    target(self, p0);
}

// RVA 0x33E54; ??R?$unique_usecntptr_deleter@UIDXGIFenceInternal@@@@QEBAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_IDXGIFenceInternal__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33E54U)));
    target(self, p0);
}

// RVA 0x33EB8; ?AddUse@?$unique_usecntptr@UIDXGIFenceInternal@@@@AEAAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIFenceInternal__AddUse(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33EB8U)));
    target(self, p0);
}

// RVA 0x33EB8; ?AddUse@?$unique_usecntptr@UIDXGIResource@@@@AEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIResource__AddUse(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33EB8U)));
    target(self, p0);
}

// RVA 0x33F1C; ?SwapChainProxyIndexToPresent@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__SwapChainProxyIndexToPresent(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33F1CU)));
    return target(self);
}

// RVA 0x33FE4; ?CreateWindowedProxy@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateWindowedProxy(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33FE4U)));
    target(self, p0);
}

// RVA 0x34434; ?SetDecodeBuffer@CDXGISwapChain@@IEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CDXGISwapChain_SetDecodeBuffer(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34434U)));
    target(self, p0);
}

// RVA 0x34540; ?CreateWindowedProxyWorker@CDXGISwapChain@@IEAAXPEBIIAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void CDXGISwapChain_CreateWindowedProxyWorker(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34540U)));
    target(self, p0, p1, p2);
}

// RVA 0x34754; ?CreateProxyFlipHelper@CDXGISwapChain@@AEAAJPEBUDXGI_SURFACE_DESC@@IIIIIPEAXPEBIPEAPEAUIDXGIResource@@_N4@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateProxyFlipHelper(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, void* p6, const void* p7, void* p8, bool p9, bool p10) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34754U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0x34CC0; ?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetMatrixTransform(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34CC0U)));
    return target(self, p0);
}

// RVA 0x352F0; ?IsIndirectDisplay@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsIndirectDisplay(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x352F0U)));
    return target(self);
}

// RVA 0x35340; ?IsYUVSwapChain@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsYUVSwapChain(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35340U)));
    return target(self);
}

// RVA 0x3538C; ?isfinitematrix@@YA_NAEBUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline bool global_isfinitematrix(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3538CU)));
    return target(p0);
}

// RVA 0x35440; ?SetPrimaryDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXPEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
inline void ProxyFlipInfo_SetPrimaryDesc(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35440U)));
    target(self, p0);
}

// RVA 0x354A4; ?SetBufferDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void ProxyFlipInfo_SetBufferDesc(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x354A4U)));
    target(self, p0);
}

// RVA 0x35500; ?WaitForVBlank@CDXGIOutput@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForVBlank(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35500U)));
    return target(self);
}

// RVA 0x35650; ?Present1@?QIDXGISwapChain5@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IDXGISwapChain5__Present1(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35650U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35810; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_5eab73bbf04586ca(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35810U)));
    return target(self);
}

// RVA 0x3598C; ?GetOutputWindowForBind@CDXGISwapChain@@QEBAPEAUHWND__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetOutputWindowForBind(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3598CU)));
    return target(self);
}

// RVA 0x359D0; ?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentDWM(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, std::uint32_t p4, const void* p5, void* p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, std::uint32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x359D0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x35DD0; ?Present@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_Present(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35DD0U)));
    return target(self, p0, p1);
}

// RVA 0x36264; ?PresentImpl@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentImpl(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36264U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x36640; ?IsHwndBinding@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHwndBinding(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36640U)));
    return target(self);
}

// RVA 0x36670; ?Release@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36670U)));
    return target(self);
}

// RVA 0x366D0; ?Release@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x366D0U)));
    return target(self);
}

// RVA 0x368B0; ?UCReleaseUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x368B0U)));
    return target(self);
}

// RVA 0x368B0; ?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x368B0U)));
    return target(self);
}

// RVA 0x368E4; ?Delete@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x368E4U)));
    target(p0);
}

// RVA 0x368E4; ?Delete@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x368E4U)));
    target(p0);
}

// RVA 0x36920; ?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36920U)));
    return target(self, p0, p1);
}

// RVA 0x36A90; ?Unlock@ObjectLock@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAXXZ; PDB internal.
inline void ObjectLock_Unlock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36A90U)));
    target(self);
}

// RVA 0x36AD0; ?AddRef@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36AD0U)));
    return target(self);
}

// RVA 0x36B30; ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InlineIsEqualGUID(const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36B30U)));
    return target(p0, p1);
}

// RVA 0x36BA0; ?ReleaseLock@?$CThreadLock@$0A@@@QEAAXXZ; PDB internal.
inline void CThreadLock_0__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36BA0U)));
    target(self);
}

// RVA 0x36BD0; ?ConvertToKMT@CDXGISwapChain@@SAXPEBUDXGI_MULTIPLANE_OVERLAY_ATTRIBUTES@@PEAU_D3DKMT_MULTIPLANE_OVERLAY_ATTRIBUTES3@@@Z; PDB internal.
inline void CDXGISwapChain_ConvertToKMT(const void* p0, void* p1) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36BD0U)));
    target(p0, p1);
}

// RVA 0x36DD0; ?TakeLock@?$CThreadLock@$0A@@@QEAAXXZ; PDB internal.
inline void CThreadLock_0__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36DD0U)));
    target(self);
}

// RVA 0x36E00; ?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetBuffer(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36E00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x37220; ??$IsSequential@$00@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsSequential_1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37220U)));
    return target(self);
}

// RVA 0x37280; ?CheckFlipRedirected@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_CheckFlipRedirected(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37280U)));
    target(self);
}

// RVA 0x373A0; ?SetSyncRefreshCountWaitTarget@CDXGIOutput@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetSyncRefreshCountWaitTarget(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x373A0U)));
    return target(self, p0);
}

// RVA 0x37480; ?AddRef@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37480U)));
    return target(self);
}

// RVA 0x374D0; ?SetPreviousBackBufferInitialized@CDXGISwapChain@@IEAAXI@Z; PDB internal.
inline void CDXGISwapChain_SetPreviousBackBufferInitialized(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x374D0U)));
    target(self, p0);
}

// RVA 0x37570; ?PrepareWindowedBltCrossAdapterSurface@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PrepareWindowedBltCrossAdapterSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37570U)));
    return target(self);
}

// RVA 0x3785C; ?FlipHybridPrimary@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@IIPEAU_D3DKMT_PRESENT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_FlipHybridPrimary(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3785CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x37C98; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IHKAAAG@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____9fdf827d633f777f(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37C98U)));
    return target(p0);
}

// RVA 0x37D00; ?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMultiplaneOverlaySupport(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37D00U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x381D0; ?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@QEAAJPEAUIDXGIDeviceInternal3@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH22@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMultiplaneOverlaySupportInternal(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x381D0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x38B70; ?ShouldActivateGraphicsPerformanceMonitor@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_ShouldActivateGraphicsPerformanceMonitor(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38B70U)));
    return target(self);
}

// RVA 0x38BB0; ?GetBackBufferImplicitRotationCount@CDXGISwapChain@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetBackBufferImplicitRotationCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38BB0U)));
    return target(self);
}

// RVA 0x38C30; ?ConvertInvalidPresentCountToZero@CDXGISwapChain@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_ConvertInvalidPresentCountToZero(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38C30U)));
    return target(self, p0);
}

// RVA 0x38C5C; ?EvalAvailability@StereoModuleData@@QEAAXXZ; PDB internal.
inline void StereoModuleData_EvalAvailability(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38C5CU)));
    target(self);
}

// RVA 0x38DD8; ?AtlComQIPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* ATL_AtlComQIPtrAssign(void* self, void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38DD8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x38E50; ?CreateDXGIFactoryActualImpl2@@YAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl2(std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38E50U)));
    return target(p0, p1, p2);
}

// RVA 0x38F80; ?CreateDXGIFactoryActualImpl@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38F80U)));
    return target(p0, p1);
}

// RVA 0x39010; ?CreateDXGIFactoryActualImpl1@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl1(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39010U)));
    return target(p0, p1);
}

// RVA 0x390A0; ?CreateDXGIFactoryImpl@@YAJIPEAPEAUIDXGIFactory1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryImpl(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x390A0U)));
    return target(p0, p1);
}

// RVA 0x39214; ?IsEqualObject@?$CComPtrBase@UIUnknown@@@ATL@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CComPtrBase_struct_IUnknown__IsEqualObject(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39214U)));
    return target(self, p0);
}

// RVA 0x392AC; ?LogDXGI2FactoryCreateAttempt@CDXGITelemetryHelper@@QEAAXI@Z; PDB internal.
inline void CDXGITelemetryHelper_LogDXGI2FactoryCreateAttempt(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x392ACU)));
    target(self, p0);
}

// RVA 0x394C8; ?Initialize@CDXGIFactory@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_Initialize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x394C8U)));
    return target(self, p0);
}

// RVA 0x397E4; ?CheckDxgiDebugDll@@YAXXZ; PDB internal.
inline void global_CheckDxgiDebugDll() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x397E4U)));
    target();
}

// RVA 0x39BAC; ?LogSwapChainStatus@CDXGITelemetryHelper@@QEAAXAEBUSwapChainStatus@1@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSwapChainStatus(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39BACU)));
    target(self, p0);
}

// RVA 0x39DC0; ?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetMaximumFrameLatency(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39DC0U)));
    return target(self, p0);
}

// RVA 0x3A02C; ?LogSetFullscreenState@CDXGITelemetryHelper@@QEAAXPEBVCDXGISwapChain@@AEBU_LUID@@_NAEBUSetFullscreenStateTelemetryInfo@@AEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSetFullscreenState(void* self, const void* p0, const void* p1, bool p2, const void* p3, const void* p4, std::int32_t p5) {
    using Fn = void (*)(void*, const void*, const void*, bool, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A02CU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3A1A8; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_8f98036642fdab12(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A1A8U)));
    return target(self);
}

// RVA 0x3A1DC; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_Valid_-2005270494__4fd5ef415ea0248c(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A1DCU)));
    return target(p0);
}

// RVA 0x3A2C8; ?LogDeviceRemovalSupportStatus@CDXGITelemetryHelper@@QEAAX_NJ@Z; PDB internal.
inline void CDXGITelemetryHelper_LogDeviceRemovalSupportStatus(void* self, bool p0, std::int32_t p1) {
    using Fn = void (*)(void*, bool, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A2C8U)));
    target(self, p0, p1);
}

// RVA 0x3A374; ?LogSetMaximumFrameLatency@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@II@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSetMaximumFrameLatency(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A374U)));
    target(self, p0, p1, p2);
}

// RVA 0x3A5B8; ?IsEnabled@?$CTelemetryThrottler@$01@@QEAA_NI@Z; PDB internal.
[[nodiscard]] inline bool CTelemetryThrottler_2__IsEnabled(void* self, std::uint32_t p0) {
    using Fn = bool (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A5B8U)));
    return target(self, p0);
}

// RVA 0x3B180; ?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPresentDuration(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B180U)));
    return target(self, p0);
}

// RVA 0x3B270; ?ApplySwapChainCreationStateFullScreen@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__ApplySwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B270U)));
    return target(self, p0);
}

// RVA 0x3B2DC; ?InitializeSwapChainCreationStateFullScreen@CDXGISwapChain@@QEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_InitializeSwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B2DCU)));
    return target(self, p0);
}

// RVA 0x3B460; ?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetFullscreenState(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B460U)));
    return target(self, p0, p1);
}

// RVA 0x3C820; ?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFullscreenState(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C820U)));
    return target(self, p0, p1);
}

// RVA 0x3CB70; ?BltRegion@CDXGISwapChain@@QEAAXPEAUIDXGIResource@@0PEBUSUBRESOURCE_BLT_MAP@@PEAUHRGN__@@PEBUtagPOINT@@@Z; PDB internal.
inline void CDXGISwapChain_BltRegion(void* self, void* p0, void* p1, const void* p2, void* p3, const void* p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CB70U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x3CEC0; ?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIAdapter__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CEC0U)));
    return target(self);
}

// RVA 0x3CF40; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_20989e01904ae708(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CF40U)));
    return target(self);
}

// RVA 0x3CF90; ?AddRef@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CF90U)));
    return target(self);
}

// RVA 0x3D000; ?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D000U)));
    return target(self, p0);
}

// RVA 0x3D180; ?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D180U)));
    return target(self, p0);
}

// RVA 0x3D1B0; ?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsMedia(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D1B0U)));
    return target(self, p0);
}

// RVA 0x3D1F0; ?GetFrameStatisticsImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsImpl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D1F0U)));
    return target(self, p0);
}

// RVA 0x3DC90; ?GetLastPresentCount@CDXGISwapChainDWMLegacy@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetLastPresentCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DC90U)));
    return target(self, p0);
}

// RVA 0x3DCE0; ?SwapChainIndexToPresent@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__SwapChainIndexToPresent(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DCE0U)));
    return target(self);
}

// RVA 0x3DD20; ?GetFrameStatisticsDWM@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DD20U)));
    return target(self, p0);
}

// RVA 0x3DD40; ?Combine@AutoHRGN@@QEAAHPEAUHRGN__@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t AutoHRGN_Combine(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DD40U)));
    return target(self, p0, p1);
}

// RVA 0x3DDA0; ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DDA0U)));
    target(self);
}

// RVA 0x3DDD0; ?TransitionBackBuffer0ForProtection@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_TransitionBackBuffer0ForProtection(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DDD0U)));
    return target(self);
}

// RVA 0x3E000; ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z; PDB internal.
inline void lambda_1ad7ecfab602a777ecf020873216a663___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E000U)));
    target(p0);
}

// RVA 0x3E030; ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z; PDB internal.
inline void lambda_152aa9d2a3a0648fa2fa7fcef514b376___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E030U)));
    target(p0);
}

// RVA 0x3E180; ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_d51448ba32f8ef42e59400edd4566183___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E180U)));
    target(p0, p1, p2);
}

// RVA 0x415B0; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x415B0U)));
    return target();
}

// RVA 0x41B90; ?ReleaseLock@CLockedFactoryChild@@UEAAXXZ; PDB internal.
inline void CLockedFactoryChild_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41B90U)));
    target(self);
}

// RVA 0x41BB0; ?GetDeviceFlipExSemaphoreHandle@CDXGISwapChain@@QEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetDeviceFlipExSemaphoreHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41BB0U)));
    return target(self);
}

// RVA 0x41C08; ?UseHybridCrossAdapterDirectFlip@CDXGISwapChain@@AEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseHybridCrossAdapterDirectFlip(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41C08U)));
    return target(self);
}

// RVA 0x41D00; ?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_IsWARP(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D00U)));
    return target(self);
}

// RVA 0x41D28; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IHKAAAG@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAK@@@VNoOp@@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____8210ae43c60d65d9(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D28U)));
    return target(p0);
}

// RVA 0x41D80; ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D80U)));
    target(self);
}

// RVA 0x41D80; ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIOutput__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D80U)));
    target(self);
}

// RVA 0x42FF0; ?PresentDWM@CDXGISwapChainDWMLegacy@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_PresentDWM(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, std::uint32_t p4, const void* p5, void* p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, std::uint32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42FF0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x43070; ?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43070U)));
    return target(self, p0);
}

// RVA 0x45420; ?TakeLock@CLockedFactoryChild@@UEAAXXZ; PDB internal.
inline void CLockedFactoryChild_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45420U)));
    target(self);
}

// RVA 0x45440; ?GetBackBufferImplicitRotationCount@CDXGISwapChainDWMLegacy@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChainDWMLegacy_GetBackBufferImplicitRotationCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45440U)));
    return target(self);
}

// RVA 0x45A40; ?FinalRelease@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45A40U)));
    target(self);
}

// RVA 0x46218; ?CheckPowerState@CDXGIOutput@@QEAAJPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckPowerState(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46218U)));
    return target(self, p0);
}

// RVA 0x46310; ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46310U)));
    return target(self, p0);
}

// RVA 0x46930; ?SynchronizeCurrentDisplayProperties@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_SynchronizeCurrentDisplayProperties(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46930U)));
    target(self);
}

// RVA 0x46B80; ?CreateInstance@?$CUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46B80U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x46D20; ?CreateInstance@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46D20U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x46E4C; ?_InternalQueryInterface@CD3D12Resource@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46E4CU)));
    return target(self, p0, p1);
}

// RVA 0x47080; ?GetCurrentResourceAndCommandQueue@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX01@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetCurrentResourceAndCommandQueue(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47080U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x47214; ?GetAdapterDescByLuid@CDXGIFactory@@QEBAPEBUSAdapterDesc@@AEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline const void* CDXGIFactory_GetAdapterDescByLuid(const void* self, const void* p0) {
    using Fn = const void* (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47214U)));
    return target(self, p0);
}

// RVA 0x472D0; ?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIFactory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x472D0U)));
    return target(self, p0, p1);
}

// RVA 0x4B768; ?FinalRelease@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B768U)));
    target(self);
}

// RVA 0x4BB70; ?SetDWORDWatch@CRegistryWatcher@@QEAAJPEAUHKEY__@@PEBD1_NP6AX2KPEAX@Z3@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRegistryWatcher_SetDWORDWatch(void* self, void* p0, const void* p1, const void* p2, bool p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB70U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4BC50; ?Cleanup@CRegistryWatcher@@AEAAXXZ; PDB internal.
inline void CRegistryWatcher_Cleanup(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BC50U)));
    target(self);
}

// RVA 0x4BCD8; ?PrepareInfoForTelemetry@EnumAdapterByGpuPreferenceInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t EnumAdapterByGpuPreferenceInfo_PrepareInfoForTelemetry(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BCD8U)));
    return target(self);
}

// RVA 0x4BE30; ?ProxyFlipBufferIndex@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ProxyFlipBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BE30U)));
    return target(self);
}

// RVA 0x4BE9C; ?TransformDirtyRegions@CDXGISwapChain@@QEAAXAEAU_D3DKMT_DIRTYREGIONS@@PEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_TransformDirtyRegions(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BE9CU)));
    target(self, p0, p1);
}

// RVA 0x4C050; ?IsWindowTransparent@@YAHPEAUHWND__@@PEAUtagWINDOWINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWindowTransparent(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C050U)));
    return target(p0, p1);
}

// RVA 0x4C148; ?IsWindowCloaked@@YAHPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWindowCloaked(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C148U)));
    return target(p0);
}

// RVA 0x4C194; ?ProxyBuffer@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAPEAUIDXGIResource@@XZ; PDB internal.
[[nodiscard]] inline void* CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ProxyBuffer(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C194U)));
    return target(self);
}

// RVA 0x4C270; ?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetCurrentBackBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C270U)));
    return target(self);
}

// RVA 0x4C2E8; ?IsMaximizedWindowedSwapEffectTransitionEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedSwapEffectTransitionEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2E8U)));
    return target(self);
}

// RVA 0x4C324; ?MaximizedWindowedSwapEffectTransitionEnabled@@YA_NAEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_MaximizedWindowedSwapEffectTransitionEnabled(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C324U)));
    return target(p0);
}

// RVA 0x4C354; ?MaximizedWindowedSwapEffectTransition@CModule@@QEBA_NAEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool CModule_MaximizedWindowedSwapEffectTransition(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C354U)));
    return target(self, p0);
}

// RVA 0x4C438; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAACH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_7ec2360c680c72fd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C438U)));
    return target(self);
}

// RVA 0x4C480; ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C480U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C55C; ?Retrieve@CPrivateData@@QEBAXPEAX@Z; PDB internal.
inline void CPrivateData_Retrieve(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C55CU)));
    target(self, p0);
}

// RVA 0x4C5C0; ?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z; PDB internal.
inline void CDXGIBaseAdapter_SetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C5C0U)));
    target(self, p0);
}

// RVA 0x4C6A0; ?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetFrameLatencyWaitableObject(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C6A0U)));
    return target(self);
}

// RVA 0x4C8B0; ?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIFactory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C8B0U)));
    return target(self);
}

// RVA 0x4C930; ?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z; PDB internal.
inline void CDXGIBaseAdapter_GetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C930U)));
    target(self, p0);
}

// RVA 0x4C9A0; ?UseHybridCrossAdapterScanOut@CDXGISwapChainWrapper@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChainWrapper_UseHybridCrossAdapterScanOut(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C9A0U)));
    return target(self);
}

// RVA 0x4C9CC; ??4?$CComPtr@UIDXGIResourceInternal@@@ATL@@QEAAPEAUIDXGIResourceInternal@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CComPtr_struct_IDXGIResourceInternal__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C9CCU)));
    return target(self, p0);
}

// RVA 0x4CA00; ?_GetEntries@CDXGISwapChain@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGISwapChain__GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CA00U)));
    return target();
}

// RVA 0x4CA10; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0IABOAAAA@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____1533040e122aba39(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CA10U)));
    return target(p0);
}

// RVA 0x4CA60; ?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CA60U)));
    return target(self);
}

// RVA 0x4CAD8; ?GetFullscreenStateNonInvasive@CDXGISwapChain@@QEAAXPEAH@Z; PDB internal.
inline void CDXGISwapChain_GetFullscreenStateNonInvasive(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CAD8U)));
    target(self, p0);
}

// RVA 0x4CB10; ?ReleaseLock@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CB10U)));
    target(self);
}

// RVA 0x4CB30; ?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CB30U)));
    return target(self);
}

// RVA 0x4CB60; ?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CB60U)));
    return target(self);
}

// RVA 0x4CB84; ?NumOutputs@CDXGIAdapter@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIAdapter_NumOutputs(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CB84U)));
    return target(self, p0);
}

// RVA 0x4D160; ?ETWWrite@CDXGIAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIAdapter_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D160U)));
    target(self);
}

// RVA 0x4D37C; ?IsProcessDWM@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsProcessDWM() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D37CU)));
    return target();
}

// RVA 0x4E0C0; ?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIAdapter__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E0C0U)));
    return target(self);
}

// RVA 0x4E0C0; ?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIFactory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E0C0U)));
    return target(self);
}

// RVA 0x4E0C0; ?AddRef@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIHMDEmulatedOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E0C0U)));
    return target(self);
}

// RVA 0x4E0C0; ?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGILightweightDevice__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E0C0U)));
    return target(self);
}

// RVA 0x4E0C0; ?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E0C0U)));
    return target(self);
}

// RVA 0x4E0C0; ?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutputDuplication__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E0C0U)));
    return target(self);
}

// RVA 0x4E0D8; ?IsDWMPlane@CDXGISwapChain@@AEBA_NI@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsDWMPlane(const void* self, std::uint32_t p0) {
    using Fn = bool (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E0D8U)));
    return target(self, p0);
}

// RVA 0x4E110; ?TakeLock@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E110U)));
    target(self);
}

// RVA 0x4E130; ?CheckInterfaceSupport@CDXGIAdapter@@UEAAJAEBU_GUID@@PEAT_LARGE_INTEGER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_CheckInterfaceSupport(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E130U)));
    return target(self, p0, p1);
}

// RVA 0x4E7A4; ??4?$CComPtr@UID3D12Fence@@@ATL@@QEAAPEAUID3D12Fence@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CComPtr_struct_ID3D12Fence__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E7A4U)));
    return target(self, p0);
}

// RVA 0x4EBD8; ?RemoveOutput@CDXGIAdapter@@QEAAXPEAVCDXGIOutput@@@Z; PDB internal.
inline void CDXGIAdapter_RemoveOutput(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EBD8U)));
    target(self, p0);
}

// RVA 0x4EC68; ?FindAppRegKey@@YA_NPEBDPEADPEA_KPEA_N0I@Z; PDB internal.
[[nodiscard]] inline bool global_FindAppRegKey(const void* p0, void* p1, void* p2, void* p3, const void* p4, std::uint32_t p5) {
    using Fn = bool (*)(const void*, void*, void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EC68U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x4F6C0; ?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F6C0U)));
    return target(self, p0, p1);
}

// RVA 0x4F748; ?SetDisplaySurfaceInternal@CDXGIOutput@@QEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetDisplaySurfaceInternal(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F748U)));
    return target(self, p0);
}

// RVA 0x4FA30; ?New@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@SAPEAV1@PEAXPEAVCDXGIOutput@@P6AX10@Z@Z; PDB internal.
[[nodiscard]] inline void* CDXGIIUnknownNotifier_void__class_CDXGIOutput__New(void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FA30U)));
    return target(p0, p1, p2);
}

// RVA 0x4FC20; ?IsCurrent@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsCurrent(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FC20U)));
    return target(self);
}

// RVA 0x4FD10; ?RecordHRESULTAlways@@YAXJPEBD0H@Z; PDB internal.
inline void global_RecordHRESULTAlways(std::int32_t p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(std::int32_t, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD10U)));
    target(p0, p1, p2, p3);
}

// RVA 0x4FD10; ?RecordJournal@@YAXIPEBD_N@Z; PDB internal.
inline void global_RecordJournal(std::uint32_t p0, const void* p1, bool p2) {
    using Fn = void (*)(std::uint32_t, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD10U)));
    target(p0, p1, p2);
}

// RVA 0x4FD20; ?IsLda@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_IsLda(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD20U)));
    return target(self);
}

// RVA 0x4FD60; ?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCurrentCommandQueue(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD60U)));
    return target(self, p0, p1);
}

// RVA 0x4FDF0; ?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetLogicalSurfaceHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FDF0U)));
    return target(self, p0);
}

// RVA 0x4FE9C; ?IsCompositionBinding@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCompositionBinding(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE9CU)));
    return target(self);
}

// RVA 0x4FEE0; ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIOutput__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FEE0U)));
    target(self);
}

// RVA 0x4FF00; ?Lock@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_Lock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FF00U)));
    return target(self);
}

// RVA 0x4FF20; ?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_AcquireResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FF20U)));
    target(self, p0);
}

// RVA 0x4FF60; ?CheckMultiplaneOverlaySupport@CDXGISwapChainDWMLegacy@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckMultiplaneOverlaySupport(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FF60U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4FF94; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_fc736d87955f122b(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FF94U)));
    return target(self);
}

// RVA 0x4FFC8; ?RecordHRESULT@@YAJJPEBD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RecordHRESULT(std::int32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FFC8U)));
    return target(p0, p1);
}

// RVA 0x50050; ?Convert@CHDRConverterDx11@@UEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_Convert(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50050U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x50334; ?Render@CRenderPassQuad@RenderPassDx11@@QEAAJPEAUID3D11DeviceContext1@@PEAUID3D11Resource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_Render(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50334U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x50D34; ?SetupRenderState@CRenderPassQuad@RenderPassDx11@@AEAAJPEAUID3D11DeviceContext1@@IIPEAPEAUID3DDeviceContextState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_SetupRenderState(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50D34U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x51070; ?GetMultiplaneOverlayCaps@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetMultiplaneOverlayCaps(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51070U)));
    return target(self, p0, p1);
}

// RVA 0x512A4; ?SetHudSupported@CDXGIOutput@@QEBAX_N@Z; PDB internal.
inline void CDXGIOutput_SetHudSupported(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x512A4U)));
    target(self, p0);
}

// RVA 0x513FC; ?SetStretchSupported@CDXGIOutput@@QEBAX_N@Z; PDB internal.
inline void CDXGIOutput_SetStretchSupported(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x513FCU)));
    target(self, p0);
}

// RVA 0x51490; ?Unlock@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_Unlock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51490U)));
    return target(self);
}

// RVA 0x514F0; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x514F0U)));
    return target();
}

// RVA 0x51500; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51500U)));
    return target();
}

// RVA 0x51510; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51510U)));
    return target();
}

// RVA 0x515F8; ?attach@UniqueHMODULE@@QEAAXPEAUHINSTANCE__@@@Z; PDB internal.
inline void UniqueHMODULE_attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x515F8U)));
    target(self, p0);
}

// RVA 0x51B40; ?Release@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51B40U)));
    return target(self);
}

// RVA 0x51CA0; ?UCAddUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51CA0U)));
    return target(self);
}

// RVA 0x51CA0; ?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51CA0U)));
    return target(self);
}

// RVA 0x51CA0; ?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51CA0U)));
    return target(self);
}

// RVA 0x51CBC; ?Set@CPrivateData@@IEAAXPEBXII@Z; PDB internal.
inline void CPrivateData_Set(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51CBCU)));
    target(self, p0, p1, p2);
}

// RVA 0x51D4C; ?ProcessVideoMemoryReporting@@YAXP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZIPEAU_D3DKMT_SEGMENTSIZEINFO@@@Z; PDB internal.
inline void global_ProcessVideoMemoryReporting(void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51D4CU)));
    target(p0, p1, p2);
}

// RVA 0x51E2C; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_08951d04ead77747(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51E2CU)));
    return target(self);
}

// RVA 0x51E68; ?IsNonSequenceConsumer@CDXGIIndirectSwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_IsNonSequenceConsumer(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51E68U)));
    return target(self);
}

// RVA 0x51F70; ?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFramePointerShape(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51F70U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52140; ?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFrameMoveRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52140U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52190; ?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFrameDirtyRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52190U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5231C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____ddb42e2198b37b45(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5231CU)));
    return target(p0);
}

// RVA 0x52378; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAD@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_6ea7817d8b94e45e(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52378U)));
    return target(self);
}

// RVA 0x523C8; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____40043acae454ffa0(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x523C8U)));
    return target(p0);
}

// RVA 0x52420; ?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52420U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52700; ?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_3__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52700U)));
    return target(self, p0, p1);
}

// RVA 0x530D0; ?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetResourceParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x530D0U)));
    return target(self, p0, p1);
}

// RVA 0x53110; ?IsModernApp@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsModernApp() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53110U)));
    return target();
}

// RVA 0x531B0; ?CheckPresentDurationSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckPresentDurationSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x531B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x536F8; ?ExecuteObjectMain@CAtlComModule@ATL@@QEAAX_N@Z; PDB internal.
inline void CAtlComModule_ExecuteObjectMain(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x536F8U)));
    target(self, p0);
}

// RVA 0x53780; ?AtlWinModuleTerm@ATL@@YAJPEAU_ATL_WIN_MODULE70@1@PEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_AtlWinModuleTerm(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53780U)));
    return target(self, p0, p1);
}

// RVA 0x53854; ?RemoveAll@?$CSimpleArray@GV?$CSimpleArrayEqualHelper@G@ATL@@@ATL@@QEAAXXZ; PDB internal.
inline void CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short____RemoveAll(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53854U)));
    target(self);
}

// RVA 0x53890; ?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53890U)));
    return target(self, p0);
}

// RVA 0x53DB0; ??$EqualDMF@$01@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_2(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DB0U)));
    return target(p0, p1);
}

// RVA 0x53DD0; ?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForVBlankOrObjects(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DD0U)));
    return target(self, p0, p1);
}

// RVA 0x53E90; ?CheckHardwareCompositionSupport@CDXGIOutput@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckHardwareCompositionSupport(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E90U)));
    return target(self, p0);
}

// RVA 0x54060; ?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetGlobalMetaData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54060U)));
    return target(self, p0, p1);
}

// RVA 0x54540; ?Convert@CHDRConverterDx12@@UEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_Convert(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54540U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x54790; ?Render@CRenderPassQuad@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@PEAUID3D12Resource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_Render_2(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54790U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x54CB4; ?EnsureRenderResourceForNode@CRenderPassQuad@RenderPassDx12@@AEAAJPEAUID3D12CommandQueue@@PEAPEAUID3D12GraphicsCommandList@@PEAPEAUID3D12DescriptorHeap@@2@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_EnsureRenderResourceForNode(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54CB4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x54E00; ?WaitForFence@WaitableFence@RenderPassDx12@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitForFence(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54E00U)));
    return target(self);
}

// RVA 0x54E94; ?SignalFence@WaitableFence@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_SignalFence(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54E94U)));
    return target(self, p0);
}

// RVA 0x54EF0; ?DetermineNodeIndexFromCommandQueue@@YAIPEAUID3D12Device4@@PEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_DetermineNodeIndexFromCommandQueue(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54EF0U)));
    return target(p0, p1);
}

// RVA 0x54F70; ?EnsureShaderResourceForNode@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_EnsureShaderResourceForNode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54F70U)));
    return target(self, p0);
}

// RVA 0x55610; ?Release@CLockOwner@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CLockOwner_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55610U)));
    return target(self);
}

// RVA 0x55670; ?CreateSoftwareAdapter@CDXGIFactory@@UEAAJPEAUHINSTANCE__@@PEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSoftwareAdapter(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55670U)));
    return target(self, p0, p1);
}

// RVA 0x559C8; ?IsWARPOrRef@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsWARPOrRef(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x559C8U)));
    return target(p0);
}

// RVA 0x55A4C; ?IsRef@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsRef(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55A4CU)));
    return target(p0);
}

// RVA 0x55AD0; ?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55AD0U)));
    return target(self, p0);
}

// RVA 0x55AF0; ?GetHMonitor@CDXGIOutput@@UEAAPEAUHMONITOR__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGIOutput_GetHMonitor(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55AF0U)));
    return target(self);
}

// RVA 0x55CA0; ?Release@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55CA0U)));
    return target(self);
}

// RVA 0x55E00; ?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_0__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55E00U)));
    return target(self, p0, p1);
}

// RVA 0x55E20; ?Release@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55E20U)));
    return target(self);
}

// RVA 0x56110; ?IsCompositionUnderlying@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCompositionUnderlying(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56110U)));
    return target(self);
}

// RVA 0x56148; ?InitBuiltInEffects@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitBuiltInEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56148U)));
    target(self);
}

// RVA 0x56220; ?CheckDirectFlipSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAUIDXGIResource@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56220U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56360; ?AddRef@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56360U)));
    return target(self);
}

// RVA 0x56380; ?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56380U)));
    return target(self, p0, p1);
}

// RVA 0x56410; ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56410U)));
    return target();
}

// RVA 0x56420; ?LOEnter@CLockOwner@@UEAAXXZ; PDB internal.
inline void CLockOwner_LOEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56420U)));
    target(self);
}

// RVA 0x56480; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____e1c6cdd49e85e292(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56480U)));
    return target(p0);
}

// RVA 0x566F8; ?QueryInterfaceTest@@YA_NPEAUIUnknown@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline bool global_QueryInterfaceTest(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x566F8U)));
    return target(p0, p1);
}

// RVA 0x56780; ?AddRef@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56780U)));
    return target(self);
}

// RVA 0x567C0; ??$EqualDMF@$0A@@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_0(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x567C0U)));
    return target(p0, p1);
}

// RVA 0x56920; ?LOLeave@CLockOwner@@UEAAXXZ; PDB internal.
inline void CLockOwner_LOLeave(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56920U)));
    target(self);
}

// RVA 0x56940; ?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGILightweightDevice_GetKernelContextHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56940U)));
    return target(self);
}

// RVA 0x56950; ?IsHDREnabled@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHDREnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56950U)));
    return target(self);
}

// RVA 0x569A0; ?Execute@CHDRConverter@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x569A0U)));
    return target(self, p0);
}

// RVA 0x56A70; ?ExecuteInternal@CHDRConverter@@AEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_ExecuteInternal(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x56B2C; ?QueryDxgGameConfigStoreGPropHonorFSEWinCompat@@YA_NPEAUIGameConfigStore@ExecutionModel@@_N@Z; PDB internal.
[[nodiscard]] inline bool global_QueryDxgGameConfigStoreGPropHonorFSEWinCompat(void* p0, bool p1) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56B2CU)));
    return target(p0, p1);
}

// RVA 0x56C90; ?CheckDwmVidPnOwnership@CDXGISwapChain@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckDwmVidPnOwnership(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56C90U)));
    return target(self, p0);
}

// RVA 0x57370; ?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIBaseAdapter_GetPrimaryVidPnSourceId(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57370U)));
    return target(self);
}

// RVA 0x573F0; ?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@UEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_DisplayConfigGetDeviceInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x573F0U)));
    return target(self, p0);
}

// RVA 0x57408; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270490___cla_0e0fdaddf8857b5d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57408U)));
    return target(self);
}

// RVA 0x57444; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_2fb030a0edf33b70(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57444U)));
    return target(self);
}

// RVA 0x57478; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2147024809___class_Valid_-2147024882__781f32c94730e2ae(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57478U)));
    return target(p0);
}

// RVA 0x57840; ??$EqualDMF@$02@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_3(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57840U)));
    return target(p0, p1);
}

// RVA 0x57860; ?OpenKernelHandle@CDXGIAdapter@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_OpenKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57860U)));
    return target(self, p0);
}

// RVA 0x57970; ??_FAutoHRGN@@QEAAXXZ; PDB internal.
inline void AutoHRGN__default_constructor_closure(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57970U)));
    target(self);
}

// RVA 0x57980; ?SwapChainDeath@CDXGIFactory@@SAXPEAV1@PEAVCDXGISwapChain@@@Z; PDB internal.
inline void CDXGIFactory_SwapChainDeath(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57980U)));
    target(p0, p1);
}

// RVA 0x57A5C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAADG@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____cb652424fed95427(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57A5CU)));
    return target(p0);
}

// RVA 0x57D3C; ?SetCurrentSwapchainBuffer@CD3D12Device@@QEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_SetCurrentSwapchainBuffer(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57D3CU)));
    target(self, p0);
}

// RVA 0x57E58; ?WindowedSwapEffectUpgradePerAppDisabled@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_WindowedSwapEffectUpgradePerAppDisabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57E58U)));
    return target(self);
}

// RVA 0x57E80; ?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetWindowAssociation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57E80U)));
    return target(self, p0);
}

// RVA 0x58110; ?GetMultiplaneOverlayCaps@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetMultiplaneOverlayCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58110U)));
    return target(self, p0);
}

// RVA 0x58130; ?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMultiplaneOverlayCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58130U)));
    return target(self, p0);
}

// RVA 0x58230; ?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_CloseKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58230U)));
    return target(self, p0);
}

// RVA 0x5827C; ?HasAnyHdrOutput@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_HasAnyHdrOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5827CU)));
    return target(self);
}

// RVA 0x58330; ?<lambda_invoker_cdecl>@<lambda_0374aa0a5d1201b2358c6bce99369c58>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_0374aa0a5d1201b2358c6bce99369c58___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58330U)));
    target(p0, p1, p2);
}

// RVA 0x58340; ?<lambda_invoker_cdecl>@<lambda_aa194dc0bf891154933407eb98fb868a>@@CA@PEAX@Z; PDB internal.
inline void lambda_aa194dc0bf891154933407eb98fb868a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58340U)));
    target(p0);
}

// RVA 0x58450; ?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58450U)));
    return target(self);
}

// RVA 0x58450; ?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58450U)));
    return target(self);
}

// RVA 0x584B0; ?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_1__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x584B0U)));
    return target(self, p0, p1);
}

// RVA 0x585C4; ?CreateCompositionSurface@CDXGISwapChain@@IEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x585C4U)));
    return target(self, p0);
}

// RVA 0x58630; ?EscapeCB@@YAJPEAXPEBU_D3DDDICB_ESCAPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EscapeCB(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58630U)));
    return target(p0, p1);
}

// RVA 0x586F0; ??$EqualDMF@$00@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_1(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x586F0U)));
    return target(p0, p1);
}

// RVA 0x5A0D0; ??$StretchScanline@$0BM@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A0D0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5A0D0; ??$StretchScanline@$0BN@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A0D0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5A19C; ??$StretchScanline@$0BM@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A19CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5A19C; ??$StretchScanline@$0BM@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A19CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5A19C; ??$StretchScanline@$0BM@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A19CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5A19C; ??$StretchScanline@$0BN@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A19CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5A19C; ??$StretchScanline@$0BN@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A19CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5A19C; ??$StretchScanline@$0BN@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A19CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5A290; ?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_IsIndependentFlipSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A290U)));
    return target(self);
}

// RVA 0x5A320; ?IsIFlipAllowed@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsIFlipAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A320U)));
    return target(self);
}

// RVA 0x5AAD0; ?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFullscreenDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AAD0U)));
    return target(self, p0);
}

// RVA 0x5AC78; ?CreatePresentLimitSemaphore@@YAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreatePresentLimitSemaphore(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AC78U)));
    return target(p0);
}

// RVA 0x5ADB0; ?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutputDuplication__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ADB0U)));
    return target(self);
}

// RVA 0x5AF00; ?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetBackgroundColor(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AF00U)));
    return target(self, p0);
}

// RVA 0x5B080; ?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMaximumFrameLatency(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B080U)));
    return target(self, p0);
}

// RVA 0x5B320; ?DuplicateHandleSameAccess@@YAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DuplicateHandleSameAccess(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B320U)));
    return target(p0, p1);
}

// RVA 0x5B3D4; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_0b8b0a5de3dac1c9(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D4U)));
    return target(self);
}

// RVA 0x5B420; ?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z; PDB internal.
inline void CDXGIBaseAdapter_RetireUsage(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B420U)));
    target(self, p0);
}

// RVA 0x5BB60; ?FindBasicRender@CDXGIFactory@@AEAAXAEAI@Z; PDB internal.
inline void CDXGIFactory_FindBasicRender(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB60U)));
    target(self, p0);
}

// RVA 0x5BEA8; ?IsFullscreenDDAAllowed@CDXGISwapChain@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFullscreenDDAAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BEA8U)));
    return target(self);
}

// RVA 0x5C010; ?UnRegister@CTelemetryHelper@@UEAAXXZ; PDB internal.
inline void CTelemetryHelper_UnRegister(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C010U)));
    target(self);
}

// RVA 0x5C340; ?CreateInstance@?$CComCreator@V?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@@ATL@@SAJPEAXAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComCreator_class_ATL__CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy____CreateInstance(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C340U)));
    return target(p0, p1, p2);
}

// RVA 0x5C4D8; ?LogResizeBuffersFullscreenProxyModeEvent@CDXGITelemetryHelper@@QEAAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIResource@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogResizeBuffersFullscreenProxyModeEvent(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C4D8U)));
    target(self, p0, p1);
}

// RVA 0x5C560; ?ForgetThisPrimary@CDXGIOutput@@SAXPEAV1@PEAX@Z; PDB internal.
inline void CDXGIOutput_ForgetThisPrimary(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C560U)));
    target(p0, p1);
}

// RVA 0x5C680; ?GetBuffer@CDXGISwapChainDWMLegacy@@UEAAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetBuffer(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C680U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5C6A0; ?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ApplicationPresentationMode(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C6A0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5C9E0; ?AddRef@CLockOwner@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CLockOwner_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C9E0U)));
    return target(self);
}

// RVA 0x5C9E0; ?AddRef@CSREffect@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CSREffect_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C9E0U)));
    return target(self);
}

// RVA 0x5C9E0; ?AddRef@SwapChainAssistant@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SwapChainAssistant_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C9E0U)));
    return target(self);
}

// RVA 0x5CAE0; ?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource1(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CAE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5CB88; ?ReturnCreatedResource@CD3D12Device@@AEAAJJPEAUIUnknown@@PEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@_NAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_ReturnCreatedResource(void* self, std::int32_t p0, void* p1, void* p2, void* p3, bool p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, bool, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB88U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5CCD0; ?IsRedirected@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsRedirected(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CCD0U)));
    return target(self);
}

// RVA 0x5CDA8; ?IsWindowedSwapEffectUpgradeRequired@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsWindowedSwapEffectUpgradeRequired(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CDA8U)));
    return target(self);
}

// RVA 0x5CE00; ?AddRef@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CE00U)));
    return target(self);
}

// RVA 0x5CE30; ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CE30U)));
    return target();
}

// RVA 0x5CE60; ?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z; PDB internal.
inline void CDXGIOutputDuplication_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CE60U)));
    target(self, p0);
}

// RVA 0x5CF94; ?IdempotentInitialze@GPMHelper@@QEAAXXZ; PDB internal.
inline void GPMHelper_IdempotentInitialze(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CF94U)));
    target(self);
}

// RVA 0x5D000; ?Release@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D000U)));
    return target(self);
}

// RVA 0x5D050; ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D050U)));
    return target();
}

// RVA 0x5D2E0; ?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D2E0U)));
    return target(self);
}

// RVA 0x5D4B4; ?Delete@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4B4U)));
    target(p0);
}

// RVA 0x5D660; ?CheckDwmVidPnOwnership@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckDwmVidPnOwnership(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D660U)));
    return target(self, p0);
}

// RVA 0x5D6D4; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAD@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2147024882___class_Valid_-2005270523__d886f00ca470931a(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D6D4U)));
    return target(p0);
}

// RVA 0x5D798; ?IsAdapterDriverVersionBlocked@CDriverBlockList@@AEBA_NAEBUSAdapterDesc@@PEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_IsAdapterDriverVersionBlocked(const void* self, const void* p0, void* p1) {
    using Fn = bool (*)(const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D798U)));
    return target(self, p0, p1);
}

// RVA 0x5D92C; ?QueryBlockListDatabase@CDriverBlockList@@AEBA_NPEBGQEAGPEAKPEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_QueryBlockListDatabase(const void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = bool (*)(const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D92CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5DA60; ?UCBreakCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DA60U)));
    target(self);
}

// RVA 0x5DA60; ?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ; PDB internal.
inline void CDXGISwapChain_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DA60U)));
    target(self);
}

// RVA 0x5DA80; ?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetHardwareProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DA80U)));
    return target(self, p0);
}

// RVA 0x5DAB0; ?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DAB0U)));
    return target(self);
}

// RVA 0x5DAB0; ?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DAB0U)));
    return target(self);
}

// RVA 0x5DAC0; ?HasDDAClient@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_HasDDAClient(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DAC0U)));
    return target(self);
}

// RVA 0x5DB38; ?InitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__InitThread(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DB38U)));
    return target(self);
}

// RVA 0x5DCD0; ?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DCD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5DCE0; ?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetHwnd(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DCE0U)));
    return target(self, p0);
}

// RVA 0x5DDE0; ?SetFrontBufferRenderingMode@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDE0U)));
    return target(self, p0);
}

// RVA 0x5DEF0; ?GetContainingOutput@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetContainingOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DEF0U)));
    return target(self, p0);
}

// RVA 0x5DF08; ??8@YA_NAEBUDXGI_DDI_MODE_DESC@@0@Z; PDB internal.
[[nodiscard]] inline bool global_operator(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF08U)));
    return target(p0, p1);
}

// RVA 0x5DF6C; ?ExecuteEffect@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAPEAUIDXGIResource@@PEAU2@0@Z; PDB internal.
[[nodiscard]] inline void* CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ExecuteEffect(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF6CU)));
    return target(self, p0, p1);
}

// RVA 0x5E030; ?Convert@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIResource@@0PEAUISwapChainEffect@@@Z; PDB internal.
inline void CDXGISwapChainWrapper_Convert(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E030U)));
    target(self, p0, p1, p2);
}

// RVA 0x5E348; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@V?$Valid@$0IIHKAACA@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____e34753aa17f966ad(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E348U)));
    return target(p0);
}

// RVA 0x5E4E0; ?Release@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4E0U)));
    return target(self);
}

// RVA 0x5E6F0; ?GetDevice@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E6F0U)));
    return target(self, p0, p1);
}

// RVA 0x5E74C; ?DestroyProxyWindowImpl@ProxyWindow@@AEAAXXZ; PDB internal.
inline void ProxyWindow_DestroyProxyWindowImpl(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E74CU)));
    target(self);
}

// RVA 0x5E810; ?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetVBlankEvent(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E810U)));
    return target(self, p0);
}

// RVA 0x5E8A8; ?GetServiceInfo@GPMHelper@@AEAAJPEAUGPMServiceInfo@@PEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t GPMHelper_GetServiceInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E8A8U)));
    return target(self, p0, p1);
}

// RVA 0x5EAD8; ?IsFullscreenStyle@CDXGISwapChain@@IEAA_NJJ@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFullscreenStyle(void* self, std::int32_t p0, std::int32_t p1) {
    using Fn = bool (*)(void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EAD8U)));
    return target(self, p0, p1);
}

// RVA 0x5EAFC; ?ApplyHighDPIAwareShim@@YA_NPEAUHMONITOR__@@@Z; PDB internal.
[[nodiscard]] inline bool global_ApplyHighDPIAwareShim(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EAFCU)));
    return target(p0);
}

// RVA 0x5EE10; ?GetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetHardwareProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE10U)));
    return target(self, p0);
}

// RVA 0x5EE30; ?GetEnabledMask@EffectsInfo@CDXGISwapChain@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t EffectsInfo_GetEnabledMask(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE30U)));
    return target(self);
}

// RVA 0x5EE60; ?DeviceCompletedHWNDFullscreenTransition@CD3D12Device@@UEAAXXZ; PDB internal.
inline void CD3D12Device_DeviceCompletedHWNDFullscreenTransition(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__c940b4182f8e7266(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?ReleaseResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_ReleaseResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self, p0);
}

// RVA 0x5EE60; ?SetTransitionalPrimaryResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_SetTransitionalPrimaryResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self, p0);
}

// RVA 0x5EE60; ?UCBreakCyclicReferences@CD3D12Fence@@UEAAXXZ; PDB internal.
inline void CD3D12Fence_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?UCBreakCyclicReferences@CD3D12Resource@@UEAAXXZ; PDB internal.
inline void CD3D12Resource_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?UCEstablishCyclicReferences@CD3D12Fence@@UEAAXXZ; PDB internal.
inline void CD3D12Fence_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?UCEstablishCyclicReferences@CD3D12Resource@@UEAAXXZ; PDB internal.
inline void CD3D12Resource_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?Unmap@CD3D12Device@@UEAAXPEAUIDXGIResource@@I@Z; PDB internal.
inline void CD3D12Device_Unmap(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self, p0, p1);
}

// RVA 0x5EE60; ?Unmap@CSourceBitsDIBSection@@UEAAXXZ; PDB internal.
inline void CSourceBitsDIBSection_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self);
}

// RVA 0x5EE60; ?on_result@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXAEBUTipReportingInfo@@@Z; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___cfffcd5e566e494e(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE60U)));
    target(self, p0);
}

// RVA 0x5EEC4; ?InitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__InitThread(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEC4U)));
    return target(self);
}

// RVA 0x5F0D8; ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z; PDB internal.
[[nodiscard]] inline void* CModule_SDKLoadLibraryW(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F0D8U)));
    return target(self, p0);
}

// RVA 0x5F56C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____db27d68395b9b9ed(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F56CU)));
    return target(p0);
}

// RVA 0x5F640; ?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F640U)));
    return target(self, p0, p1);
}

// RVA 0x5F658; ?TryTakeModeChangeLock@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_TryTakeModeChangeLock(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F658U)));
    return target(self);
}

// RVA 0x5F6D0; ?AddRef@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F6D0U)));
    return target(self);
}

// RVA 0x5F750; ?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_MapDesktopSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F750U)));
    return target(self, p0);
}

// RVA 0x5F9B0; ?QueryInterface@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F9B0U)));
    return target(self, p0, p1);
}

// RVA 0x5F9D0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024882___cla_0a431dc0f710b3fa(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F9D0U)));
    return target(self);
}

// RVA 0x5FBF0; ?SetPrivateFrameDuration@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateFrameDuration(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBF0U)));
    return target(self, p0, p1);
}

// RVA 0x5FC10; ?ChooseAndAddRefTargetOutput@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEAPEAV2@@Z; PDB internal.
inline void CDXGISwapChain_ChooseAndAddRefTargetOutput(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FC10U)));
    target(self, p0, p1);
}

// RVA 0x5FC90; ?<lambda_invoker_cdecl>@<lambda_fee8cea507d2413a58be13acfb66740a>@@CA@PEAX@Z; PDB internal.
inline void lambda_fee8cea507d2413a58be13acfb66740a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FC90U)));
    target(p0);
}

// RVA 0x5FD30; ?CreateSharedHandle@CD3D12Fence@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Fence_CreateSharedHandle(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FD30U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5FDD0; ??$UnspecifiedDMF@$03@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_4(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FDD0U)));
    return target(p0);
}

// RVA 0x5FDE0; ?AddRef@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FDE0U)));
    return target(self);
}

// RVA 0x5FE20; ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@KAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__WorkerThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FE20U)));
    return target(p0);
}

// RVA 0x5FE20; ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@KAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__WorkerThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FE20U)));
    return target(p0);
}

// RVA 0x60280; ??$CopyDMF@$03@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_4(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60280U)));
    target(p0, p1);
}

// RVA 0x602A0; ??$CopyDMF@$00@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_1(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x602A0U)));
    target(p0, p1);
}

// RVA 0x602B0; ??$CopyDMF@$02@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_3(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x602B0U)));
    target(p0, p1);
}

// RVA 0x603F0; ?Release@SwapChainAssistant@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SwapChainAssistant_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x603F0U)));
    return target(self);
}

// RVA 0x6041C; ?SafeAddUse@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObjectRootEx_struct_ILockOwner__SafeAddUse(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6041CU)));
    return target(self);
}

// RVA 0x60460; ?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateFrameDuration(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60460U)));
    return target(self, p0, p1);
}

// RVA 0x60CB0; ??$UnspecifiedDMF@$02@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_3(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60CB0U)));
    return target(p0);
}

// RVA 0x60CC0; ??$UnspecifiedDMF@$01@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_2(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60CC0U)));
    return target(p0);
}

// RVA 0x60D50; ??$CopyDMF@$0A@@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_0(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D50U)));
    target(p0, p1);
}

// RVA 0x60D70; ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain5___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D70U)));
    return target();
}

// RVA 0x60D80; ?GetDesc@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D80U)));
    return target(self, p0);
}

// RVA 0x60DD0; ?D3DKMTEscape@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_ESCAPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTEscape(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60DD0U)));
    return target(self, p0);
}

// RVA 0x61200; ?ETWRundown@CLazyModule@@QEAAXXZ; PDB internal.
inline void CLazyModule_ETWRundown(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61200U)));
    target(self);
}

// RVA 0x615D8; ?GetMonitorRect@CDXGIOutput@@QEAAXPEAUtagRECT@@@Z; PDB internal.
inline void CDXGIOutput_GetMonitorRect(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x615D8U)));
    target(self, p0);
}

// RVA 0x61730; ?Delete@?$CUseCountedObject@VCD3D12Fence@@@@SAXPEAV1@@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61730U)));
    target(p0);
}

// RVA 0x61730; ?Delete@?$CUseCountedObject@VCD3D12Resource@@@@SAXPEAV1@@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61730U)));
    target(p0);
}

// RVA 0x61730; ?UCDestroy@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61730U)));
    target(self);
}

// RVA 0x61760; ?GetFrameStatistics@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61760U)));
    return target(self, p0);
}

// RVA 0x61780; ?Release@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61780U)));
    return target(self);
}

// RVA 0x617D0; ??$UnspecifiedDMF@$00@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_1(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x617D0U)));
    return target(p0);
}

// RVA 0x617E0; ?UCAddUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x617E0U)));
    return target(self);
}

// RVA 0x61A58; ?ShouldTerminateOnIndirectStall@CDXGISwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_ShouldTerminateOnIndirectStall(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61A58U)));
    return target(self);
}

// RVA 0x61B24; ?IsPresentEffectsPackagePresent@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsPresentEffectsPackagePresent(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61B24U)));
    return target(self);
}

// RVA 0x61B44; ?CreateProxyWindowImpl@ProxyWindow@@AEAAJAEBUCreationParams@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ProxyWindow_CreateProxyWindowImpl(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61B44U)));
    return target(self, p0);
}

// RVA 0x61E70; ?Release@?$TComObject@VCD3D12Device@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12Device__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61E70U)));
    return target(self);
}

// RVA 0x61F70; ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain5___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61F70U)));
    return target();
}

// RVA 0x62004; ?Init@StereoModuleData@@QEAAXPEA_N0@Z; PDB internal.
inline void StereoModuleData_Init(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62004U)));
    target(self, p0, p1);
}

// RVA 0x62150; ?SetPlaneFlipAwaySignals@CDXGISwapChain@@UEAAJIPEBU_DXGI_PRESENT_PLANE_FLIP_AWAY_SIGNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPlaneFlipAwaySignals(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62150U)));
    return target(self, p0, p1);
}

// RVA 0x622BC; ?GetMultiplaneOverlayPriority@CDXGISwapChain@@IEAAXPEAH0@Z; PDB internal.
inline void CDXGISwapChain_GetMultiplaneOverlayPriority(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x622BCU)));
    target(self, p0, p1);
}

// RVA 0x6235C; ?GetRequiredIndirectDisplayUsage@CDXGISwapChain@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetRequiredIndirectDisplayUsage(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6235CU)));
    return target(self);
}

// RVA 0x623F0; ?LOTryEnter@CLockOwner@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CLockOwner_LOTryEnter(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x623F0U)));
    return target(self);
}

// RVA 0x626E0; ?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSubresourceSurface(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0, p1);
}

// RVA 0x626E0; ?GetContextResolver@CD3D12Device@@UEAAJPEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_GetContextResolver(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?GetCurrentApplicationCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCurrentApplicationCommandQueue(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0, p1);
}

// RVA 0x626E0; ?GetCurrentResourceAndCommandQueue@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX01@Z; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_GetCurrentResourceAndCommandQueue(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x626E0; ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5__GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?GetPrimaryDesc@CD3D12Resource@@UEAAJPEAXPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetPrimaryDesc(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0, p1);
}

// RVA 0x626E0; ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5__GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?GetSwapChainObject@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_GetSwapChainObject(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0, p1);
}

// RVA 0x626E0; ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@UEAAJPEAI@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5__GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEAI@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?InsertImplicitSync@SwapChainAssistant@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_InsertImplicitSync(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self);
}

// RVA 0x626E0; ?Map@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_Map(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x626E0; ?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_Map(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0, p1);
}

// RVA 0x626E0; ?PresentMultiplaneOverlay@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_PresentMultiplaneOverlay(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x626E0; ?QueryScanoutCaps@CD3D12Device@@UEAAJPEAUIDXGIResource@@IIIPEAW4DXGI_INTERNAL_SCANOUT_FLAGS@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_QueryScanoutCaps(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x626E0; ?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_SetDisplayMode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetEvictionPriority(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?SetFrontBufferRenderingMode@CDXGISwapChain@@UEAAJH@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?SetHardwareProtection@CD3D12Device@@UEAAJPEAUIDXGIResource@@H@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_SetHardwareProtection(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0, p1);
}

// RVA 0x626E0; ?SetPassthrough@CHDRConverter@@UEAAJH@Z; PE export.
[[nodiscard]] inline std::int32_t CHDRConverter_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?SetSwapChainInternal@CD3D12Resource@@UEAAJPEAUIDXGISwapChainInternal@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetSwapChainInternal(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self, p0);
}

// RVA 0x626E0; ?Unmap@CD3D12Resource@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_Unmap(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626E0U)));
    return target(self);
}

// RVA 0x626F0; ?EmulateScalingNone@CDXGISwapChain@@QEAAXAEAU_D3DKMT_PRESENT@@AEAU_D3DKMT_DIRTYREGIONS@@AEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_EmulateScalingNone(void* self, void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626F0U)));
    target(self, p0, p1, p2);
}

// RVA 0x62A80; ?SupportsOverlays@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62A80U)));
    return target(self);
}

// RVA 0x62B18; ?NodeIndexFromQueue@@YAIPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_NodeIndexFromQueue(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62B18U)));
    return target(p0);
}

// RVA 0x62B74; ?TryCreateWatchdogThread@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_TryCreateWatchdogThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62B74U)));
    target(self);
}

// RVA 0x62C74; ?InitializeDX12InterfaceSupport@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeDX12InterfaceSupport(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62C74U)));
    target(self);
}

// RVA 0x62E10; ?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGILightweightDevice__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62E10U)));
    return target(self);
}

// RVA 0x62E80; ?SetPlaneFlipAwaySignals@CDXGISwapChainDWMLegacy@@UEAAJIPEBU_DXGI_PRESENT_PLANE_FLIP_AWAY_SIGNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPlaneFlipAwaySignals(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62E80U)));
    return target(self, p0, p1);
}

// RVA 0x63480; ?GetCurrentBackBufferIndex@CDXGISwapChainDWMLegacy@@UEAAIXZ; PE export.
[[nodiscard]] inline std::uint32_t CDXGISwapChainDWMLegacy_GetCurrentBackBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ; PE export.
[[nodiscard]] inline void* CDXGIAdapter_GetRdpAdapter(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?GetSharedHandleInternal@CD3D12Resource@@UEAAPEAXXZ; PE export.
[[nodiscard]] inline void* CD3D12Resource_GetSharedHandleInternal(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?IsDCOutstanding@CD3D12Resource@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_IsDCOutstanding(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?IsMaximumFrameLatencyReached@CD3D12Device@@UEAAHI@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_IsMaximumFrameLatencyReached(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self, p0);
}

// RVA 0x63480; ?IsPassthrough@CHDRConverter@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CHDRConverter_IsPassthrough(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CDelegatingUseCountedObject_class_CD3D12Resource__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__aea98294038cb379(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Fence__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Resource__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x63480; ?PIXBeginCapture@@YAJIPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t global_PIXBeginCapture(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(p0, p1);
}

// RVA 0x63480; ?PIXEndCapture@@YAJH@Z; PE export.
[[nodiscard]] inline std::int32_t global_PIXEndCapture(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(p0);
}

// RVA 0x63480; ?PIXGetCaptureState@@YAIXZ; PE export.
[[nodiscard]] inline std::uint32_t global_PIXGetCaptureState() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target();
}

// RVA 0x63480; ?RotateResourceIdentities@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_RotateResourceIdentities(void* self, void* p0, const void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self, p0, p1, p2);
}

// RVA 0x63480; ?SupportsOverlays@CDXGIHMDEmulatedOutput@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_SupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63480U)));
    return target(self);
}

// RVA 0x6357C; ?InferBackbufferDimensions@CDXGISwapChain@@IEAAXPEAUHWND__@@PEAI1_N@Z; PDB internal.
inline void CDXGISwapChain_InferBackbufferDimensions(void* self, void* p0, void* p1, void* p2, bool p3) {
    using Fn = void (*)(void*, void*, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6357CU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x63740; ?GetControllingUnknown@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAPEAUIUnknown@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__GetControllingUnknown(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63740U)));
    return target(self);
}

// RVA 0x63740; ?GetControllingUnknown@CDXGISwapChainApplicationClass@@UEAAPEAUIUnknown@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChainApplicationClass_GetControllingUnknown(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63740U)));
    return target(self);
}

// RVA 0x638E0; ?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_ReleaseFrame(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x638E0U)));
    return target(self);
}

// RVA 0x63AB0; ?GetDesc1@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63AB0U)));
    return target(self, p0);
}

// RVA 0x63C20; ?GetDesc3@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC3@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc3(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63C20U)));
    return target(self, p0);
}

// RVA 0x63E5C; ?ApplyResolutionFilterQuirks@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ApplyResolutionFilterQuirks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63E5CU)));
    return target(self);
}

// RVA 0x64050; ?EvaluateBufferUpgradeEligibility@CModule@@QEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool CModule_EvaluateBufferUpgradeEligibility(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64050U)));
    return target(self, p0);
}

// RVA 0x64150; ?GetAppCompatString@@YAHPEA_KPEAD_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAppCompatString(void* p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64150U)));
    return target(p0, p1, p2);
}

// RVA 0x6478C; ?InitBufferUpgradeEligibility@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitBufferUpgradeEligibility(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6478CU)));
    target(self);
}

// RVA 0x64904; ?InitDedicatedMemoryForUMA@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitDedicatedMemoryForUMA(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64904U)));
    target(self);
}

// RVA 0x649A8; ?InitPresentEffectsEligibility@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsEligibility(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x649A8U)));
    target(self);
}

// RVA 0x65070; ?InitWindowedSwapEffectUpgrade@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitWindowedSwapEffectUpgrade(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65070U)));
    target(self);
}

// RVA 0x652F0; ?InsertFactory@CModule@@QEAAXPEAVCDXGIFactory@@@Z; PDB internal.
inline void CModule_InsertFactory(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x652F0U)));
    target(self, p0);
}

// RVA 0x65450; ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ; PDB internal.
inline void CModule_QueryMaximizedWindowedFullscreen(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65450U)));
    target(self);
}

// RVA 0x65B54; ?IsBufferUpgradeEligible@CDXGISwapChain@@QEBA_N_N0@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsBufferUpgradeEligible(const void* self, bool p0, bool p1) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65B54U)));
    return target(self, p0, p1);
}

// RVA 0x663DC; ?unconditional_release_ref@?$com_ptr@UIAgileObject@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IAgileObject__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663DCU)));
    target(self);
}

// RVA 0x663DC; ?unconditional_release_ref@?$com_ptr@UIAgileReference@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IAgileReference__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663DCU)));
    target(self);
}

// RVA 0x663DC; ?unconditional_release_ref@?$com_ptr@UIContextCallback@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IContextCallback__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663DCU)));
    target(self);
}

// RVA 0x663DC; ?unconditional_release_ref@?$com_ptr@UIErrorInfo@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IErrorInfo__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663DCU)));
    target(self);
}

// RVA 0x663DC; ?unconditional_release_ref@?$com_ptr@UILanguageExceptionErrorInfo2@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__ILanguageExceptionErrorInfo2__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663DCU)));
    target(self);
}

// RVA 0x663DC; ?unconditional_release_ref@?$com_ptr@UIMarshal@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IMarshal__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663DCU)));
    target(self);
}

// RVA 0x663DC; ?unconditional_release_ref@?$com_ptr@UIRestrictedErrorInfo@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IRestrictedErrorInfo__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663DCU)));
    target(self);
}

// RVA 0x663DC; ?unconditional_release_ref@?$com_ptr@Utype@?$abi@UIActivationFactory@Foundation@Windows@winrt@@X@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__abi_struct_winrt__Windows__Foundation__IActivationF_e87fd08e6e1f177c(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663DCU)));
    target(self);
}

// RVA 0x663DC; ?unconditional_release_ref@?$com_ptr@Utype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__abi_struct_winrt__Windows__Foundation__IUnknown__vo_0f4effcc872330b0(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663DCU)));
    target(self);
}

// RVA 0x663DC; ?unconditional_release_ref@IUnknown@Foundation@Windows@winrt@@AEAAXXZ; PDB internal.
inline void IUnknown_unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663DCU)));
    target(self);
}

// RVA 0x663FC; ?RemoveGlobalDCompositionInfo@CLazyModule@@QEAAXPEBVCDXGISwapChain@@@Z; PDB internal.
inline void CLazyModule_RemoveGlobalDCompositionInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663FCU)));
    target(self, p0);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIActivationFactory@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IActivationFactory__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIClosable@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IClosable__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICompositionBrush@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionBrush__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICompositionSurface@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionSurface__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICompositionSurfaceBrush@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICompositionTarget@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICompositionTargetHostPartner@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICompositor@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositor__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICompositorController@Core@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Core__ICompositorController__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICompositorControllerStaticsPrivate@Private@Core@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerSta_aced801b7b8e406e(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICompositorDesktopInterop@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICompositorInterop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositorInterop__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIContainerVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IContainerVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UICoreWindow@Core@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Core__ICoreWindow__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIDCompositionDesktopDevicePartner3@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionDesktopDevicePartner3__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionDevice__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIDCompositionTarget@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIDCompositionVisualPartner@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionVisualPartner__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIDesktopWindowTarget@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIInspectable@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IInspectable__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IMarshal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIPackageManagerInternal@Internal@Deployment@Management@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Management__Deployment__Internal__IPackageManagerInterna_cb6935d581b4ffdc(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIRestrictedErrorInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IRestrictedErrorInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UISpriteVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ISpriteVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IUnknown__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIVisual2@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisual2__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x667A0; ?InternalRelease@?$ComPtr@UIVisualCollection@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisualCollection__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667A0U)));
    return target(self);
}

// RVA 0x66824; ?IsWinComp@CLazyModule@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CLazyModule_IsWinComp(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66824U)));
    return target(self, p0);
}

// RVA 0x6691C; ?FinalRelease@CDXGIIndirectSwapChain@@QEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6691CU)));
    target(self);
}

// RVA 0x66D24; ??4?$unique_refcntptr@UID3D11PixelShader@@$0A@@@QEAAPEAUID3D11PixelShader@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11PixelShader__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66D24U)));
    return target(self, p0);
}

// RVA 0x66D24; ??4?$unique_refcntptr@UID3D11SamplerState@@$0A@@@QEAAPEAUID3D11SamplerState@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11SamplerState__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66D24U)));
    return target(self, p0);
}

// RVA 0x66D24; ??4?$unique_refcntptr@UID3D11Texture2D@@$0A@@@QEAAPEAUID3D11Texture2D@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11Texture2D__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66D24U)));
    return target(self, p0);
}

// RVA 0x66D24; ??4?$unique_refcntptr@UID3D11VertexShader@@$0A@@@QEAAPEAUID3D11VertexShader@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11VertexShader__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66D24U)));
    return target(self, p0);
}

// RVA 0x66D54; ?UCUseReleaseReferenceCounter@@YAXPEAUIUnknown@@@Z; PDB internal.
inline void global_UCUseReleaseReferenceCounter(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66D54U)));
    target(p0);
}

// RVA 0x66DB0; ?QueryInterface@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Fence__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66DB0U)));
    return target(self, p0, p1);
}

// RVA 0x67060; ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67060U)));
    return target();
}

// RVA 0x67070; ?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutputDuplication__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67070U)));
    return target(self, p0, p1);
}

// RVA 0x670D0; ?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x670D0U)));
    return target(self, p0);
}

// RVA 0x671E8; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_b2b4459938059ba8(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x671E8U)));
    return target(self);
}

// RVA 0x6738C; ?FinalRelease@CDXGIOutputDuplication@@QEAAXXZ; PDB internal.
inline void CDXGIOutputDuplication_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6738CU)));
    target(self);
}

// RVA 0x67528; ?ReleaseUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_ReleaseUseBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67528U)));
    target(p0);
}

// RVA 0x6760C; ?WaitForLinkConfigDone@CDXGIOutput@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForLinkConfigDone(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6760CU)));
    return target(self);
}

// RVA 0x67880; ?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__Set_693474253f7df377(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67880U)));
    return target(self, p0, p1);
}

// RVA 0x678B0; ?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x678B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x678D0; ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x678D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x68040; ??$WritePixel@$0FJ@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_89(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68040U)));
    target(p0, p1);
}

// RVA 0x680E4; ?CreateInstance@?$TComObject@VCD3D12Device@@@@SAXAEBUTConstructorArgs@CD3D12Device@@PEAX1AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void TComObject_class_CD3D12Device__CreateInstance(const void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = void (*)(const void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x680E4U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x681C4; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAACI@@@V?$Valid@$0IIHKAADC@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_d8cb0cad72c45ec4(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x681C4U)));
    return target(self);
}

// RVA 0x6888C; ?CheckHybridCrossAdapterScanOutSupported@CDXGISwapChain@@QEAAXAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void CDXGISwapChain_CheckHybridCrossAdapterScanOutSupported(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6888CU)));
    target(self, p0);
}

// RVA 0x68A80; ?AcquireExclusiveModeMutex@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_AcquireExclusiveModeMutex(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68A80U)));
    return target(self);
}

// RVA 0x68B40; ??$WritePixel@$0FH@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_87(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68B40U)));
    target(p0, p1);
}

// RVA 0x68B40; ??$WritePixel@$0FI@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_88(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68B40U)));
    target(p0, p1);
}

// RVA 0x68B40; ??$WritePixel@$0FL@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_91(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68B40U)));
    target(p0, p1);
}

// RVA 0x68BC4; ?SampleAdapters@CDXGIFactory@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SampleAdapters(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68BC4U)));
    return target(self);
}

// RVA 0x694A8; ?DisableEffects@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_DisableEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x694A8U)));
    target(self);
}

// RVA 0x69540; ?UCUseAddReferenceCounter@@YAXPEAUIUnknown@@@Z; PDB internal.
inline void global_UCUseAddReferenceCounter(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69540U)));
    target(p0);
}

// RVA 0x698D8; ?CreateWindowedIntermediateProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_CreateWindowedIntermediateProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x698D8U)));
    target(self);
}

// RVA 0x69B50; ?ReportJournal@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ReportJournal(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69B50U)));
    target(self);
}

// RVA 0x69C20; ?FindClosestMatchingModeValidate@CDXGIOutput@@QEAAXPEBXPEAX@Z; PDB internal.
inline void CDXGIOutput_FindClosestMatchingModeValidate(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69C20U)));
    target(self, p0, p1);
}

// RVA 0x69CE8; ??R?$unique_usecntptr_deleter@UID3D11DeviceContext5@@@@QEBAXPEAUID3D11DeviceContext5@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_ID3D11DeviceContext5__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69CE8U)));
    target(self, p0);
}

// RVA 0x69CE8; ??R?$unique_usecntptr_deleter@UID3D11Fence@@@@QEBAXPEAUID3D11Fence@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_ID3D11Fence__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69CE8U)));
    target(self, p0);
}

// RVA 0x6A018; ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain5@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain5__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A018U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6A39C; ?flip_compatible@CDDI_PRIMARY_DESC@@QEBA_NAEBV1@@Z; PDB internal.
[[nodiscard]] inline bool CDDI_PRIMARY_DESC_flip_compatible(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A39CU)));
    return target(self, p0);
}

// RVA 0x6A524; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_3026ed4bea6135eb(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A524U)));
    return target(self);
}

// RVA 0x6A664; ?CreateInstance@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A664U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x6A72C; ?ReturnCreatedFence@CD3D12Device@@AEAAJJPEAUID3D12Fence@@_NAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_ReturnCreatedFence(void* self, std::int32_t p0, void* p1, bool p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, bool, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A72CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6A84C; ?ReleaseLastIndirectBuffer@CDXGISwapChain@@AEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ReleaseLastIndirectBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A84CU)));
    return target(self, p0, p1);
}

// RVA 0x6A8EC; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024882___cla_ce0bc14b51966bb4(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A8ECU)));
    return target(self);
}

// RVA 0x6A928; ?LogCreateSwapChainForHwndEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForHwndEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A928U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6AAB0; ?AtlThrowImpl@ATL@@YAXJ@Z; PDB internal.
inline void ATL_AtlThrowImpl(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AAB0U)));
    target(self, p0);
}

// RVA 0x6AAF4; ?Attach@?$CComPtrBase@VCD3D12Device@@@ATL@@QEAAXPEAVCD3D12Device@@@Z; PDB internal.
inline void CComPtrBase_class_CD3D12Device__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AAF4U)));
    target(self, p0);
}

// RVA 0x6AC20; ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownDecrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AC20U)));
    return target(self, p0);
}

// RVA 0x6AC4C; ?IsValidWindowMessage@NotificationRecord@NotificationRegistry@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_IsValidWindowMessage(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AC4CU)));
    return target(self);
}

// RVA 0x6AD78; ??4?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAAPEAUID3D11InputLayout@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11InputLayout__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AD78U)));
    return target(self, p0);
}

// RVA 0x6ADF0; ??$Sample@$0BM@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_28(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ADF0U)));
    target(p0, p1);
}

// RVA 0x6ADF0; ??$Sample@$0BN@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_29(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ADF0U)));
    target(p0, p1);
}

// RVA 0x6AE20; ?SupportsGamma@CDXGIOutput@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_SupportsGamma(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE20U)));
    return target(self);
}

// RVA 0x6AE40; ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownIncrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE40U)));
    return target(self, p0);
}

// RVA 0x6AE9C; ?LogMultiSwapChainPresentEvent@CDXGITelemetryHelper@@QEAAXXZ; PDB internal.
inline void CDXGITelemetryHelper_LogMultiSwapChainPresentEvent(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE9CU)));
    target(self);
}

// RVA 0x6AFF0; ?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AFF0U)));
    return target(self, p0, p1);
}

// RVA 0x6B008; ?IsDwmVailSwapChain@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsDwmVailSwapChain(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B008U)));
    return target(self);
}

// RVA 0x6B048; ?GetCurrentProxySurface@CDXGISwapChain@@IEAAPEAUIDXGIResource@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetCurrentProxySurface(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B048U)));
    return target(self);
}

// RVA 0x6B074; ?IsTemporaryMonoSupportedImpl@CDXGISwapChain@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_IsTemporaryMonoSupportedImpl(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B074U)));
    return target(self);
}

// RVA 0x6B0DC; ?IsCrossAdapterScanOutEligible@CDXGISwapChain@@QEBA_NPEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCrossAdapterScanOutEligible(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B0DCU)));
    return target(self, p0);
}

// RVA 0x6B114; ?ReleaseModeChangeLock@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ReleaseModeChangeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B114U)));
    target(self);
}

// RVA 0x6B190; ?_GetEntries@CDXGIOutput@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIOutput__GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B190U)));
    return target();
}

// RVA 0x6B1B8; ?ResolutionExceedsLimit@DetourBehaviors@@QEAA_NII@Z; PDB internal.
[[nodiscard]] inline bool DetourBehaviors_ResolutionExceedsLimit(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = bool (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B1B8U)));
    return target(self, p0, p1);
}

// RVA 0x6B2D0; ?QueryInterface@?$TComObject@VCD3D12Device@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12Device__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B2D0U)));
    return target(self, p0, p1);
}

// RVA 0x6D560; ?DetourLoadImageHlp@@YAPEAU_DETOUR_SYM_INFO@@XZ; PDB internal.
[[nodiscard]] inline void* global_DetourLoadImageHlp() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D560U)));
    return target();
}

// RVA 0x6E270; ?detour_gen_brk@@YAPEAEPEAE0@Z; PDB internal.
[[nodiscard]] inline void* global_detour_gen_brk(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E270U)));
    return target(p0, p1);
}

// RVA 0x6E2C0; ?detour_is_code_filler@@YAKPEAE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_detour_is_code_filler(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E2C0U)));
    return target(p0);
}

// RVA 0x6F4E0; ?CopyBytes@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytes(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F4E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F740; ?CopyBytesPrefix@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesPrefix(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F740U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F780; ?CopyBytesSegment@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesSegment(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F780U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F7C0; ?CopyBytesRax@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesRax(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F7C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F810; ?CopyBytesJump@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesJump(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F810U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F880; ?Invalid@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Invalid(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F880U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F890; ?Copy0F@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy0F(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F890U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F8D0; ?Copy0F78@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy0F78(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F8D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F910; ?Copy66@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy66(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F910U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F950; ?Copy67@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy67(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F950U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F990; ?CopyF2@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F990U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F9D0; ?CopyF3@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF3(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F9D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6FA10; ?CopyF6@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF6(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FA10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6FA30; ?CopyF7@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF7(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FA30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6FA50; ?CopyFF@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyFF(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FA50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6FB00; ?CopyVex2@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVex2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FB00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6FB30; ?CopyVex3@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVex3(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FB30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6FB80; ?CopyVexCommon@CDetourDis@@IEAAPEAEEPEAE0@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVexCommon(void* self, std::uint8_t p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, std::uint8_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FB80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x727A0; ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_5035b992506f4af81a770c5842624510___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x727A0U)));
    target(p0, p1, p2);
}

// RVA 0x734CC; ??Fatomic_ref_count@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t atomic_ref_count_operator--(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x734CCU)));
    return target(self);
}

// RVA 0x73990; ?UCDestroy@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73990U)));
    target(self);
}

// RVA 0x73990; ?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73990U)));
    target(self);
}

// RVA 0x73990; ?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73990U)));
    target(self);
}

// RVA 0x73990; ?UCDestroy@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73990U)));
    target(self);
}

// RVA 0x73990; ?UCDestroy@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73990U)));
    target(self);
}

// RVA 0x75298; ?close@?$handle_type@Ubstr_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__bstr_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75298U)));
    target(self);
}

// RVA 0x752C4; ?close@?$handle_type@Uheap_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__heap_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x752C4U)));
    target(self);
}

// RVA 0x75304; ?close@?$handle_type@Uhstring_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__hstring_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75304U)));
    target(self);
}

// RVA 0x753C4; ?create_hstring_on_heap@impl@winrt@@YAPEAUhstring_header@12@PEBGI@Z; PDB internal.
[[nodiscard]] inline void* impl_create_hstring_on_heap(void* self, const void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x753C4U)));
    return target(self, p0, p1);
}

// RVA 0x75584; ?precreate_hstring_on_heap@impl@winrt@@YAPEAUshared_hstring_header@12@I@Z; PDB internal.
[[nodiscard]] inline void* impl_precreate_hstring_on_heap(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75584U)));
    return target(self, p0);
}

// RVA 0x76064; ?Error@_com_error@@QEBAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t com_error_Error(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76064U)));
    return target(self);
}

// RVA 0x76070; ?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76070U)));
    return target(self, p0, p1);
}

// RVA 0x76088; ?IsEqualObject@?$CComPtrBase@UIDXGISurface@@@ATL@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CComPtrBase_struct_IDXGISurface__IsEqualObject(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76088U)));
    return target(self, p0);
}

// RVA 0x76120; ?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_UnMapDesktopSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76120U)));
    return target(self);
}

// RVA 0x761C0; ?WarpBeginSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@@Z; PDB internal.
inline void CDXGIOutputDuplication_WarpBeginSystemMemoryCreation(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x761C0U)));
    target(self, p0);
}

// RVA 0x761FC; ?WarpEndSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@J@Z; PDB internal.
inline void CDXGIOutputDuplication_WarpEndSystemMemoryCreation(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x761FCU)));
    target(self, p0, p1);
}

// RVA 0x76298; ?DxSecurityAttributesCreate@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z; PDB internal.
inline void global_DxSecurityAttributesCreate(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76298U)));
    target(p0);
}

// RVA 0x76460; ?DxSecurityAttributesRelease@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z; PDB internal.
inline void global_DxSecurityAttributesRelease(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76460U)));
    target(p0);
}

// RVA 0x76510; ?InitMutex@CDXGIMutexInSeparateThread@@QEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIMutexInSeparateThread_InitMutex(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76510U)));
    return target(self, p0);
}

// RVA 0x7668C; ?SetHandleIntegrityLevel@@YAJPEAX0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SetHandleIntegrityLevel(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7668CU)));
    return target(p0, p1);
}

// RVA 0x76C34; ?ApplyDedicatedMemoryForUMA@@YAXPEAUDXGI_ADAPTER_DESC4@@@Z; PDB internal.
inline void global_ApplyDedicatedMemoryForUMA(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76C34U)));
    target(p0);
}

// RVA 0x76C8C; ?CreateInstance@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIHMDEmulatedOutput__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76C8CU)));
    return target(p0);
}

// RVA 0x77020; ?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77020U)));
    return target(self, p0);
}

// RVA 0x77090; ?GetDesc4@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC4@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc4(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77090U)));
    return target(self, p0);
}

// RVA 0x77160; ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77160U)));
    return target(self, p0, p1);
}

// RVA 0x77160; ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77160U)));
    return target(self, p0, p1);
}

// RVA 0x77180; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77180U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77180; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77180U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77260; ?GetSingleAdapterHybridMode@CDXGIAdapter@@UEAAJPEAW4DXGI_SINGLE_ADAPTER_HYBRID_MODE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetSingleAdapterHybridMode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77260U)));
    return target(self, p0);
}

// RVA 0x77338; ?IsD3D10Level9@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsD3D10Level9(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77338U)));
    return target(p0);
}

// RVA 0x77370; ?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_MismatchedVendorLda(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77370U)));
    return target(self);
}

// RVA 0x773A0; ?QueryInterface@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIHMDEmulatedOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x773A0U)));
    return target(self, p0, p1);
}

// RVA 0x77460; ?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDestructionNotifier_RegisterDestructionCallback(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77460U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77570; ?Release@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIHMDEmulatedOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77570U)));
    return target(self);
}

// RVA 0x77710; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77710U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77710; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77710U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77730; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77730U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x77730; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77730U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x77960; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5__SetP_fea259e52a44187e(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77960U)));
    return target(self, p0, p1);
}

// RVA 0x77960; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPr_347095ab25a2345f(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77960U)));
    return target(self, p0, p1);
}

// RVA 0x77AD0; ?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDestructionNotifier_UnregisterDestructionCallback(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77AD0U)));
    return target(self, p0);
}

// RVA 0x77E90; ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77E90U)));
    return target();
}

// RVA 0x77EA0; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter5___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77EA0U)));
    return target();
}

// RVA 0x77EEC; ?next@OutputEnumerator@@QEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* OutputEnumerator_next(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77EECU)));
    return target(self);
}

// RVA 0x78190; ??$CopyDMF@$01@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_2(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78190U)));
    target(p0, p1);
}

// RVA 0x781A0; ??$EqualDMF@$03@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_4(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x781A0U)));
    return target(p0, p1);
}

// RVA 0x781D0; ??$Sample@$09@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_10(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x781D0U)));
    target(p0, p1);
}

// RVA 0x78280; ??$Sample@$0BI@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_24(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78280U)));
    target(p0, p1);
}

// RVA 0x78300; ??$Sample@$0FH@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_87(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78300U)));
    target(p0, p1);
}

// RVA 0x78300; ??$Sample@$0FL@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_91(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78300U)));
    target(p0, p1);
}

// RVA 0x78360; ??$Sample@$0FI@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_88(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78360U)));
    target(p0, p1);
}

// RVA 0x783C0; ??$Sample@$0FJ@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_89(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x783C0U)));
    target(p0, p1);
}

// RVA 0x78448; ??$StretchScanline@$09$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78448U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x784D4; ??$StretchScanline@$09$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x784D4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78568; ??$StretchScanline@$09$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78568U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78568; ??$StretchScanline@$09$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78568U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x785FC; ??$StretchScanline@$09$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x785FCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78690; ??$StretchScanline@$09$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78690U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78724; ??$StretchScanline@$09$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78724U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78724; ??$StretchScanline@$09$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78724U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78724; ??$StretchScanline@$09$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78724U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x787B8; ??$StretchScanline@$09$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x787B8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7884C; ??$StretchScanline@$0BI@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7884CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x788D8; ??$StretchScanline@$0BI@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x788D8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7898C; ??$StretchScanline@$0BI@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7898CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7898C; ??$StretchScanline@$0BI@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7898CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78A40; ??$StretchScanline@$0BI@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78AF4; ??$StretchScanline@$0BI@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78AF4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78BA8; ??$StretchScanline@$0BI@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78BA8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78BA8; ??$StretchScanline@$0BI@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78BA8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78BA8; ??$StretchScanline@$0BI@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78BA8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78C5C; ??$StretchScanline@$0BI@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78C5CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78D10; ??$StretchScanline@$0BM@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78D10U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78D10; ??$StretchScanline@$0BN@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78D10U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78DB4; ??$StretchScanline@$0BM@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78DB4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78DB4; ??$StretchScanline@$0BN@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78DB4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78E80; ??$StretchScanline@$0BM@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78E80U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78E80; ??$StretchScanline@$0BM@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78E80U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78E80; ??$StretchScanline@$0BN@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78E80U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78E80; ??$StretchScanline@$0BN@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78E80U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78F4C; ??$StretchScanline@$0BM@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F4CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78F4C; ??$StretchScanline@$0BN@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F4CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79018; ??$StretchScanline@$0BM@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79018U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79018; ??$StretchScanline@$0BN@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79018U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x790E4; ??$StretchScanline@$0FH@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x790E4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x790E4; ??$StretchScanline@$0FL@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x790E4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x791D0; ??$StretchScanline@$0FH@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x791D0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x791D0; ??$StretchScanline@$0FL@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x791D0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x792E4; ??$StretchScanline@$0FH@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x792E4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x792E4; ??$StretchScanline@$0FH@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x792E4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x792E4; ??$StretchScanline@$0FL@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x792E4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x792E4; ??$StretchScanline@$0FL@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x792E4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x793F8; ??$StretchScanline@$0FH@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x793F8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x793F8; ??$StretchScanline@$0FL@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x793F8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7950C; ??$StretchScanline@$0FH@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7950CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7950C; ??$StretchScanline@$0FL@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7950CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79620; ??$StretchScanline@$0FH@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79620U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79620; ??$StretchScanline@$0FH@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79620U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79620; ??$StretchScanline@$0FH@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79620U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79620; ??$StretchScanline@$0FL@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79620U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79620; ??$StretchScanline@$0FL@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79620U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79620; ??$StretchScanline@$0FL@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79620U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79734; ??$StretchScanline@$0FH@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79734U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79734; ??$StretchScanline@$0FL@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79734U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79848; ??$StretchScanline@$0FI@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79848U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79920; ??$StretchScanline@$0FI@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79920U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79A24; ??$StretchScanline@$0FI@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79A24U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79A24; ??$StretchScanline@$0FI@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79A24U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79B28; ??$StretchScanline@$0FI@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79B28U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79C2C; ??$StretchScanline@$0FI@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79C2CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79D30; ??$StretchScanline@$0FI@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79D30U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79D30; ??$StretchScanline@$0FI@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79D30U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79D30; ??$StretchScanline@$0FI@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79D30U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79E34; ??$StretchScanline@$0FI@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E34U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79F38; ??$StretchScanline@$0FJ@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79F38U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79FC4; ??$StretchScanline@$0FJ@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79FC4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7A058; ??$StretchScanline@$0FJ@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A058U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7A058; ??$StretchScanline@$0FJ@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A058U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7A0EC; ??$StretchScanline@$0FJ@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A0ECU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7A180; ??$StretchScanline@$0FJ@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A180U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7A214; ??$StretchScanline@$0FJ@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A214U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7A214; ??$StretchScanline@$0FJ@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A214U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7A214; ??$StretchScanline@$0FJ@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A214U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7A2A8; ??$StretchScanline@$0FJ@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A2A8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7A340; ??$UnspecifiedDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_0(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A340U)));
    return target(p0);
}

// RVA 0x7A350; ??$WritePixel@$09@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_10(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A350U)));
    target(p0, p1);
}

// RVA 0x7A400; ??$WritePixel@$0BI@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_24(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A400U)));
    target(p0, p1);
}

// RVA 0x7A4A0; ??$WritePixel@$0BM@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_28(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A4A0U)));
    target(p0, p1);
}

// RVA 0x7A4A0; ??$WritePixel@$0BN@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_29(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A4A0U)));
    target(p0, p1);
}

// RVA 0x7A530; ??$WritePixel@$0FF@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_85(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A530U)));
    target(p0, p1);
}

// RVA 0x7A5B0; ??$WritePixel@$0FG@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_86(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A5B0U)));
    target(p0, p1);
}

// RVA 0x7B480; ?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_4__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B480U)));
    return target(self, p0, p1);
}

// RVA 0x7B4F8; ?ConvertingRotatingStretchBlt@@YAXPEAVCSourceBits@@PEAUIDXGIResource@@PEBUSUBRESOURCE_BLT_MAP@@PEAUIDXGIFactory@@@Z; PDB internal.
inline void global_ConvertingRotatingStretchBlt(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B4F8U)));
    target(p0, p1, p2, p3);
}

// RVA 0x7B808; ?DestroyAllDuplicateOutputKernelContexts@CDXGIOutput@@QEAAXXZ; PDB internal.
inline void CDXGIOutput_DestroyAllDuplicateOutputKernelContexts(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B808U)));
    target(self);
}

// RVA 0x7B870; ?FindClosestMatchingMode1@CDXGIHMDEmulatedOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_FindClosestMatchingMode1(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B870U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7B8D0; ?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingMode1(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B8D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7B970; ?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeFromDesktop(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B970U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7D380; ?GetDesc1@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D380U)));
    return target(self, p0);
}

// RVA 0x7D3B0; ?GetDesc@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D3B0U)));
    return target(self, p0);
}

// RVA 0x7D3E0; ?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
inline void CSourceBitsDIBSection_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D3E0U)));
    target(self, p0);
}

// RVA 0x7D400; ?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
inline void CSourceBitsExistingDXGISurface_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D400U)));
    target(self, p0);
}

// RVA 0x7D430; ?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceData1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D430U)));
    return target(self, p0);
}

// RVA 0x7D450; ?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D450U)));
    return target(self, p0);
}

// RVA 0x7DE68; ?GetDisplaySurfaceDataForDIB@CDXGIOutput@@QEAAJPEAVCDXGISurfaceDIBSection@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceDataForDIB(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DE68U)));
    return target(self, p0);
}

// RVA 0x7E170; ?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetGammaControl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E170U)));
    return target(self, p0);
}

// RVA 0x7E310; ?GetHMonitor@CDXGIHMDEmulatedOutput@@UEAAPEAUHMONITOR__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGIHMDEmulatedOutput_GetHMonitor(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E310U)));
    return target(self);
}

// RVA 0x7E320; ?GetOwnerDevice@CDXGIOutput@@AEAAJPEAPEAUIDXGIDeviceInternal3@@PEAPEAUILockOwner@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetOwnerDevice(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E320U)));
    return target(self, p0, p1);
}

// RVA 0x7E3F0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory8@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory8__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E3F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7E3F0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E3F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7E3F0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E3F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7E4D0; ?GetStereoCaps@CDXGIOutput@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetStereoCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E4D0U)));
    return target(self, p0);
}

// RVA 0x7E538; ?IsCompatibleWithDevice@@YA_NPEAUIUnknown@@PEAUIDXGIDeviceSubObject@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsCompatibleWithDevice(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E538U)));
    return target(p0, p1);
}

// RVA 0x7E5C8; ?IsGetDescCacheDirty@CDXGIOutput@@SA_NKKAEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsGetDescCacheDirty(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = bool (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E5C8U)));
    return target(p0, p1, p2);
}

// RVA 0x7E610; ?IsInternalTopology@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsInternalTopology(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E610U)));
    return target(self);
}

// RVA 0x7E6D0; ?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
inline void CSourceBitsDIBSection_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E6D0U)));
    target(self, p0, p1);
}

// RVA 0x7E6F0; ?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
inline void CSourceBitsExistingDXGISurface_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E6F0U)));
    target(self, p0, p1);
}

// RVA 0x7E740; ?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_ModifyGammaControl(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E740U)));
    return target(self, p0, p1);
}

// RVA 0x7E854; ?OverwriteRef@CDXGIOutput@@QEAAXPEAVCDXGIAdapter@@@Z; PDB internal.
inline void CDXGIOutput_OverwriteRef(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E854U)));
    target(self, p0);
}

// RVA 0x7E990; ?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E990U)));
    return target(self, p0, p1);
}

// RVA 0x7E990; ?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E990U)));
    return target(self, p0, p1);
}

// RVA 0x7EF5C; ?ResolvingNonConvertingCopy@@YAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1PEBUSUBRESOURCE_BLT_MAP@@@Z; PDB internal.
inline void global_ResolvingNonConvertingCopy(void* p0, void* p1, void* p2, const void* p3) {
    using Fn = void (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EF5CU)));
    target(p0, p1, p2, p3);
}

// RVA 0x7F160; ?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetDisplaySurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F160U)));
    return target(self, p0);
}

// RVA 0x7F240; ?SetGamma@CDXGIOutput@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetGamma(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F240U)));
    return target(self, p0);
}

// RVA 0x7F330; ?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetGammaControl(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F330U)));
    return target(self, p0);
}

// RVA 0x7F4E0; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7F4E0; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7F4E0; ?SetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7F500; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory8@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory8__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F500U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7F500; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___489697e8e60145c9(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F500U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7F500; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___eda45c36a695d888(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F500U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7F730; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___96ab26afe3a2fe34(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F730U)));
    return target(self, p0, p1);
}

// RVA 0x7F730; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___b25c83b6edb1088b(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F730U)));
    return target(self, p0, p1);
}

// RVA 0x7F760; ?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_TakeOwnership(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F760U)));
    return target(self, p0, p1);
}

// RVA 0x7F860; ?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ; PDB internal.
inline void CSourceBitsExistingDXGISurface_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F860U)));
    target(self);
}

// RVA 0x7F954; ?gammaToLinear@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_gammaToLinear(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F954U)));
    return target(p0);
}

// RVA 0x7F990; ?linearToGamma@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_linearToGamma(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F990U)));
    return target(p0);
}

// RVA 0x7FA8C; ?toFloat32_AsUINT32Bits@float16@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t float16_toFloat32_AsUINT32Bits(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FA8CU)));
    return target(self);
}

// RVA 0x825E4; ??4?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@QEAAAEAV012@AEBV012@@Z; PDB internal.
[[nodiscard]] inline void* ComPtr_struct_IDCompositionDevice__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x825E4U)));
    return target(self, p0);
}

// RVA 0x825E4; ??4?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAAAEAV012@AEBV012@@Z; PDB internal.
[[nodiscard]] inline void* ComPtr_struct_IDCompositionVisual__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x825E4U)));
    return target(self, p0);
}

// RVA 0x826D8; ??4?$com_ptr@UIRestrictedErrorInfo@impl@winrt@@@winrt@@QEAAAEAU01@$$QEAU01@@Z; PDB internal.
[[nodiscard]] inline void* com_ptr_struct_winrt__impl__IRestrictedErrorInfo__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x826D8U)));
    return target(self, p0);
}

// RVA 0x826D8; ??4IUnknown@Foundation@Windows@winrt@@QEAAAEAU0123@$$QEAU0123@@Z; PDB internal.
[[nodiscard]] inline void* IUnknown_operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x826D8U)));
    return target(self, p0);
}

// RVA 0x82754; ??RAsyncActionCompletedHandler@Foundation@Windows@winrt@@QEBA@AEBUIAsyncAction@123@AEBW4AsyncStatus@123@@Z; PDB internal.
inline void AsyncActionCompletedHandler_operator(const void* self, const void* p0, const void* p1) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82754U)));
    target(self, p0, p1);
}

// RVA 0x828FC; ?AddAppCompatPolicy@@YAXPEBGPEBU_EVENT_DESCRIPTOR@@0@Z; PDB internal.
inline void global_AddAppCompatPolicy(const void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x828FCU)));
    target(p0, p1, p2);
}

// RVA 0x82B80; ?AddAppCompatPolicyForModeChangeOnLaunch@@YAXXZ; PDB internal.
inline void global_AddAppCompatPolicyForModeChangeOnLaunch() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82B80U)));
    target();
}

// RVA 0x82CB0; ?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModuleT_class_CModule__AddCommonRGSReplacements(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82CB0U)));
    return target(self, p0);
}

// RVA 0x82CE0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_b6e715c0a46d69a1(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82CE0U)));
    return target(self);
}

// RVA 0x82D00; ?AddRef@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_dc4921c5914f1dac0ac69065375e73ef>@@@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_12ff944ec17c7044(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82D00U)));
    return target(self);
}

// RVA 0x82D90; ?AddRef@?$weak_ref@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82D90U)));
    return target(self);
}

// RVA 0x82DB0; ?AddRef@?$weak_source@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_source_1__1__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82DB0U)));
    return target(self);
}

// RVA 0x82DE0; ?AddRef@?$TComObject@VCD3D12Device@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12Device__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82DE0U)));
    return target(self);
}

// RVA 0x82DE0; ?AddRef@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t marshaler_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82DE0U)));
    return target(self);
}

// RVA 0x82DF4; ?ApplyModeChangeOnLaunch@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ApplyModeChangeOnLaunch(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82DF4U)));
    return target(self);
}

// RVA 0x82F90; ?ApplyModeChangeOnLaunchPreference@CModule@@QEAAXAEAW4ModeChangeOnLaunchType@@@Z; PDB internal.
inline void CModule_ApplyModeChangeOnLaunchPreference(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F90U)));
    target(self, p0);
}

// RVA 0x83030; ?AtlCallTermFunc@ATL@@YAXPEAU_ATL_MODULE70@1@@Z; PDB internal.
inline void ATL_AtlCallTermFunc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83030U)));
    target(self, p0);
}

// RVA 0x830B0; ?Attach@?$CComPtrBase@UID3D12CommandQueue@@@ATL@@QEAAXPEAUID3D12CommandQueue@@@Z; PDB internal.
inline void CComPtrBase_struct_ID3D12CommandQueue__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x830B0U)));
    target(self, p0);
}

// RVA 0x830B0; ?Attach@?$CComPtrBase@UID3D12Fence@@@ATL@@QEAAXPEAUID3D12Fence@@@Z; PDB internal.
inline void CComPtrBase_struct_ID3D12Fence__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x830B0U)));
    target(self, p0);
}

// RVA 0x830B0; ?Attach@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CComPtrBase_struct_IDXGIResource__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x830B0U)));
    target(self, p0);
}

// RVA 0x830B0; ?Attach@?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAAXPEAUIDCompositionVisual@@@Z; PDB internal.
inline void ComPtr_struct_IDCompositionVisual__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x830B0U)));
    target(self, p0);
}

// RVA 0x830EC; ?CanCastTo@?$ImplementsHelper@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00U?$ImplementsMarker@VFtmBase@WRL@Microsoft@@@Details@23@@Details@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAXPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microso_dadeffe4ccc32605(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x830ECU)));
    return target(self, p0, p1, p2);
}

// RVA 0x832A4; ?ClearResolutionFilterQuirks@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ClearResolutionFilterQuirks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x832A4U)));
    return target(self);
}

// RVA 0x83340; ?CompatShimExists@CModule@@AEAA_NPEBD@Z; PDB internal.
[[nodiscard]] inline bool CModule_CompatShimExists(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83340U)));
    return target(self, p0);
}

// RVA 0x833B0; ?CompatShimLoggingEnabled@CModule@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_CompatShimLoggingEnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x833B0U)));
    return target(self);
}

// RVA 0x834FC; ?ConfigureRelativeSize@DCompositionInfo@CLazyModule@@CAJPEAUIVisual@Composition@UI@Windows@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_ConfigureRelativeSize(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x834FCU)));
    return target(p0);
}

// RVA 0x835C8; ?CreateReference@HStringReference@Wrappers@WRL@Microsoft@@AEAAXPEBGII@Z; PDB internal.
inline void HStringReference_CreateReference(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x835C8U)));
    target(self, p0, p1, p2);
}

// RVA 0x83620; ?D3DKMTCacheHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTCacheHybridQueryValue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83620U)));
    return target(self, p0);
}

// RVA 0x83660; ?D3DKMTGetCachedHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTGetCachedHybridQueryValue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83660U)));
    return target(self, p0);
}

// RVA 0x836A0; ?D3DKMTQueryAdapterInfo@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTQueryAdapterInfo(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x836A0U)));
    return target(self, p0);
}

// RVA 0x836E0; ?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z; PE export.
inline void global_DXGIDumpJournal(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x836E0U)));
    target(p0);
}

// RVA 0x83760; ?DXGIGetDebugInterface1Impl@@YAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DXGIGetDebugInterface1Impl(std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83760U)));
    return target(p0, p1, p2);
}

// RVA 0x83830; ?DXGIOutputMessage@@YAXP6AXPEBD@ZIKKPEAX0@Z; PDB internal.
inline void global_DXGIOutputMessage(const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, const void* p5) {
    using Fn = void (*)(const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83830U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x83934; ?DestroySprite@DCompositionInfo@CLazyModule@@AEAAX_N@Z; PDB internal.
inline void DCompositionInfo_DestroySprite(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83934U)));
    target(self, p0);
}

// RVA 0x839F0; ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x839F0U)));
    return target(self, p0);
}

// RVA 0x83A20; ?DisconnectObject@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83A20U)));
    return target(self, p0);
}

// RVA 0x83A44; ?DoModeChangeOnLaunch@@YA_NPEAUCompatShimModeChangeInfo@@@Z; PDB internal.
[[nodiscard]] inline bool global_DoModeChangeOnLaunch(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83A44U)));
    return target(p0);
}

// RVA 0x83CCC; ?ETWWrite@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83CCCU)));
    target(self);
}

// RVA 0x84078; ?EnsureDxDbMetadata@CModule@@QEAAXXZ; PDB internal.
inline void CModule_EnsureDxDbMetadata(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84078U)));
    target(self);
}

// RVA 0x84128; ?EnsurePackageRegistered@@YAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EnsurePackageRegistered(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84128U)));
    return target(p0);
}

// RVA 0x842CC; ?EnsureSprite@DCompositionInfo@CLazyModule@@AEAAJ_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_EnsureSprite(void* self, bool p0) {
    using Fn = std::int32_t (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x842CCU)));
    return target(self, p0);
}

// RVA 0x84474; ?EnsureStackSnapshot@?$DelegateTraits@$0?0@WRL@Microsoft@@SAXJ@Z; PDB internal.
inline void DelegateTraits_-1__EnsureStackSnapshot(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84474U)));
    target(p0);
}

// RVA 0x84540; ?FindAutoSRPackageInfo@@YAJPEADPEA_KPEAUPACKAGE_VERSION@@PEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindAutoSRPackageInfo(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84540U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x84694; ?FindPackagePathAndInfo@@YAJPEBGPEADPEA_KPEAUPACKAGE_VERSION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindPackagePathAndInfo(const void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84694U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x84B04; ?GetBufferUpgradeNotificationShown@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_GetBufferUpgradeNotificationShown(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84B04U)));
    return target(self);
}

// RVA 0x865C8; ?GetExtensionProperties@@YAJPEBDPEAUDIRECTSR_EXT_PROPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetExtensionProperties(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x865C8U)));
    return target(p0, p1);
}

// RVA 0x86670; ?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_GetGITPtr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86670U)));
    return target(self, p0);
}

// RVA 0x86720; ?GetLockCount@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_GetLockCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86720U)));
    return target(self);
}

// RVA 0x86730; ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86730U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x86790; ?GetMarshalSizeMax@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@PEAXI3IPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86790U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x869E4; ?GetSwapChainByCompositionSurface@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAX@Z; PDB internal.
[[nodiscard]] inline void* CLazyModule_GetSwapChainByCompositionSurface(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x869E4U)));
    return target(self, p0);
}

// RVA 0x86A64; ?GetTargetForModeChangePref@@YAJIPEAH00@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTargetForModeChangePref(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86A64U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x873F0; ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x873F0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x87450; ?GetUnmarshalClass@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@PEAXI3IPEAU74@@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87450U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x874B0; ?GetWeakReference@?$weak_source@$00$00@impl@winrt@@UEAAHPEAPEAUIWeakReference@23@@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_source_1__1__GetWeakReference(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x874B0U)));
    return target(self, p0);
}

// RVA 0x874F0; ?HasAnyHdrOutputPaths@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_HasAnyHdrOutputPaths() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x874F0U)));
    return target();
}

// RVA 0x87964; ?InitPresentEffectsDeviceApplicability@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsDeviceApplicability(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87964U)));
    target(self);
}

// RVA 0x87A64; ?InitPresentEffectsPackageVersion@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsPackageVersion(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87A64U)));
    target(self);
}

// RVA 0x87E20; ?Invoke@?$delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_dc4921c5914f1dac0ac69065375e73ef>@@@impl@winrt@@UEAAHPEAXH@Z; PDB internal.
[[nodiscard]] inline std::int32_t delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHandler__class__84ed33ee6f4e5723(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87E20U)));
    return target(self, p0, p1);
}

// RVA 0x87E90; ?IsAdapterBlocked@CDriverBlockList@@QEAA_NAEBUSAdapterDesc@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_IsAdapterBlocked(void* self, const void* p0, void* p1) {
    using Fn = bool (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87E90U)));
    return target(self, p0, p1);
}

// RVA 0x881C4; ?IsForceComposeDx11Enabled@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsForceComposeDx11Enabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x881C4U)));
    return target(self);
}

// RVA 0x881F4; ?IsPluggedIn@CModule@@QEAAEXZ; PDB internal.
[[nodiscard]] inline std::uint8_t CModule_IsPluggedIn(void* self) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x881F4U)));
    return target(self);
}

// RVA 0x88248; ?IsPresentEffectsBlocked@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsPresentEffectsBlocked(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88248U)));
    return target(self);
}

// RVA 0x885C4; ?IsSelfhostModeEnabled@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsSelfhostModeEnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x885C4U)));
    return target(self);
}

// RVA 0x8865C; ?IsUwpApp@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsUwpApp(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8865CU)));
    return target(self);
}

// RVA 0x886C0; ?LoadEffects@CModule@@QEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CModule_LoadEffects(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x886C0U)));
    return target(self, p0);
}

// RVA 0x88B70; ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88B70U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x88BD0; ?MarshalInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAXAEBUguid@4@2I2I@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88BD0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x88D40; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_1a54307806944dfa(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88D40U)));
    return target(self, p0, p1);
}

// RVA 0x88DE0; ?QueryInterface@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_dc4921c5914f1dac0ac69065375e73ef>@@@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_5bbed5ea2dd48bef(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88DE0U)));
    return target(self, p0, p1);
}

// RVA 0x88F50; ?QueryInterface@?$weak_ref@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_ref_1__1__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88F50U)));
    return target(self, p0, p1);
}

// RVA 0x88FF0; ?QueryInterface@?$weak_source@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_source_1__1__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88FF0U)));
    return target(self, p0, p1);
}

// RVA 0x89050; ?QueryInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89050U)));
    return target(self, p0, p1);
}

// RVA 0x8908C; ?ReapplyLaunchMode@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ReapplyLaunchMode(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8908CU)));
    return target(self);
}

// RVA 0x890D8; ?RegisterDetourCall@CModule@@QEAAXAEBUDetourCallInfo@@@Z; PDB internal.
inline void CModule_RegisterDetourCall(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x890D8U)));
    target(self, p0);
}

// RVA 0x891A0; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_c15dc4ec3f986276(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891A0U)));
    return target(self);
}

// RVA 0x89210; ?Release@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_dc4921c5914f1dac0ac69065375e73ef>@@@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_00c195c5b68ba625(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89210U)));
    return target(self);
}

// RVA 0x892E0; ?Release@?$weak_ref@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x892E0U)));
    return target(self);
}

// RVA 0x89330; ?Release@?$weak_source@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_source_1__1__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89330U)));
    return target(self);
}

// RVA 0x89360; ?Release@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t marshaler_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89360U)));
    return target(self);
}

// RVA 0x893B0; ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x893B0U)));
    return target(self, p0);
}

// RVA 0x893E0; ?ReleaseMarshalData@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x893E0U)));
    return target(self, p0);
}

// RVA 0x89404; ?RemoveAllComposition@DCompositionInfo@CLazyModule@@QEAAXXZ; PDB internal.
inline void DCompositionInfo_RemoveAllComposition(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89404U)));
    target(self);
}

// RVA 0x894E0; ?RemoveAppCompatPolicy@@YAXPEAPEBGIPEBG@Z; PDB internal.
inline void global_RemoveAppCompatPolicy(const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x894E0U)));
    target(p0, p1, p2);
}

// RVA 0x89794; ?RemoveComposition@DCompositionInfo@CLazyModule@@QEAAJ_NPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_RemoveComposition(void* self, bool p0, void* p1) {
    using Fn = std::int32_t (*)(void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89794U)));
    return target(self, p0, p1);
}

// RVA 0x89E00; ?Resolve@?$weak_ref@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_ref_1__1__Resolve(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89E00U)));
    return target(self, p0, p1);
}

// RVA 0x89E4C; ?RestoreOriginalMode@CModule@@QEAAXXZ; PDB internal.
inline void CModule_RestoreOriginalMode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89E4CU)));
    target(self);
}

// RVA 0x89E88; ?SetBufferUpgradeNotificationShown@CModule@@QEAAX_N@Z; PDB internal.
inline void CModule_SetBufferUpgradeNotificationShown(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89E88U)));
    target(self, p0);
}

// RVA 0x89EE0; ?SetSwapChain@DCompositionInfo@CLazyModule@@AEAAJPEBVCDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_SetSwapChain(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89EE0U)));
    return target(self, p0);
}

// RVA 0x8A0E0; ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A0E0U)));
    return target(self);
}

// RVA 0x8A0E0; ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@MEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A0E0U)));
    return target(self);
}

// RVA 0x8A0EC; ?ShouldShowNotification@CModule@@QEAA_NKK@Z; PDB internal.
[[nodiscard]] inline bool CModule_ShouldShowNotification(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = bool (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A0ECU)));
    return target(self, p0, p1);
}

// RVA 0x8A244; ?ShowNotification@CModule@@QEAAXK@Z; PDB internal.
inline void CModule_ShowNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A244U)));
    target(self, p0);
}

// RVA 0x8A700; ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A700U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8A730; ?UnmarshalInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAXAEBUguid@4@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A730U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8A764; ?UpdateComposition@DCompositionInfo@CLazyModule@@QEAAJPEBVCDXGISwapChain@@PEAUHWND__@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_UpdateComposition(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A764U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8ADA4; ?UpdateGlobalDCompositionInfo@CLazyModule@@QEAAXPEBVCDXGISwapChain@@@Z; PDB internal.
inline void CLazyModule_UpdateGlobalDCompositionInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8ADA4U)));
    target(self, p0);
}

// RVA 0x8B3A0; ?UpdateHMDEmulationStatus@@YAJ_N@Z; PE export.
[[nodiscard]] inline std::int32_t global_UpdateHMDEmulationStatus(bool p0) {
    using Fn = std::int32_t (*)(bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B3A0U)));
    return target(p0);
}

// RVA 0x8B408; ?UpdateSystemPowerStatus@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_UpdateSystemPowerStatus(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B408U)));
    return target(self);
}

// RVA 0x8B470; ?WindowedSwapEffectUpgradeWriteApplicableFlag@CModule@@QEAAXXZ; PDB internal.
inline void CModule_WindowedSwapEffectUpgradeWriteApplicableFlag(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B470U)));
    target(self);
}

// RVA 0x8CA44; ?decrement_reference@implements_delegate_base@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_decrement_reference(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CA44U)));
    return target(self);
}

// RVA 0x8CA50; ?decrement_strong@?$weak_ref@$00$00@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__decrement_strong(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CA50U)));
    return target(self);
}

// RVA 0x8CA80; ?fallback_submit_threadpool_callback@impl@winrt@@YAXPEAX0@Z; PDB internal.
inline void impl_fallback_submit_threadpool_callback(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CA80U)));
    target(self, p0, p1);
}

// RVA 0x8CEE4; ?increment_reference@implements_delegate_base@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_increment_reference(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CEE4U)));
    return target(self);
}

// RVA 0x8CF20; ?make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@12@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_make_marshaler(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CF20U)));
    return target(self, p0, p1);
}

// RVA 0x8D284; ?query_interface@implements_delegate_base@impl@winrt@@QEAAIAEBUguid@3@PEAPEAXPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@23@0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_query_interface(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D284U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x8D450; ?report_failed_invoke@impl@winrt@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool impl_report_failed_invoke(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D450U)));
    return target(self);
}

// RVA 0x8D580; ?resume_apartment_callback@impl@winrt@@YAHPEAUcom_callback_args@12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_resume_apartment_callback(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D580U)));
    return target(self, p0);
}

// RVA 0x8D6A0; ?resume_background_callback@impl@winrt@@YAXPEAX0@Z; PDB internal.
inline void impl_resume_background_callback(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D6A0U)));
    target(self, p0, p1);
}

// RVA 0x8DAAC; ?unconditional_release_ref@?$com_ptr@U?$weak_ref@$00$00@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__weak_ref_1__1____unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DAACU)));
    target(self);
}

// RVA 0x904A8; ??R<lambda_3064d8def775c34a153ac9d1100e8714>@@QEBA@AEBUIDisplayMuxAppPreferenceFactory2@Internal@Display@Devices@Windows@winrt@@@Z; PDB internal.
inline void lambda_3064d8def775c34a153ac9d1100e8714__operator(const void* self, const void* p0) {
    using Fn = void (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x904A8U)));
    target(self, p0);
}

// RVA 0x90500; ??R<lambda_5a9d584c5c1711b0b2473a68e2a5f072>@@QEBA@XZ; PDB internal.
inline void lambda_5a9d584c5c1711b0b2473a68e2a5f072__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90500U)));
    target(self);
}

// RVA 0x90A90; ??R<lambda_930bbcfd942319ce1be20bd9a1fa45c9>@@QEBA@AEBUIDisplayMuxAppPreferenceFactory@Internal@Display@Devices@Windows@winrt@@@Z; PDB internal.
inline void lambda_930bbcfd942319ce1be20bd9a1fa45c9__operator(const void* self, const void* p0) {
    using Fn = void (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90A90U)));
    target(self, p0);
}

// RVA 0x90E10; ?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90E10U)));
    return target(self);
}

// RVA 0x91034; ?CheckOcclusion@CDXGIFactory@@SAJPEAUHWND__@@0PEA_N1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CheckOcclusion(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91034U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x914C0; ?CloseAdapters@CDXGIFactory@@AEAAXAEAU_D3DKMT_ENUMADAPTERS2@@P6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z; PDB internal.
inline void CDXGIFactory_CloseAdapters(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x914C0U)));
    target(self, p0, p1);
}

// RVA 0x91530; ?CreateExclusiveWindowlessSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateExclusiveWindowlessSwapChain(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91530U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x917B8; ?CreateIndirectSwapChainWithLockOwnerImpl@CDXGIFactory@@AEAAJPEAUILockOwner@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateIndirectSwapChainWithLockOwnerImpl(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x917B8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x919D8; ?CreateOutputFromHandle@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAXPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateOutputFromHandle(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x919D8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x91C20; ?CreateSwapChainDDAFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAXPEAPEAUIDXGISwapChainDWM1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDDAFromHandle(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91C20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x91CB0; ?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWM(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91CB0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x91DF0; ?CreateSwapChainDWMFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAXPEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWMFromHandle(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91DF0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x91E80; ?CreateSwapChainForComposition1@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC2@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain5@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForComposition1(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91E80U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x91FE0; ?CreateSwapChainForComposition@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForComposition(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91FE0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x92210; ?CreateSwapChainForCompositionImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCompositionImpl(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92210U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x92310; ?CreateSwapChainForCompositionSurfaceHandle1@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC2@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain5@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCompositionSurfaceHandle1(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92310U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x92490; ?CreateSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92490U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x926DC; ?CreateSwapChainForCompositionSurfaceHandleImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCompositionSurfaceHandleImpl(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x926DCU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x927F0; ?CreateSwapChainForCoreWindow1@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC2@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain5@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCoreWindow1(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x927F0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x92960; ?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCoreWindow(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92960U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x92BFC; ?CreateSwapChainForCoreWindowImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@0PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCoreWindowImpl(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92BFCU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x92D10; ?CreateSwapChainForHwnd1@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC2@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain5@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwnd1(void* self, void* p0, void* p1, const void* p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92D10U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x92F00; ?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBXPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapPoolInternal(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92F00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x92F20; ?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_DumpObject(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92F20U)));
    return target(self, p0);
}

// RVA 0x93200; ?DumpProducer@CDXGIFactory@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_DumpProducer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93200U)));
    return target(self);
}

// RVA 0x933D0; ?ETWWrite@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x933D0U)));
    target(self);
}

// RVA 0x935F0; ?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumWarpAdapter(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x935F0U)));
    return target(self, p0, p1);
}

// RVA 0x943F0; ?GetCompatShimInfo@CDXGIFactory@@UEAAXPEAUDXGI_COMPATSHIM_INFO@@@Z; PDB internal.
inline void CDXGIFactory_GetCompatShimInfo(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x943F0U)));
    target(self, p0);
}

// RVA 0x944A0; ?GetCreationFlags@CDXGIFactory@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIFactory_GetCreationFlags(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x944A0U)));
    return target(self);
}

// RVA 0x95200; ?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetDFlipOutput(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95200U)));
    return target(self);
}

// RVA 0x95230; ?GetDevice@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95230U)));
    return target(self, p0, p1);
}

// RVA 0x95230; ?GetParent@?QIDXGIIndirectSwapChain@@CDXGIIndirectSwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain__GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95230U)));
    return target(self, p0, p1);
}

// RVA 0x95400; ?GetParent@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95400U)));
    return target(self, p0, p1);
}

// RVA 0x95400; ?GetParent@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95400U)));
    return target(self, p0, p1);
}

// RVA 0x95480; ?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95480U)));
    return target(self, p0, p1, p2);
}

// RVA 0x95530; ?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetSharedResourceAdapterLuid(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95530U)));
    return target(self, p0, p1);
}

// RVA 0x955D0; ?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z; PDB internal.
inline void CDXGIFactory_GetSummaryInfoQueueMessageID(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x955D0U)));
    target(self, p0);
}

// RVA 0x95600; ?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIFactory_GetVidPnSourceId(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95600U)));
    return target(self, p0);
}

// RVA 0x95610; ?Init@CDXGISurfaceDIBSection@@QEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISurfaceDIBSection_Init(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95610U)));
    return target(self, p0, p1);
}

// RVA 0x9572C; ?IsPowerSettingsForcingPowerSavingGpuPreference@CDXGIFactory@@SA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIFactory_IsPowerSettingsForcingPowerSavingGpuPreference() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9572CU)));
    return target();
}

// RVA 0x95780; ?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsWindowedStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95780U)));
    return target(self);
}

// RVA 0x957D0; ?LOEnter@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_LOEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x957D0U)));
    target(self);
}

// RVA 0x957F0; ?LOLeave@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_LOLeave(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x957F0U)));
    target(self);
}

// RVA 0x95810; ?LOTryEnter@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_LOTryEnter(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95810U)));
    return target(self);
}

// RVA 0x95830; ?LoadEffects@CDXGIFactory@@UEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_LoadEffects(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95830U)));
    return target(self, p0);
}

// RVA 0x9583C; ?OnAltEnter@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_OnAltEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9583CU)));
    target(self);
}

// RVA 0x96770; ?QueryInterface@CLockOwner@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CLockOwner_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96770U)));
    return target(self, p0, p1);
}

// RVA 0x96840; ?RegistryAppOnHMDChangedCallback@CDXGIFactory@@SAX_NKPEAX@Z; PDB internal.
inline void CDXGIFactory_RegistryAppOnHMDChangedCallback(bool p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(bool, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96840U)));
    target(p0, p1, p2);
}

// RVA 0x971F0; ?ResetCompatValues@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_ResetCompatValues(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x971F0U)));
    target(self);
}

// RVA 0x97284; ?SampleAdaptersWorker@CDXGIFactory@@AEAAJP6AJPEBU_D3DKMT_CLOSEADAPTER@@@ZP6AJPEBU_D3DKMT_ENUMADAPTERS2@@@ZP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZP6AJPEAU_D3DKMT_ISFEATUREENABLED@@@ZPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SampleAdaptersWorker(void* self, const void* p0, const void* p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97284U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x978C0; ?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x978C0U)));
    return target(self, p0, p1);
}

// RVA 0x97944; ?SetSingleAdapterHybridModeInitial@CDXGIFactory@@AEAAXAEAUSAdapterDesc@@P6AJPEAU_D3DKMT_ISFEATUREENABLED@@@Z@Z; PDB internal.
inline void CDXGIFactory_SetSingleAdapterHybridModeInitial(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97944U)));
    target(self, p0, p1);
}

// RVA 0x97B18; ?Signal12@EffectsInfo@CDXGISwapChain@@QEAAXPEAUID3D12CommandQueue@@@Z; PDB internal.
inline void EffectsInfo_Signal12(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97B18U)));
    target(self, p0);
}

// RVA 0x97DF8; ?TryApplyPreference@?$consume_Windows_Devices_Display_Internal_IDisplayMuxAppPreference@UIDisplayMuxAppPreference@Internal@Display@Devices@Windows@winrt@@@impl@winrt@@QEBA@XZ; PDB internal.
inline void consume_Windows_Devices_Display_Internal_IDisplayMuxAppPreference_struct_winrt__a28cf32faf704ee3(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97DF8U)));
    target(self);
}

// RVA 0x97E50; ?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97E50U)));
    return target(self);
}

// RVA 0x98340; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory8@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory8___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98340U)));
    return target();
}

// RVA 0x98350; ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98350U)));
    return target();
}

// RVA 0x98BEC; ?unconditional_release_ref@?$com_ptr@UIApartmentShutdown@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_IApartmentShutdown__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98BECU)));
    target(self);
}

// RVA 0x98CE0; ??$?RAEAUansistring_tag@tson@@@output_archive@tson@@QEAAAEAV01@AEAUansistring_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__ansistring_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98CE0U)));
    return target(self, p0);
}

// RVA 0x98D40; ??$?RAEAUstring_tag@tson@@@output_archive@tson@@QEAAAEAV01@AEAUstring_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__string_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98D40U)));
    return target(self, p0);
}

// RVA 0x98DA0; ??$?RUsize_tag@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAUsize_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__size_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98DA0U)));
    return target(self, p0);
}

// RVA 0x98DEC; ??$?RV?$nvp@AEAE@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@AEAE@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_unsigned_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98DECU)));
    return target(self, p0);
}

// RVA 0x98E40; ??$?RV?$nvp@Uansistring_tag@tson@@@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@Uansistring_tag@tson@@@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_struct_tson__ansistring_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98E40U)));
    return target(self, p0);
}

// RVA 0x99128; ??$process@AEAU_tip_DxgiEffectsTipTest@DxgiTipTests@@@input_archive@tson@@AEAAXAEAU_tip_DxgiEffectsTipTest@DxgiTipTests@@@Z; PDB internal.
inline void input_archive_process_struct_DxgiTipTests___tip_DxgiEffectsTipTest(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99128U)));
    target(self, p0);
}

// RVA 0x991F4; ??$process@V?$nvp@AEAG@tson@@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAG@1@@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_unsigned_short(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x991F4U)));
    target(self, p0);
}

// RVA 0x99250; ??$process@V?$nvp@AEAJ@tson@@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAJ@1@@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_long(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99250U)));
    target(self, p0);
}

// RVA 0x992A8; ??$process@V?$nvp@AEAUansistring_tag@tson@@@tson@@V?$nvp@AEAI@2@V?$nvp@AEAUstring_tag@tson@@@2@V12@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAUansistring_tag@tson@@@1@$$QEAV?$nvp@AEAI@1@$$QEAV?$nvp@AEAUstring_tag@tson@@@1@0@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_struct_tson__ansistring_tag_____class_ts_1ee86250abd8b594(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x992A8U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x99468; ??$push_back@E@write_buffer@tson@@QEAA_NAEBE@Z; PDB internal.
[[nodiscard]] inline bool write_buffer_push_back_unsigned_char(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99468U)));
    return target(self, p0);
}

// RVA 0x99468; ??$push_back@W4archive_marker@details@tson@@@write_buffer@tson@@QEAA_NAEBW4archive_marker@details@1@@Z; PDB internal.
[[nodiscard]] inline bool write_buffer_push_back_enum_tson__details__archive_marker(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99468U)));
    return target(self, p0);
}

// RVA 0x99DCC; ?AddAppCompatHighDPIAwareRegKey@@YAXXZ; PDB internal.
inline void global_AddAppCompatHighDPIAwareRegKey() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99DCCU)));
    target();
}

// RVA 0x99E20; ?AddUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_AddUseBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99E20U)));
    target(p0);
}

// RVA 0x99EC0; ?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckMultiplaneOverlaySupport(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99EC0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x99EE0; ?CreateEffectsD3D12DeviceAndQueue@CDXGISwapChain@@AEAAJAEAUEffectsInfo@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateEffectsD3D12DeviceAndQueue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99EE0U)));
    return target(self, p0);
}

// RVA 0x9A5C4; ?CreateFocusProxyWindow@CDXGISwapChain@@QEAAXAEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_CreateFocusProxyWindow(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A5C4U)));
    target(self, p0);
}

// RVA 0x9A6CC; ?CreateFullscreenProxy@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateFullscreenProxy(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A6CCU)));
    target(self, p0);
}

// RVA 0x9A82C; ?CreateHybridFSSurfaces@CDXGISwapChain@@AEAAJIIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateHybridFSSurfaces(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A82CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x9AEA0; ?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z; PDB internal.
inline void CDXGISwapChain_EmulateXBOXBehavior(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AEA0U)));
    target(self, p0);
}

// RVA 0x9AEB4; ?EnsureInternalQueue@EffectsInfo@CDXGISwapChain@@QEAAJPEAVCD3D12Device@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t EffectsInfo_EnsureInternalQueue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AEB4U)));
    return target(self, p0);
}

// RVA 0x9B098; ?FLOAT_to_SRGB@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_FLOAT_to_SRGB(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B098U)));
    return target(p0);
}

// RVA 0x9B0E0; ?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetBackgroundColor(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B0E0U)));
    return target(self, p0);
}

// RVA 0x9B160; ?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z; PDB internal.
inline void CDXGISwapChain_GetBufferLayoutInfoTest(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B160U)));
    target(self, p0);
}

// RVA 0x9B510; ?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCoreWindow(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B510U)));
    return target(self, p0, p1);
}

// RVA 0x9B720; ?GetDesc2@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B720U)));
    return target(self, p0);
}

// RVA 0x9B880; ?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsPartner(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B880U)));
    return target(self, p0);
}

// RVA 0x9B8C0; ?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsTest(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B8C0U)));
    return target(self, p0);
}

// RVA 0x9B900; ?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z; PDB internal.
inline void CD3D12Device_GetHardwareProtectionCaps(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B900U)));
    target(self, p0, p1);
}

// RVA 0x9B920; ?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMatrixTransform(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B920U)));
    return target(self, p0);
}

// RVA 0x9BAA8; ?GetMonitorRect@CDXGISwapChain@@IEBAHPEAUHWND__@@PEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMonitorRect(const void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BAA8U)));
    return target(self, p0, p1);
}

// RVA 0x9BBF0; ?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BBF0U)));
    return target(self, p0, p1);
}

// RVA 0x9BC10; ?GetPresentationEffectsInfo@CDXGISwapChain@@UEAAXPEAUDXGI_PRESENT_EFFECTS_INFO@@@Z; PDB internal.
inline void CDXGISwapChain_GetPresentationEffectsInfo(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BC10U)));
    target(self, p0);
}

// RVA 0x9BCB0; ?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetRestrictToOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BCB0U)));
    return target(self, p0);
}

// RVA 0x9BCF0; ?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetRotation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BCF0U)));
    return target(self, p0);
}

// RVA 0x9BDD0; ?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetSourceRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BDD0U)));
    return target(self, p0);
}

// RVA 0x9BE90; ?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetSourceSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BE90U)));
    return target(self, p0, p1);
}

// RVA 0x9C030; ?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_HasProxyFrontBufferSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C030U)));
    return target(self);
}

// RVA 0x9C044; ?InternalUCQueryInterface@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@ATL@@KAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InternalUCQueryInterface(void* p0, const void* p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C044U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x9C144; ?IsIndirectUsingPrimaries@CDXGISwapChain@@AEAA_NPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsIndirectUsingPrimaries(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C144U)));
    return target(self, p0);
}

// RVA 0x9C210; ?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_IsTemporaryMonoSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C210U)));
    return target(self);
}

// RVA 0x9C370; ?OnSettingsChanged@CDXGISwapChain@@QEAAXPEAUDX_DATABASE_SETTING_CHANGE_PAYLOAD@@_N@Z; PDB internal.
inline void CDXGISwapChain_OnSettingsChanged(void* self, void* p0, bool p1) {
    using Fn = void (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C370U)));
    target(self, p0, p1);
}

// RVA 0x9C630; ?OpenResourceFor11On12@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@AEAU?$unique_usecntptr@UIDXGIResource@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_OpenResourceFor11On12(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C630U)));
    return target(self, p0, p1);
}

// RVA 0x9C780; ?PowerNotificationCallback@CDXGISwapChain@@CAKPEAXK0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_PowerNotificationCallback(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C780U)));
    return target(p0, p1, p2);
}

// RVA 0x9C79C; ?PrepUser@CPrepWin32Sentinel@CDXGISwapChain@@AEAAJAEBUDXGI_OUTPUT_DESC@@PEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPrepWin32Sentinel_PrepUser(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C79CU)));
    return target(self, p0, p1);
}

// RVA 0x9CA60; ?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CA60U)));
    return target(self, p0, p1);
}

// RVA 0x9CA7C; ?ReCreateSwapchainBufferForProtection@CDXGISwapChain@@IEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ReCreateSwapchainBufferForProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CA7CU)));
    return target(self, p0);
}

// RVA 0x9CCC4; ?RegisterPowerNotificationCallback@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_RegisterPowerNotificationCallback(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CCC4U)));
    target(self);
}

// RVA 0x9CE90; ?Release@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@AEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___30f933aee1d8adac(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CE90U)));
    return target(self);
}

// RVA 0x9D6E0; ?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_ResolveSharedResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D6E0U)));
    target(self, p0);
}

// RVA 0x9D6F0; ?RestoreDesktopMode@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@@Z; PDB internal.
inline void CPrepWin32Sentinel_RestoreDesktopMode(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D6F0U)));
    target(self, p0);
}

// RVA 0x9D7F4; ?SetEffectsPassthrough@CDXGISwapChain@@AEAAX_N@Z; PDB internal.
inline void CDXGISwapChain_SetEffectsPassthrough(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D7F4U)));
    target(self, p0);
}

// RVA 0x9D890; ?SetSourceSize@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetSourceSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D890U)));
    return target(self, p0, p1);
}

// RVA 0x9D9D8; ?ShouldForceCompose@CDXGISwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_ShouldForceCompose(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D9D8U)));
    return target(self);
}

// RVA 0x9DA48; ?ShowNotification@CDXGISwapChain@@AEAAXK@Z; PDB internal.
inline void CDXGISwapChain_ShowNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DA48U)));
    target(self, p0);
}

// RVA 0x9DC20; ?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DC20U)));
    target(self);
}

// RVA 0x9DC40; ?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DC40U)));
    target(self);
}

// RVA 0x9DC60; ?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DC60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9DC90; ?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DC90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9DCB4; ?UnregisterSettingsChangedCallbacks@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_UnregisterSettingsChangedCallbacks(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DCB4U)));
    target(self);
}

// RVA 0x9DDB4; ?UpdateAppStatus@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_UpdateAppStatus(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DDB4U)));
    target(self);
}

// RVA 0x9DF48; ?UpdateEmulatedFrameStatistics@CDXGISwapChain@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_UpdateEmulatedFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DF48U)));
    return target(self, p0);
}

// RVA 0x9E91C; ?advance@read_buffer@tson@@QEAAPEAEXZ; PDB internal.
[[nodiscard]] inline void* read_buffer_advance(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E91CU)));
    return target(self);
}

// RVA 0x9E970; ?clear@?$vector_nothrow@Utest_flag@tip2@@@tip2@@QEAAXXZ; PDB internal.
inline void vector_nothrow_struct_tip2__test_flag__clear(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E970U)));
    target(self);
}

// RVA 0x9EC40; ?deserialize@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXAEAVinput_archive@tson@@@Z; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___866ae4adfac5016a(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EC40U)));
    target(self, p0);
}

// RVA 0x9EC60; ?end_update@?$shared_data@$0A@$0A@$0A@@details@tip2@@AEAAXXZ; PDB internal.
inline void shared_data_0__0__0__end_update(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EC60U)));
    target(self);
}

// RVA 0x9EE70; ?evaluate@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXXZ; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___dcb62e8091e7a718(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EE70U)));
    target(self);
}

// RVA 0x9EE84; ?evaluate@_tip_DxgiEffectsTipTest@DxgiTipTests@@QEAAXXZ; PDB internal.
inline void tip_DxgiEffectsTipTest_evaluate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EE84U)));
    target(self);
}

// RVA 0x9F28C; ?evaluate_flags@details@tip2@@YA_NAEBVtest_state@2@PEBUtest_requirement@2@11@Z; PDB internal.
[[nodiscard]] inline bool details_evaluate_flags(void* self, const void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = bool (*)(void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F28CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x9F34C; ?find_flags_match@details@tip2@@YAPEBUtest_requirement@2@AEBVtest_state@2@PEBU32@_N@Z; PDB internal.
[[nodiscard]] inline const void* details_find_flags_match(void* self, const void* p0, const void* p1, bool p2) {
    using Fn = const void* (*)(void*, const void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F34CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x9F398; ?finish@output_archive@tson@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_archive_finish(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F398U)));
    return target(self);
}

// RVA 0x9F44C; ?finishNode@output_archive@tson@@QEAAXXZ; PDB internal.
inline void output_archive_finishNode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F44CU)));
    target(self);
}

// RVA 0x9F640; ?reason_string@details@tip2@@YAPEBDPEBD@Z; PDB internal.
[[nodiscard]] inline const void* details_reason_string(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F640U)));
    return target(self, p0);
}

// RVA 0x9F798; ?save_nothrow@tson@@YAXAEAVoutput_archive@1@AEAUtest_flag@tip2@@@Z; PDB internal.
inline void tson_save_nothrow(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F798U)));
    target(self, p0, p1);
}

// RVA 0x9FD18; ?search@input_archive@tson@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_archive_search(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FD18U)));
    return target(self);
}

// RVA 0xA026C; ?startNode@output_archive@tson@@QEAAXXZ; PDB internal.
inline void output_archive_startNode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA026CU)));
    target(self);
}

// RVA 0xA02AC; ?top@?$stack@W4node_type@output_archive@tson@@@details@tson@@QEAAAEAW4node_type@output_archive@3@XZ; PDB internal.
[[nodiscard]] inline void* stack_enum_tson__output_archive__node_type__top(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA02ACU)));
    return target(self);
}

// RVA 0xA02CC; ?write_name@output_archive@tson@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_archive_write_name(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA02CCU)));
    return target(self, p0);
}

// RVA 0xA0910; ?ApplySwapChainCreationStateFullScreen@CDXGISwapChainApplicationClass@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainApplicationClass_ApplySwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0910U)));
    return target(self, p0);
}

// RVA 0xA0AF0; ?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0AF0U)));
    return target(self, p0);
}

// RVA 0xA0B20; ?GetCompositionSurface@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0B20U)));
    return target(self, p0);
}

// RVA 0xA0B40; ?GetLogicalSurfaceHandle@CDXGISwapChainDWMLegacy@@UEAAJPEA_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetLogicalSurfaceHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0B40U)));
    return target(self, p0);
}

// RVA 0xA0B60; ?GetParent@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0B60U)));
    return target(self, p0, p1);
}

// RVA 0xA0B80; ?GetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0B80U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA0BA0; ?Present@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_Present(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0BA0U)));
    return target(self, p0, p1);
}

// RVA 0xA0BD0; ?ResizeTarget@CDXGISwapChainDWMLegacy@@UEAAJPEBUDXGI_MODE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_ResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0BD0U)));
    return target(self, p0);
}

// RVA 0xA0BF0; ?SetFrontBufferRenderingMode@CDXGISwapChainDWMLegacy@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0BF0U)));
    return target(self, p0);
}

// RVA 0xA0C10; ?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetHardwareProtection(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0C10U)));
    return target(self, p0);
}

// RVA 0xA0D00; ?SetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetHardwareProtection(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0D00U)));
    return target(self, p0);
}

// RVA 0xA0D60; ?SetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0D60U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA0D80; ?SetPrivateDataInterface@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0D80U)));
    return target(self, p0, p1);
}

// RVA 0xA0DC0; ?SwapBuffers@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SwapBuffers(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0DC0U)));
    return target(self, p0, p1);
}

// RVA 0xA0EB0; ?SwapBuffers@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SwapBuffers(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0EB0U)));
    return target(self, p0, p1);
}

// RVA 0xA0FF8; ?Init@VideoMemoryBudgetModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t VideoMemoryBudgetModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0FF8U)));
    return target(self);
}

// RVA 0xA10C8; ?IsStereoEnabledInternal@StereoModuleData@@SA_NXZ; PDB internal.
[[nodiscard]] inline bool StereoModuleData_IsStereoEnabledInternal() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA10C8U)));
    return target();
}

// RVA 0xA1120; ?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterOcclusionStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1120U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA11E0; ?RegisterStereoStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterStereoStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA11E0U)));
    return target(self, p0, p1);
}

// RVA 0xA1270; ?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z; PDB internal.
inline void CDXGIFactory_RegisterStereoStatusWinRTDisplayPropertiesCB(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1270U)));
    target(self, p0, p1);
}

// RVA 0xA12E0; ?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterStereoStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA12E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA1380; ?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_RegisterVideoMemoryBudgetChangeNotificationEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1380U)));
    return target(self, p0, p1);
}

// RVA 0xA1508; ?RegisterWindowMessageA@NotificationRegistry@@QEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_RegisterWindowMessageA(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1508U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA1560; ?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z; PDB internal.
inline void CDXGIFactory_SetStereoEnabled(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1560U)));
    target(self, p0);
}

// RVA 0xA1760; ?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z; PDB internal.
inline void CDXGIAdapter_UnregisterHardwareContentProtectionTeardownStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1760U)));
    target(self, p0);
}

// RVA 0xA17E0; ?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z; PDB internal.
inline void CDXGIFactory_UnregisterStereoStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA17E0U)));
    target(self, p0);
}

// RVA 0xA1840; ?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_UnregisterStereoStatusWinRTDisplayPropertiesCB(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1840U)));
    target(self);
}

// RVA 0xA1880; ?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z; PDB internal.
inline void CDXGIAdapter_UnregisterVideoMemoryBudgetChangeNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1880U)));
    target(self, p0);
}

// RVA 0xA2350; ?Abandon@CDXGIIndirectSwapChain@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_Abandon(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2350U)));
    return target(self);
}

// RVA 0xA2390; ?AcquireBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K3@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AcquireBuffer12(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2390U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xA24C0; ?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AcquireBuffer(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA24C0U)));
    return target(self, p0, p1);
}

// RVA 0xA25D0; ?AddBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AddBuffer12(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA25D0U)));
    return target(self, p0);
}

// RVA 0xA2770; ?AddBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AddBuffer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2770U)));
    return target(self, p0);
}

// RVA 0xA2944; ?Create@CDXGIIndirectSwapChain@@AEAAXPEBU_SECURITY_ATTRIBUTES@@KPEBGKPEAPEAUIDXGIResource@@PEAXPEAPEAUID3D12Resource@@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_Create(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, void* p4, void* p5, void* p6) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2944U)));
    target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA2F44; ?CreateInstance@?$CComObject@VCDXGILightweightDevice@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGILightweightDevice__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2F44U)));
    return target(p0);
}

// RVA 0xA3244; ?DoesDeviceSupportWddm2@CDXGIIndirectSwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_DoesDeviceSupportWddm2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3244U)));
    return target(self);
}

// RVA 0xA32AC; ?EnsureTextureTableSize@CDXGIIndirectSwapChain@@AEAAJI_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_EnsureTextureTableSize(void* self, std::uint32_t p0, bool p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA32ACU)));
    return target(self, p0, p1);
}

// RVA 0xA3730; ?FindTableSlot12@CDXGIIndirectSwapChain@@AEAA_NPEAUID3D12Resource@@PEAI@Z; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_FindTableSlot12(void* self, void* p0, void* p1) {
    using Fn = bool (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3730U)));
    return target(self, p0, p1);
}

// RVA 0xA3770; ?FindTableSlot@CDXGIIndirectSwapChain@@AEAA_NPEAUIDXGIResource@@PEAI@Z; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_FindTableSlot(void* self, void* p0, void* p1) {
    using Fn = bool (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3770U)));
    return target(self, p0, p1);
}

// RVA 0xA37B0; ?FlushDevice@CDXGIIndirectSwapChain@@AEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_FlushDevice(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA37B0U)));
    target(self);
}

// RVA 0xA383C; ?FreeTableSlot@CDXGIIndirectSwapChain@@AEAAXI@Z; PDB internal.
inline void CDXGIIndirectSwapChain_FreeTableSlot(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA383CU)));
    target(self, p0);
}

// RVA 0xA3B80; ?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGILightweightDevice_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3B80U)));
    return target(self);
}

// RVA 0xA3C30; ?GetHandle@CDXGIIndirectSwapChain@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGIIndirectSwapChain_GetHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3C30U)));
    return target(self);
}

// RVA 0xA3C3C; ?ProcessAcquire@CDXGIIndirectSwapChain@@AEAAJPEAU_D3DKMT_ACQUIRESWAPCHAIN@@PEAIPEAPEAUIDXGIResource@@PEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K5@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ProcessAcquire(void* self, void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3C3CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA4080; ?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGILightweightDevice__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4080U)));
    return target(self, p0, p1);
}

// RVA 0xA40C0; ?ReleaseAndAcquireBuffer12@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K4@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer12(void* self, std::uint32_t p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA40C0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA4290; ?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4290U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA4520; ?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4520U)));
    return target(self, p0, p1);
}

// RVA 0xA4760; ?ReleaseFromSwapChain@CDXGILightweightDevice@@UEAAXXZ; PDB internal.
inline void CDXGILightweightDevice_ReleaseFromSwapChain(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4760U)));
    target(self);
}

// RVA 0xA4800; ?RemoveBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_RemoveBuffer12(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4800U)));
    return target(self, p0);
}

// RVA 0xA4900; ?RemoveBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_RemoveBuffer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4900U)));
    return target(self, p0);
}

// RVA 0xA4A00; ?SetForOutput@CDXGIIndirectSwapChain@@UEAAJIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetForOutput_2(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4A00U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA4A70; ?StopIndirectDisplaySession@CDXGIIndirectSwapChain@@UEAAXPEAUIDXGIOutput@@PEAUIUnknown@@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_StopIndirectDisplaySession(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4A70U)));
    target(self, p0, p1);
}

// RVA 0xA4AF0; ?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4AF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA5208; ?LogCompatShimModeChangeInfo@CDXGITelemetryHelper@@QEAAXAEBUCompatShimModeChangeInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCompatShimModeChangeInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5208U)));
    target(self, p0);
}

// RVA 0xA5368; ?LogCompatString@CDXGITelemetryHelper@@QEAAXPEBD@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCompatString(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5368U)));
    target(self, p0);
}

// RVA 0xA540C; ?LogCreateSwapChainDWMEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChainDWM@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainDWMEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA540CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0xA544C; ?LogCreateSwapChainForCompositionSurfaceHandleEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCompositionSurfaceHandleEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA544CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0xA5B90; ?LogFullscreenPresentInfo@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@AEBUFullscreenPresentInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogFullscreenPresentInfo(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5B90U)));
    target(self, p0, p1);
}

// RVA 0xA6000; ?LogHybridScanOutInfo@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@AEBUHybridScanOutTelemetryInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogHybridScanOutInfo(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6000U)));
    target(self, p0, p1);
}

// RVA 0xA6608; ?LogTakeOwnershipCall@CDXGITelemetryHelper@@QEAAXXZ; PDB internal.
inline void CDXGITelemetryHelper_LogTakeOwnershipCall(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6608U)));
    target(self);
}

// RVA 0xA7400; ?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7400U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA7430; ?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckPresentDurationSupport(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7430U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA7450; ?CreateInstance@?$CUseCountedObject@VCD3D12Fence@@@@SAXAEBUTConstructorArgs@CD3D12Fence@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7450U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xA74E0; ?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAXPEBUDXGI_SURFACE_DESC@@IIII2PEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CreateSurfaceInternal(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, std::uint32_t p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA74E0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0xA7540; ?CreateSurfaceInternalExtended@CD3D12Device@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CreateSurfaceInternalExtended(void* self, void* p0, void* p1, const void* p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7, const void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7540U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0xA7D40; ?Flush@CD3D12Device@@UEAAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_Flush(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7D40U)));
    return target(self, p0);
}

// RVA 0xA7D80; ?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetDesc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7D80U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA7E10; ?GetEvictionPriority@CD3D12Resource@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetEvictionPriority(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7E10U)));
    return target(self, p0);
}

// RVA 0xA7E10; ?GetUsage@CD3D12Resource@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7E10U)));
    return target(self, p0);
}

// RVA 0xA7E30; ?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetGammaCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7E30U)));
    return target(self, p0);
}

// RVA 0xA7E70; ?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetMultiplaneOverlayCaps(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7E70U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA7EC0; ?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetMultiplaneOverlayGroupCaps(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7EC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA7F00; ?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7F00U)));
    return target(self, p0);
}

// RVA 0xA7F20; ?GetSwapChainObject@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetSwapChainObject(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7F20U)));
    return target(self, p0, p1);
}

// RVA 0xA7F40; ?IsXBOX@CD3D12Device@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_IsXBOX(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7F40U)));
    return target(self);
}

// RVA 0xA7FC0; ?OpenFence@CD3D12Device@@UEAAJPEAXPEAPEAUIDXGIFenceInternal@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenFence(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7FC0U)));
    return target(self, p0, p1);
}

// RVA 0xA804C; ?OpenSharedResource1Extended@CD3D12Device@@QEAAJPEAXIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource1Extended(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA804CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA81B0; ?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource(void* self, void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA81B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA8250; ?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_Present(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA8250U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA82E0; ?QueryInterface@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t SwapChainAssistant_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA82E0U)));
    return target(self, p0, p1);
}

// RVA 0xA83B0; ?RemoveDevice@CD3D12Device@@UEAAXJ@Z; PDB internal.
inline void CD3D12Device_RemoveDevice(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA83B0U)));
    target(self, p0);
}

// RVA 0xA83F0; ?UCAddUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA83F0U)));
    return target(self);
}

// RVA 0xA8410; ?UCAddUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA8410U)));
    return target(self);
}

// RVA 0xA8420; ?UCReleaseUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA8420U)));
    return target(self);
}

// RVA 0xA8440; ?UCReleaseUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA8440U)));
    return target(self);
}

// RVA 0xA8480; ?UCReleaseUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA8480U)));
    return target(self);
}

// RVA 0xA84C0; ?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSharedHandle(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA84C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA8510; ?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSharedHandleInternal(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA8510U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA8540; ?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA8540U)));
    return target(self, p0);
}

// RVA 0xA85A0; ?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA85A0U)));
    return target(self, p0, p1);
}

// RVA 0xA85C0; ?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA85C0U)));
    return target(self, p0, p1);
}

// RVA 0xA85F0; ?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA85F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA8690; ?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA8690U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA8710; ?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA8710U)));
    return target(self, p0, p1);
}

// RVA 0xA90C8; ?AttachHelper@@YAJPEBD0PEAPEAXPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_AttachHelper(const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA90C8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA915C; ?DetachHelper@@YAXPEBDPEAPEAXPEAX@Z; PDB internal.
inline void global_DetachHelper(const void* p0, void* p1, void* p2) {
    using Fn = void (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA915CU)));
    target(p0, p1, p2);
}

// RVA 0xA91A0; ?My_EnumDisplaySettingsA@@YAHPEBDKPEAU_devicemodeA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsA(const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA91A0U)));
    return target(p0, p1, p2);
}

// RVA 0xA91C0; ?My_EnumDisplaySettingsExA@@YAHPEBDKPEAU_devicemodeA@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsExA(const void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA91C0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA9450; ?My_EnumDisplaySettingsExW@@YAHPEBGKPEAU_devicemodeW@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsExW(const void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA9450U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA96F0; ?My_EnumDisplaySettingsW@@YAHPEBGKPEAU_devicemodeW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsW(const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA96F0U)));
    return target(p0, p1, p2);
}

// RVA 0xA9710; ?My_GetDC@@YAPEAUHDC__@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* global_My_GetDC(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA9710U)));
    return target(p0);
}

// RVA 0xA9760; ?My_QueryDisplayConfig@@YAJIPEAIPEAUDISPLAYCONFIG_PATH_INFO@@0PEAUDISPLAYCONFIG_MODE_INFO@@PEAW4DISPLAYCONFIG_TOPOLOGY_ID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_QueryDisplayConfig(std::uint32_t p0, void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA9760U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xA980C; ?GetUnderlyingHwnd@@YAPEAUHWND__@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline void* global_GetUnderlyingHwnd(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA980CU)));
    return target(p0);
}

// RVA 0xA9878; ?RegDWORD@@YA_NPEAUHKEY__@@PEBDPEAK@Z; PDB internal.
[[nodiscard]] inline bool global_RegDWORD(void* p0, const void* p1, void* p2) {
    using Fn = bool (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA9878U)));
    return target(p0, p1, p2);
}

// RVA 0xA98F8; ?RegDWORDPresentAndNonZero@@YA_NPEAUHKEY__@@PEBD@Z; PDB internal.
[[nodiscard]] inline bool global_RegDWORDPresentAndNonZero(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA98F8U)));
    return target(p0, p1);
}

// RVA 0xA9970; ?WaitCallback@@YAXPEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_WAIT@@K@Z; PDB internal.
inline void global_WaitCallback(void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA9970U)));
    target(p0, p1, p2, p3);
}

// RVA 0xA9994; ?WaitWorker@@YAXPEAVCRegistryWatcher@@PEAU_TP_WAIT@@@Z; PDB internal.
inline void global_WaitWorker(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA9994U)));
    target(p0, p1);
}

// RVA 0xA9AD8; ?DwmUpdateProxyWindow@@YAXPEAUHWND__@@0@Z; PDB internal.
inline void global_DwmUpdateProxyWindow(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA9AD8U)));
    target(p0, p1);
}

// RVA 0xA9B34; ?PromoteWindowHelper@ProxyWindow@@AEAAJPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ProxyWindow_PromoteWindowHelper(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA9B34U)));
    return target(self, p0);
}

// RVA 0xA9C80; ?ShouldExitThread@ProxyWindow@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ProxyWindow_ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA9C80U)));
    return target(self);
}

// RVA 0xB1FF0; ?AddRef@CHDRConverter@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CHDRConverter_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1FF0U)));
    return target(self);
}

// RVA 0xB2090; ?CheckSupport@CHDRConverter@@SAJPEAUDXGI_EFFECT_DATA_TONEMAPPER_IN@@PEAUDXGI_EFFECT_DATA_TONEMAPPER_OUT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_CheckSupport(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2090U)));
    return target(p0, p1, p2);
}

// RVA 0xB2214; ?Cleanup@CHDRConverter@@AEAAX_N@Z; PDB internal.
inline void CHDRConverter_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2214U)));
    target(self, p0);
}

// RVA 0xB22F0; ?CreateEffect@AutoHDR@@YAJIPEAPEAUISwapChainEffect@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t AutoHDR_CreateEffect(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB22F0U)));
    return target(self, p0, p1);
}

// RVA 0xB237C; ?DetermineOutputFormat@CHDRConverter@@AEAAJAEAU_LUID@@IPEAUIUnknown@@AEBW4DXGI_FORMAT@@AEBW4DXGI_COLOR_SPACE_TYPE@@AEAW44@AEAW45@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_DetermineOutputFormat(void* self, void* p0, std::uint32_t p1, void* p2, const void* p3, const void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB237CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xB24B4; ?DeterminePaperWhiteNits@CHDRConverter@@AEAAJAEAM@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_DeterminePaperWhiteNits(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB24B4U)));
    return target(self, p0);
}

// RVA 0xB25A0; ?Flush@CHDRConverter@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB25A0U)));
    return target(self);
}

// RVA 0xB25EC; ?GetCompensatedMaxLuminance@CHDRConverter@@AEAAJAEAM@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_GetCompensatedMaxLuminance(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB25ECU)));
    return target(self, p0);
}

// RVA 0xB2874; ?InitializeInternal@CHDRConverter@@AEAAJPEAUIUnknown@@AEBW4DXGI_FORMAT@@1I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_InitializeInternal(void* self, void* p0, const void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2874U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB2D74; ?OnPaperWhiteBrightnessChange@CHDRConverter@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_OnPaperWhiteBrightnessChange(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2D74U)));
    return target(self);
}

// RVA 0xB3020; ?OnStrengthChange@CHDRConverter@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_OnStrengthChange(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3020U)));
    return target(self, p0);
}

// RVA 0xB30D0; ?QueryInterface@CHDRConverter@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB30D0U)));
    return target(self, p0, p1);
}

// RVA 0xB30D0; ?QueryInterface@CSREffect@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB30D0U)));
    return target(self, p0, p1);
}

// RVA 0xB314C; ?ReadAutoHDRRegConfig@CHDRConverter@@CAXPEA_NPEAW4MAXTVNITS@@PEAUSCREEN_SPLIT_MODES_VALUE@@@Z; PDB internal.
inline void CHDRConverter_ReadAutoHDRRegConfig(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB314CU)));
    target(p0, p1, p2);
}

// RVA 0xB31B0; ?Release@CHDRConverter@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CHDRConverter_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB31B0U)));
    return target(self);
}

// RVA 0xB3200; ?Reset@CHDRConverter@@UEAAXXZ; PDB internal.
inline void CHDRConverter_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3200U)));
    target(self);
}

// RVA 0xB4254; ?CheckSupport@CHDRConverterDx12@@SAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_CheckSupport(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4254U)));
    return target(p0);
}

// RVA 0xB42D0; ?Cleanup@CHDRConverterDx12@@UEAAX_N@Z; PDB internal.
inline void CHDRConverterDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB42D0U)));
    target(self, p0);
}

// RVA 0xB4350; ?Cleanup@CRenderPassQuad@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CRenderPassQuad_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4350U)));
    target(self, p0);
}

// RVA 0xB4410; ?Cleanup@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderResourceBuilderDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4410U)));
    target(self, p0);
}

// RVA 0xB4568; ?Cleanup@WaitableFence@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void WaitableFence_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4568U)));
    target(self, p0);
}

// RVA 0xB45B0; ?Create3DLutResource@CShaderResourceBuilderDx12@RenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_Create3DLutResource(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB45B0U)));
    return target(self, p0);
}

// RVA 0xB46C4; ?CreateCBSRDescriptor@CRenderPassQuad@RenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_CreateCBSRDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB46C4U)));
    return target(self);
}

// RVA 0xB4940; ?CreateConstantBuffer@CShaderResourceBuilderDx12@RenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_CreateConstantBuffer(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4940U)));
    return target(self, p0);
}

// RVA 0xB4AB0; ?CreateRenderTargetDescriptor@CRenderPassQuad@RenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_CreateRenderTargetDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4AB0U)));
    return target(self);
}

// RVA 0xB4BE0; ?CreateRootSignatureHelper@@YAJPEAUID3D12Device4@@AEAUCD3DX12_VERSIONED_ROOT_SIGNATURE_DESC@@PEAPEAUID3D12RootSignature@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRootSignatureHelper(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4BE0U)));
    return target(p0, p1, p2);
}

// RVA 0xB563C; ?Initialize@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAJPEAUID3D12Device4@@PEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_Initialize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB563CU)));
    return target(self, p0, p1);
}

// RVA 0xB5DE4; ?Initialize@WaitableFence@RenderPassDx12@@QEAAJPEAUID3D12Device4@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_Initialize(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5DE4U)));
    return target(self, p0);
}

// RVA 0xB5E90; ?UpdateHDRConvertCB@CHDRConverterDx12@@UEAAJ_NPEBUHDRConvertCb@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_UpdateHDRConvertCB(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5E90U)));
    return target(self, p0, p1);
}

// RVA 0xB5F10; ?UpdateShaderResource@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAX_NPEBUHDRConvertCb@@@Z; PDB internal.
inline void CShaderResourceBuilderDx12_UpdateShaderResource(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5F10U)));
    target(self, p0, p1);
}

// RVA 0xB5FD0; ?WaitForAll@CHDRConverterDx12@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5FD0U)));
    return target(self);
}

// RVA 0xB6728; ??4?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAAPEAUID3D11InputLayout@@AEAV?$CComPtr@UID3D11InputLayout@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11InputLayout__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6728U)));
    return target(self, p0);
}

// RVA 0xB6728; ??4?$unique_refcntptr@UID3D11PixelShader@@$0A@@@QEAAPEAUID3D11PixelShader@@AEAV?$CComPtr@UID3D11PixelShader@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11PixelShader__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6728U)));
    return target(self, p0);
}

// RVA 0xB6728; ??4?$unique_refcntptr@UID3D11SamplerState@@$0A@@@QEAAPEAUID3D11SamplerState@@AEAV?$CComPtr@UID3D11SamplerState@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11SamplerState__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6728U)));
    return target(self, p0);
}

// RVA 0xB6728; ??4?$unique_refcntptr@UID3D11VertexShader@@$0A@@@QEAAPEAUID3D11VertexShader@@AEAV?$CComPtr@UID3D11VertexShader@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11VertexShader__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6728U)));
    return target(self, p0);
}

// RVA 0xB6770; ?CheckSupport@CHDRConverterDx11@@SAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_CheckSupport(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6770U)));
    return target(p0);
}

// RVA 0xB68C0; ?Cleanup@CHDRConverterDx11@@UEAAX_N@Z; PDB internal.
inline void CHDRConverterDx11_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB68C0U)));
    target(self, p0);
}

// RVA 0xB6904; ?Cleanup@CRenderPassQuad@RenderPassDx11@@QEAAX_N@Z; PDB internal.
inline void CRenderPassQuad_Cleanup_2(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6904U)));
    target(self, p0);
}

// RVA 0xB7500; ?UpdateHDRConvertCB@CHDRConverterDx11@@UEAAJ_NPEBUHDRConvertCb@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_UpdateHDRConvertCB(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7500U)));
    return target(self, p0, p1);
}

// RVA 0xB75A0; ?WaitForAll@CHDRConverterDx11@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB75A0U)));
    return target(self);
}

// RVA 0xB75E8; ?WaitForAll@CRenderPassQuad@RenderPassDx11@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB75E8U)));
    return target(self);
}

// RVA 0xB7E5C; ?UnregisterCallback@CPaperWhiteBrightnessListener@@AEAAXK@Z; PDB internal.
inline void CPaperWhiteBrightnessListener_UnregisterCallback(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7E5CU)));
    target(self, p0);
}

// RVA 0xB89C4; ?Cleanup@CSREffect@@AEAAX_N@Z; PDB internal.
inline void CSREffect_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB89C4U)));
    target(self, p0);
}

// RVA 0xB8A50; ?CreateEffect@SREffect@@YAJIPEAPEAUISwapChainEffect@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SREffect_CreateEffect(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8A50U)));
    return target(self, p0, p1);
}

// RVA 0xB8AF0; ?EnsureSRConfig@@YAXXZ; PDB internal.
inline void global_EnsureSRConfig() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8AF0U)));
    target();
}

// RVA 0xB8D70; ?Execute@CSREffect@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8D70U)));
    return target(self, p0);
}

// RVA 0xB8EB0; ?Flush@CSREffect@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8EB0U)));
    return target(self);
}

// RVA 0xB9900; ?IsPassthrough@CSREffect@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_IsPassthrough(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9900U)));
    return target(self);
}

// RVA 0xB9940; ?Release@CSREffect@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CSREffect_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9940U)));
    return target(self);
}

// RVA 0xB9B40; ?Reset@CSREffect@@UEAAXXZ; PDB internal.
inline void CSREffect_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9B40U)));
    target(self);
}

// RVA 0xB9B50; ?SetPassthrough@CSREffect@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9B50U)));
    return target(self, p0);
}

// RVA 0xB9BAC; ?UpdateStatusCB@CSREffect@@AEAAJPEAUIDXGIResource@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_UpdateStatusCB(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9BACU)));
    return target(self, p0, p1);
}

// RVA 0xBB384; ?CacheExtensionDllPath@CDSRProvider@SREffectRenderPassDx12@@IEAAXXZ; PDB internal.
inline void CDSRProvider_CacheExtensionDllPath(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB384U)));
    target(self);
}

// RVA 0xBB688; ?CacheVariantInfo@CDSRProvider@SREffectRenderPassDx12@@IEAAJPEAUIDSRDevice@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_CacheVariantInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB688U)));
    return target(self, p0);
}

// RVA 0xBBF30; ?Cleanup@CSREffectDx12@@UEAAX_N@Z; PDB internal.
inline void CSREffectDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBBF30U)));
    target(self, p0);
}

// RVA 0xBC098; ?Cleanup@CShaderRenderPass@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderRenderPass_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC098U)));
    target(self, p0);
}

// RVA 0xBC168; ?Cleanup@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderResourceBuilder_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC168U)));
    target(self, p0);
}

// RVA 0xBC32C; ?Cleanup@WaitableFence@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void WaitableFence_Cleanup_2(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC32CU)));
    target(self, p0);
}

// RVA 0xBC378; ?CopyResourceHelper@@YAXPEAUID3D12GraphicsCommandList@@PEAUID3D12Resource@@1PEBUtagRECT@@II@Z; PDB internal.
inline void global_CopyResourceHelper(void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC378U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xBC48C; ?CreateCBSRDescriptor@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_CreateCBSRDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC48CU)));
    return target(self);
}

// RVA 0xBC660; ?CreateOverlayResource@CShaderResourceBuilder@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_CreateOverlayResource(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC660U)));
    return target(self);
}

// RVA 0xBC87C; ?CreateRenderTargetDescriptor@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_CreateRenderTargetDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC87CU)));
    return target(self);
}

// RVA 0xBC9AC; ?CreateResources@CShaderResourceBuilder@SREffectRenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_CreateResources(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC9ACU)));
    return target(self, p0);
}

// RVA 0xBCD1C; ?DeviceSupportsCrossAdapterRT@@YA_NPEAUID3D12Device@@@Z; PDB internal.
[[nodiscard]] inline bool global_DeviceSupportsCrossAdapterRT(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBCD1CU)));
    return target(p0);
}

// RVA 0xBCD94; ?EnsureRenderResourceForNode@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJPEAUID3D12CommandQueue@@PEAPEAUID3D12GraphicsCommandList@@PEAPEAUID3D12DescriptorHeap@@2@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_EnsureRenderResourceForNode(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBCD94U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xBCEF0; ?Execute@CSREffectDx12@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBCEF0U)));
    return target(self, p0);
}

// RVA 0xBCF60; ?Execute@CShaderRenderPass@SREffectRenderPassDx12@@QEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_Execute(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBCF60U)));
    return target(self, p0, p1);
}

// RVA 0xBEE2C; ?GetAspectRatioCorrectDimensions@@YAXAEBI000PEAUtagRECT@@@Z; PDB internal.
inline void global_GetAspectRatioCorrectDimensions(const void* p0, const void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = void (*)(const void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBEE2CU)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0xBF100; ?GetCurrentOverlay@CShaderRenderPass@SREffectRenderPassDx12@@AEAAPEBUDDSData@@XZ; PDB internal.
[[nodiscard]] inline const void* CShaderRenderPass_GetCurrentOverlay(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBF100U)));
    return target(self);
}

// RVA 0xBF1D0; ?GetDSRDevice@CDSRProvider@SREffectRenderPassDx12@@QEAAJAEBU_LUID@@PEAUID3D12Device@@PEAPEAUIDSRDevice@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_GetDSRDevice(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBF1D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xBF4C0; ?GetDSRDeviceFactory@@YAJPEAPEAUID3D12DSRDeviceFactory@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDSRDeviceFactory(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBF4C0U)));
    return target(p0);
}

// RVA 0xBF7E8; ?GetExtOutputData@CSREffectDx12@@AEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_GetExtOutputData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBF7E8U)));
    return target(self, p0, p1);
}

// RVA 0xBFBE8; ?GetInputResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetInputResNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFBE8U)));
    return target(self, p0, p1, p2);
}

// RVA 0xBFC48; ?GetOutputResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetOutputResNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFC48U)));
    return target(self, p0, p1, p2);
}

// RVA 0xBFCA8; ?GetOverlayResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJPEBUDDSData@@PEAUID3D12GraphicsCommandList@@PEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetOverlayResNoRef(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFCA8U)));
    return target(self, p0, p1, p2);
}

// RVA 0xBFE7C; ?GetSRDesc@CDSRProvider@SREffectRenderPassDx12@@QEAAJPEAUIDSRDevice@@AEBUSRSwapChainInfo@2@PEAUDSR_SUPERRES_VARIANT_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_GetSRDesc(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFE7CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xC0848; ?GetSrcFormatIntNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetSrcFormatIntNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC0848U)));
    return target(self, p0, p1, p2);
}

// RVA 0xC0D90; ?Initialize@CSREffectDx12@@UEAAJAEBUDXGI_EFFECT_DATA_COMMON_IN@@AEAUDXGI_EFFECT_DATA_COMMON_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Initialize(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC0D90U)));
    return target(self, p0, p1);
}

// RVA 0xC0EA0; ?Initialize@CSREffectDx12@@UEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Initialize_2(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC0EA0U)));
    return target(self, p0, p1);
}

// RVA 0xC1D98; ?Initialize@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12Device4@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_Initialize_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC1D98U)));
    return target(self, p0);
}

// RVA 0xC1E40; ?InitializeCommon@CSREffectDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_InitializeCommon(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC1E40U)));
    return target(self);
}

// RVA 0xC2058; ?InitializeSREngine@CSREffectDx12@@AEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@PEAPEAUIDSRSuperResEngine@@PEAPEAUIDSRSuperResUpscaler@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_InitializeSREngine(void* self, const void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC2058U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xC2480; ?IsFallbackSR@CSREffectDx12@@UEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CSREffectDx12_IsFallbackSR(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC2480U)));
    return target(self);
}

// RVA 0xC248C; ?IsModelVersionSatisfied@MODEL_PACKAGE_PREFERENCE@@QEAA_NAEBU_GUID@@AEBI@Z; PDB internal.
[[nodiscard]] inline bool MODEL_PACKAGE_PREFERENCE_IsModelVersionSatisfied(void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC248CU)));
    return target(self, p0, p1);
}

// RVA 0xC24CC; ?IsPackageVersionSatisfied@MODEL_PACKAGE_PREFERENCE@@QEAA_NGGG@Z; PDB internal.
[[nodiscard]] inline bool MODEL_PACKAGE_PREFERENCE_IsPackageVersionSatisfied(void* self, std::uint16_t p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = bool (*)(void*, std::uint16_t, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC24CCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xC2520; ?IsPassthrough@CSREffectDx12@@UEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CSREffectDx12_IsPassthrough(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC2520U)));
    return target(self);
}

// RVA 0xC2BCC; ?RectCoversBox@@YA_NAEBUtagRECT@@HHH@Z; PDB internal.
[[nodiscard]] inline bool global_RectCoversBox(const void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = bool (*)(const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC2BCCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0xC2C0C; ?RectCoversResource@@YA_NAEBUtagRECT@@AEBUD3D12_RESOURCE_DESC@@H@Z; PDB internal.
[[nodiscard]] inline bool global_RectCoversResource(const void* p0, const void* p1, std::int32_t p2) {
    using Fn = bool (*)(const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC2C0CU)));
    return target(p0, p1, p2);
}

// RVA 0xC2DB0; ?SetPassthrough@CSREffectDx12@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC2DB0U)));
    return target(self, p0);
}

// RVA 0xC2E30; ?SignalFence@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_SignalFence_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC2E30U)));
    return target(self, p0);
}

// RVA 0xC2E90; ?UpdateConstantBuffer@CSREffectDx12@@UEAAJPEBUSRConstantBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_UpdateConstantBuffer(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC2E90U)));
    return target(self, p0);
}

// RVA 0xC2F50; ?UpdateShaderResource@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAXPEBUSRConstantBuffer@@@Z; PDB internal.
inline void CShaderResourceBuilder_UpdateShaderResource(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC2F50U)));
    target(self, p0);
}

// RVA 0xC3260; ?WaitForAll@CSREffectDx12@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC3260U)));
    return target(self);
}

// RVA 0xC3324; ?WaitOnCPU@WaitableFence@SREffectRenderPassDx12@@QEAAJAEB_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnCPU(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC3324U)));
    return target(self, p0);
}

// RVA 0xC33C8; ?WaitOnGPU@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnGPU(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC33C8U)));
    return target(self, p0);
}

// RVA 0xC3420; ?WriteResourceToDisk@@YAJPEAUID3D12Resource@@IIPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_WriteResourceToDisk(void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC3420U)));
    return target(p0, p1, p2, p3);
}

} // namespace windissect_calls
