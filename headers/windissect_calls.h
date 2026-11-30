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
if (live_timestamp != 1488608687U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "f474fe2de7cd300bb8050dc2c5123e4bfcf866c1e2f5b52f87cac13e6a21a6c9"; }

// RVA 0x1128; ?IsYUVSwapChain@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsYUVSwapChain(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1128U)));
    return target(self);
}

// RVA 0x1454; ?IsHwndBinding@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHwndBinding(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1454U)));
    return target(self);
}

// RVA 0x151C; ?AdjustColorSpaceForXBOX@CDXGISwapChain@@QEAAXPEAW4DXGI_COLOR_SPACE_TYPE@@@Z; PDB internal.
inline void CDXGISwapChain_AdjustColorSpaceForXBOX(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x151CU)));
    target(self, p0);
}

// RVA 0x15AC; ?GetDirectFlipAddRefedOutput@CDXGISwapChain@@IEAAPEAVCDXGIOutput@@H@Z; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetDirectFlipAddRefedOutput(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15ACU)));
    return target(self, p0);
}

// RVA 0x1750; ?FlipPresentToDWM@CDXGISwapChain@@IEAAJPEBUSPresentArgs@@IIAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_FlipPresentToDWM(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, const void* p5, const void* p6, const void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1750U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x1E8C; ?AutomaticUnsychronizedFlips@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_AutomaticUnsychronizedFlips(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E8CU)));
    return target(self);
}

// RVA 0x1EAC; ?PresentImpl@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentImpl(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EACU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x2140; ?Present@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_Present(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2140U)));
    return target(self, p0, p1);
}

// RVA 0x23F0; ?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23F0U)));
    return target(self, p0);
}

// RVA 0x24B0; ?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IDXGISwapChain4__Present1(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x25B0; ?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetRestrictToOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25B0U)));
    return target(self, p0);
}

// RVA 0x2690; ?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetMaximumFrameLatency(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2690U)));
    return target(self, p0);
}

// RVA 0x2750; ?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetFrameLatencyWaitableObject(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2750U)));
    return target(self);
}

// RVA 0x2810; ?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetMatrixTransform(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2810U)));
    return target(self, p0);
}

// RVA 0x2980; ?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetLogicalSurfaceHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2980U)));
    return target(self, p0);
}

// RVA 0x29F0; ?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckPresentDurationSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2AB0; ?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsMedia(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2AB0U)));
    return target(self, p0);
}

// RVA 0x2AF0; ?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireBuffer(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2AF0U)));
    return target(self, p0, p1);
}

// RVA 0x2BE0; ?FlipPresentCore@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__FlipPresentCore(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BE0U)));
    return target(self);
}

// RVA 0x2E6C; ?HRESULTFromNTSTATUS@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HRESULTFromNTSTATUS(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E6CU)));
    return target(p0);
}

// RVA 0x2EC4; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_5eab73bbf04586ca(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EC4U)));
    return target(self);
}

// RVA 0x2F24; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_0a595e44038c9c53(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F24U)));
    return target(self);
}

// RVA 0x2F24; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_eacfc728d44a9343(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F24U)));
    return target(self);
}

// RVA 0x2F24; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_fc736d87955f122b(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F24U)));
    return target(self);
}

// RVA 0x2F48; ?isfinitematrix@@YA_NAEBUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline bool global_isfinitematrix(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F48U)));
    return target(p0);
}

// RVA 0x2FDC; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_570a8155c973a87a(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FDCU)));
    return target(self, p0);
}

// RVA 0x3018; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_08951d04ead77747(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3018U)));
    return target(self);
}

// RVA 0x303C; ?ValidateSwapChainSource@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUSWAP_CHAIN_CREATION_SOURCE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ValidateSwapChainSource(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x303CU)));
    return target(self, p0, p1);
}

// RVA 0x30F0; ?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsWindowedStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30F0U)));
    return target(self);
}

// RVA 0x3140; ?RegisterStereoStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterStereoStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3140U)));
    return target(self, p0, p1);
}

// RVA 0x31D0; ?CreateSwapChainForComposition@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForComposition(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3300; ?CreateSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3300U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x3448; ?LogCreateSwapChainForCompositionSurfaceHandleEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCompositionSurfaceHandleEvent(void* self, const void* p0, void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3448U)));
    target(self, p0, p1, p2);
}

// RVA 0x3524; ?LogCreateSwapChainForCompositionEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCompositionEvent(void* self, const void* p0, void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3524U)));
    target(self, p0, p1, p2);
}

// RVA 0x3600; ?RegisterHardwareContentProtectionTeardownStatusEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_RegisterHardwareContentProtectionTeardownStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3600U)));
    return target(self, p0, p1);
}

// RVA 0x372C; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024882___cla_ce0bc14b51966bb4(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x372CU)));
    return target(self);
}

// RVA 0x3750; ?Init@HardwareContentProtectionTeardownModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t HardwareContentProtectionTeardownModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3750U)));
    return target(self);
}

// RVA 0x3880; ?CompositionEnabled@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_CompositionEnabled() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3880U)));
    return target();
}

// RVA 0x3DA0; ?CreatePresentLimitSemaphore@@YAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreatePresentLimitSemaphore(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DA0U)));
    return target(p0);
}

// RVA 0x3EB0; ?DuplicateHandleSameAccess@@YAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DuplicateHandleSameAccess(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EB0U)));
    return target(p0, p1);
}

// RVA 0x41FC; ?QueryBlockListDatabase@CDriverBlockList@@AEBA_NPEBGQEAGPEAKPEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_QueryBlockListDatabase(const void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = bool (*)(const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41FCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x430C; ?IsAdapterDriverVersionBlocked@CDriverBlockList@@AEBA_NAEBUSAdapterDesc@@PEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_IsAdapterDriverVersionBlocked(const void* self, const void* p0, void* p1) {
    using Fn = bool (*)(const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x430CU)));
    return target(self, p0, p1);
}

// RVA 0x4490; ?IsProcessDWM@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsProcessDWM() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4490U)));
    return target();
}

// RVA 0x4590; ?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIBaseAdapter_GetPrimaryVidPnSourceId(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4590U)));
    return target(self);
}

// RVA 0x4650; ?SupportsOverlays@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4650U)));
    return target(self);
}

// RVA 0x46EC; ?FillModeDescFromDesktopWithKernel@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktopWithKernel(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46ECU)));
    target(self, p0, p1);
}

// RVA 0x4B80; ?OpenAppRegKey@@YAPEAUHKEY__@@PEBD@Z; PDB internal.
[[nodiscard]] inline void* global_OpenAppRegKey(const void* p0) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B80U)));
    return target(p0);
}

// RVA 0x4C3C; ?FindAppRegKey@@YA_NPEBDPEADPEA_KPEA_N0I@Z; PDB internal.
[[nodiscard]] inline bool global_FindAppRegKey(const void* p0, void* p1, void* p2, void* p3, const void* p4, std::uint32_t p5) {
    using Fn = bool (*)(const void*, void*, void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C3CU)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x4D50; ?GetModuleInfo@@YA_NPEADPEA_K1@Z; PDB internal.
[[nodiscard]] inline bool global_GetModuleInfo(void* p0, void* p1, void* p2) {
    using Fn = bool (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D50U)));
    return target(p0, p1, p2);
}

// RVA 0x4FE0; ?InsertSwapChain@CLazyModule@@QEAAJPEAVCDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CLazyModule_InsertSwapChain(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE0U)));
    return target(self, p0);
}

// RVA 0x57AC; ?IsAdapterBlocked@CDriverBlockList@@QEAA_NAEBUSAdapterDesc@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_IsAdapterBlocked(void* self, const void* p0, void* p1) {
    using Fn = bool (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57ACU)));
    return target(self, p0, p1);
}

// RVA 0x5A40; ?CompatValue@@YAHPEBDPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t global_CompatValue(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A40U)));
    return target(p0, p1);
}

// RVA 0x5AD0; ?CompatString@@YAHPEBDPEA_KPEAD_N@Z; PE export.
[[nodiscard]] inline std::int32_t global_CompatString(const void* p0, void* p1, void* p2, bool p3) {
    using Fn = std::int32_t (*)(const void*, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AD0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5B90; ?GetAppCompatString@@YAHPEA_KPEAD_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAppCompatString(void* p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B90U)));
    return target(p0, p1, p2);
}

// RVA 0x5D10; ?DoesProcessHaveAnyAdapterBlockList@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_DoesProcessHaveAnyAdapterBlockList() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D10U)));
    return target();
}

// RVA 0x5D34; ?Delete@?$CMTUseCountedObject@VCDXGISwapChain@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChain__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D34U)));
    target(p0);
}

// RVA 0x5D80; ?SwapChainDeath@CDXGIFactory@@SAXPEAV1@PEAVCDXGISwapChain@@@Z; PDB internal.
inline void CDXGIFactory_SwapChainDeath(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D80U)));
    target(p0, p1);
}

// RVA 0x5EBC; ?New@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@SAPEAV1@PEAVCDXGISwapChain@@PEAVCDXGIFactory@@P6AX10@Z@Z; PDB internal.
[[nodiscard]] inline void* CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__New(void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EBCU)));
    return target(p0, p1, p2);
}

// RVA 0x5F50; ?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F50U)));
    return target(self);
}

// RVA 0x5FC4; ?CreateInstance@?$CMTUseCountedObject@VCDXGISwapChain@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChain__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FC4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x61C4; ?LogDllAttachEvent@CTelemetryHelper@@QEAAXXZ; PDB internal.
inline void CTelemetryHelper_LogDllAttachEvent(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61C4U)));
    target(self);
}

// RVA 0x642C; ?LogResizeBuffersFullscreenProxyModeEvent@CDXGITelemetryHelper@@QEAAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIResource@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogResizeBuffersFullscreenProxyModeEvent(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x642CU)));
    target(self, p0, p1);
}

// RVA 0x6530; ?CreateDXGIFactoryActualImpl@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6530U)));
    return target(p0, p1);
}

// RVA 0x6660; ?CreateDXGIFactoryActualImpl2@@YAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl2(std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6660U)));
    return target(p0, p1, p2);
}

// RVA 0x6818; ?IsEqualObject@?$CComPtrBase@UIUnknown@@@ATL@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CComPtrBase_struct_IUnknown__IsEqualObject(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6818U)));
    return target(self, p0);
}

// RVA 0x6850; ?AtlComQIPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* ATL_AtlComQIPtrAssign(void* self, void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6850U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6D68; ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D68U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6F58; ?Set@CPrivateData@@IEAAXPEBXII@Z; PDB internal.
inline void CPrivateData_Set(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F58U)));
    target(self, p0, p1, p2);
}

// RVA 0x70D0; ?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70D0U)));
    return target(self);
}

// RVA 0x7110; ?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7110U)));
    return target(self);
}

// RVA 0x7140; ?Release@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7140U)));
    return target(self);
}

// RVA 0x71A0; ?AddRef@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71A0U)));
    return target(self);
}

// RVA 0x7200; ?CreateDXGIFactoryActualImpl1@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl1(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7200U)));
    return target(p0, p1);
}

// RVA 0x72C0; ?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChain__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72C0U)));
    return target(self, p0, p1);
}

// RVA 0x7470; ?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChain__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7470U)));
    return target(self);
}

// RVA 0x74A0; ?Release@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChain__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74A0U)));
    return target(self);
}

// RVA 0x75A0; ?AddRef@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChain__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75A0U)));
    return target(self);
}

// RVA 0x76A0; ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A0U)));
    return target();
}

// RVA 0x76B0; ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76B0U)));
    return target();
}

// RVA 0x7730; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7730U)));
    target(p0);
}

// RVA 0x7760; ?IsModernApp@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsModernApp() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7760U)));
    return target();
}

// RVA 0x77A0; ?CreateDXGIFactoryImpl@@YAJIPEAPEAUIDXGIFactory1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryImpl(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77A0U)));
    return target(p0, p1);
}

// RVA 0x7870; ?Cached_WinSqmIsOptedIn@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_Cached_WinSqmIsOptedIn() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7870U)));
    return target();
}

// RVA 0x78B4; ?CreateInstance@?$CComObject@VCDXGIFactory@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIFactory__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B4U)));
    return target(p0);
}

// RVA 0x7960; ?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIFactory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7960U)));
    return target(self);
}

// RVA 0x7C50; ?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIFactory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C50U)));
    return target(self, p0, p1);
}

// RVA 0x7C70; ?AtlInternalQueryInterface@ATL@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@1@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_AtlInternalQueryInterface(void* self, void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C70U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7EE0; ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EE0U)));
    return target();
}

// RVA 0x8004; ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InlineIsEqualGUID(const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8004U)));
    return target(p0, p1);
}

// RVA 0x8034; ?CreateInstance@?$CComObject@VCDXGIOutput@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutput__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8034U)));
    return target(p0);
}

// RVA 0x80B0; ?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80B0U)));
    return target(self);
}

// RVA 0x83B0; ?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83B0U)));
    return target(self, p0, p1);
}

// RVA 0x83FC; ?CreateInstance@?$CComObject@VCDXGIAdapter@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIAdapter__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83FCU)));
    return target(p0);
}

// RVA 0x8480; ?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIAdapter__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8480U)));
    return target(self);
}

// RVA 0x8720; ?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIAdapter__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8720U)));
    return target(self, p0, p1);
}

// RVA 0x8740; ?Lock@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_Lock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8740U)));
    return target(self);
}

// RVA 0x8760; ?Unlock@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_Unlock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8760U)));
    return target(self);
}

// RVA 0x8858; ?NumOutputs@CDXGIAdapter@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIAdapter_NumOutputs(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8858U)));
    return target(self, p0);
}

// RVA 0x8900; ?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_CloseKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8900U)));
    return target(self, p0);
}

// RVA 0x8950; ?OpenKernelHandle@CDXGIAdapter@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_OpenKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8950U)));
    return target(self, p0);
}

// RVA 0x89F8; ?IsDesktopAccessible@CDXGIAdapter@@QEBAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_IsDesktopAccessible(const void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89F8U)));
    return target(self, p0);
}

// RVA 0x8A60; ?CheckInterfaceSupport@CDXGIAdapter@@UEAAJAEBU_GUID@@PEAT_LARGE_INTEGER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_CheckInterfaceSupport(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A60U)));
    return target(self, p0, p1);
}

// RVA 0x8D38; ?SetOrdinalAndTakeRef@CDXGIAdapter@@QEAAXIPEAVCDXGIFactory@@PEAUHINSTANCE__@@@Z; PDB internal.
inline void CDXGIAdapter_SetOrdinalAndTakeRef(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = void (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D38U)));
    target(self, p0, p1, p2);
}

// RVA 0x8F64; ?OpenAdapter@CDXGIAdapter@@IEAAXXZ; PDB internal.
inline void CDXGIAdapter_OpenAdapter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F64U)));
    target(self);
}

// RVA 0x9000; ?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9000U)));
    return target(self, p0);
}

// RVA 0x9200; ?GetDesc1@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9200U)));
    return target(self, p0);
}

// RVA 0x92B8; ?RemoveOutput@CDXGIAdapter@@QEAAXPEAVCDXGIOutput@@@Z; PDB internal.
inline void CDXGIAdapter_RemoveOutput(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92B8U)));
    target(self, p0);
}

// RVA 0x93E4; ?EnumOutputsImpl@CDXGIAdapter@@IEAAJIIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputsImpl(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9620; ?EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputs2(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9620U)));
    return target(self, p0, p1, p2);
}

// RVA 0x96D0; ?EnumOutputs@CDXGIAdapter@@UEAAJIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D0U)));
    return target(self, p0, p1);
}

// RVA 0x97C0; ?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z; PDB internal.
inline void CDXGIBaseAdapter_GetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97C0U)));
    target(self, p0);
}

// RVA 0x9830; ?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z; PDB internal.
inline void CDXGIBaseAdapter_SetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9830U)));
    target(self, p0);
}

// RVA 0xAB90; ?LoadThunks@CDXGIBaseAdapter@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_LoadThunks(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB90U)));
    return target(self);
}

// RVA 0xAFD8; ?InternalGetAdapterDesc@CDXGIBaseAdapter@@QEAAAEBUSAdapterDesc@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIBaseAdapter_InternalGetAdapterDesc(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFD8U)));
    return target(self);
}

// RVA 0xB010; ?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_IsWARP(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB010U)));
    return target(self);
}

// RVA 0xB040; ?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB040U)));
    return target(self, p0, p1);
}

// RVA 0xB150; ?FinalRelease@CDXGIBaseAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIBaseAdapter_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB150U)));
    target(self);
}

// RVA 0xB210; ?GetDesc@CDXGIBaseAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB210U)));
    return target(self, p0);
}

// RVA 0xB51C; ?IsMultiSession0@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsMultiSession0() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB51CU)));
    return target();
}

// RVA 0xB570; ?attach@UniqueHMODULE@@QEAAXPEAUHINSTANCE__@@@Z; PDB internal.
inline void UniqueHMODULE_attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB570U)));
    target(self, p0);
}

// RVA 0xB628; ?AdapterSupportsMaximizedWindowedModeForGameDVR@@YA_NIP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z@Z; PDB internal.
[[nodiscard]] inline bool global_AdapterSupportsMaximizedWindowedModeForGameDVR(std::uint32_t p0, const void* p1) {
    using Fn = bool (*)(std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB628U)));
    return target(p0, p1);
}

// RVA 0xB6E0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB7B0; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB7CC; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB97C; ?Destroy@CDestructionNotifier@@QEAAXXZ; PDB internal.
inline void CDestructionNotifier_Destroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB97CU)));
    target(self);
}

// RVA 0xBC98; ?FillInDesc@SAdapterDesc@@QEAAXAEBU_DISPLAYCONFIG_GET_DISPLAY_INFO@@AEBU_D3DKMT_ADAPTERINFO@@P6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z@Z; PDB internal.
inline void SAdapterDesc_FillInDesc(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC98U)));
    target(self, p0, p1, p2);
}

// RVA 0xC314; ?IsSoftware@SAdapterDesc@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool SAdapterDesc_IsSoftware(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC314U)));
    return target(self);
}

// RVA 0xC33C; ??4SAdapterDesc@@QEAAAEAU0@$$QEAU0@@Z; PDB internal.
[[nodiscard]] inline void* SAdapterDesc_operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC33CU)));
    return target(self, p0);
}

// RVA 0xCB40; ?DXGIThrowFailure@@YAXJ@Z; PDB internal.
inline void global_DXGIThrowFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCB40U)));
    target(p0);
}

// RVA 0xCB60; ?GetMultiplaneOverlayCaps@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetMultiplaneOverlayCaps(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCB60U)));
    return target(self, p0, p1);
}

// RVA 0xCCA0; ?IsRemoteOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsRemoteOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCCA0U)));
    return target(self);
}

// RVA 0xCCC0; ?IsMPOAllowed@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsMPOAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCCC0U)));
    return target(self);
}

// RVA 0xCD00; ?CheckExclusiveOwnership@CDXGIOutput@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckExclusiveOwnership(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCD00U)));
    return target(self);
}

// RVA 0xCDD0; ?CheckPowerState@CDXGIOutput@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckPowerState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCDD0U)));
    return target(self);
}

// RVA 0xCEC4; ?SetDisplaySurfaceInternal@CDXGIOutput@@QEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetDisplaySurfaceInternal(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCEC4U)));
    return target(self, p0);
}

// RVA 0xD624; ?TakeRef@CDXGIOutput@@QEAAXAEBUSOutputDesc@@PEAVCDXGIAdapter@@@Z; PDB internal.
inline void CDXGIOutput_TakeRef(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD624U)));
    target(self, p0, p1);
}

// RVA 0xD750; ?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD750U)));
    return target(self, p0, p1);
}

// RVA 0xD770; ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD770U)));
    return target(self, p0);
}

// RVA 0xD8A0; ?WaitForVBlank@CDXGIOutput@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForVBlank(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD8A0U)));
    return target(self);
}

// RVA 0xD950; ?HasDDAClient@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_HasDDAClient(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD950U)));
    return target(self);
}

// RVA 0xD9F0; ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD9F0U)));
    return target(self, p0);
}

// RVA 0xDCE0; ?SetSyncRefreshCountWaitTarget@CDXGIOutput@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetSyncRefreshCountWaitTarget(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDCE0U)));
    return target(self, p0);
}

// RVA 0xDD80; ?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_IsIndependentFlipSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDD80U)));
    return target(self);
}

// RVA 0xDE30; ?GetAdapterHandle@CDXGIOutput@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIOutput_GetAdapterHandle(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDE30U)));
    return target(self);
}

// RVA 0xDE50; ?NTStatusToHResult@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_NTStatusToHResult(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDE50U)));
    return target(p0);
}

// RVA 0xE420; ?GetAdapterAndSourceInfo@@YAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAdapterAndSourceInfo(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE420U)));
    return target(p0);
}

// RVA 0xE4C0; ?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@EEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_DisplayConfigGetDeviceInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE4C0U)));
    return target(self, p0);
}

// RVA 0xE4D0; ?D3DKMTEscape@CDXGKernelEnumeration@@EEAAJPEBU_D3DKMT_ESCAPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTEscape(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE4D0U)));
    return target(self, p0);
}

// RVA 0xE764; ?InsertFactory@CModule@@QEAAXPEAVCDXGIFactory@@@Z; PDB internal.
inline void CModule_InsertFactory(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE764U)));
    target(self, p0);
}

// RVA 0xE820; ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ; PDB internal.
inline void CModule_QueryMaximizedWindowedFullscreen(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE820U)));
    target(self);
}

// RVA 0xE91C; ?DllMainInt@CModule@@QEAAHPEAUHINSTANCE__@@KPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CModule_DllMainInt(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE91CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xECC0; ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z; PDB internal.
inline void CModule_RecordJournalImpl(void* self, std::uint32_t p0, const void* p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xECC0U)));
    target(self, p0, p1, p2);
}

// RVA 0xF0F0; ?TakeLock@CLockedFactoryChild@@UEAAXXZ; PDB internal.
inline void CLockedFactoryChild_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF0F0U)));
    target(self);
}

// RVA 0xF110; ?ReleaseLock@CLockedFactoryChild@@UEAAXXZ; PDB internal.
inline void CLockedFactoryChild_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF110U)));
    target(self);
}

// RVA 0xF148; ?DeInit@StereoModuleData@@QEAAXXZ; PDB internal.
inline void StereoModuleData_DeInit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF148U)));
    target(self);
}

// RVA 0xF1A0; ?EvalAvailability@StereoModuleData@@QEAAXXZ; PDB internal.
inline void StereoModuleData_EvalAvailability(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF1A0U)));
    target(self);
}

// RVA 0xF390; ?Init@StereoModuleData@@QEAAXPEA_N0@Z; PDB internal.
inline void StereoModuleData_Init(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF390U)));
    target(self, p0, p1);
}

// RVA 0xF530; ?TakeLock@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF530U)));
    target(self);
}

// RVA 0xF544; ?SampleAdapters@CDXGIFactory@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SampleAdapters(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF544U)));
    return target(self);
}

// RVA 0xF6A8; ?SampleAdaptersWorker@CDXGIFactory@@AEAAJP6AJPEBU_D3DKMT_CLOSEADAPTER@@@ZP6AJPEBU_D3DKMT_ENUMADAPTERS2@@@ZP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SampleAdaptersWorker(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF6A8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xF970; ?FindBasicRender@CDXGIFactory@@AEAAXAEAI@Z; PDB internal.
inline void CDXGIFactory_FindBasicRender(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF970U)));
    target(self, p0);
}

// RVA 0xF9D4; ?ClearAdapters@CDXGIFactory@@AEAAXP6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z; PDB internal.
inline void CDXGIFactory_ClearAdapters(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF9D4U)));
    target(self, p0);
}

// RVA 0xFA60; ?Initialize@CDXGIFactory@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_Initialize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFA60U)));
    return target(self, p0);
}

// RVA 0xFB20; ?EnumAdapters@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapters(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFB20U)));
    return target(self, p0, p1);
}

// RVA 0xFBC0; ?IsCurrent@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsCurrent(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFBC0U)));
    return target(self);
}

// RVA 0xFC50; ?CreateSoftwareAdapter@CDXGIFactory@@UEAAJPEAUHINSTANCE__@@PEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSoftwareAdapter(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFC50U)));
    return target(self, p0, p1);
}

// RVA 0xFD2C; ?FinalRelease@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFD2CU)));
    target(self);
}

// RVA 0xFF2C; ?FinalConstruct@CDXGIFactory@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_FinalConstruct(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFF2CU)));
    return target(self);
}

// RVA 0xFFE8; ?RemoveAdapter@CDXGIFactory@@QEAAXPEAVCDXGIAdapter@@@Z; PDB internal.
inline void CDXGIFactory_RemoveAdapter(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFFE8U)));
    target(self, p0);
}

// RVA 0x100D0; ?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapters1(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x100D0U)));
    return target(self, p0, p1);
}

// RVA 0x102F8; ?InsertSwapChain@CDXGIFactory@@QEAAXPEAVCDXGISwapChain@@@Z; PDB internal.
inline void CDXGIFactory_InsertSwapChain(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x102F8U)));
    target(self, p0);
}

// RVA 0x10510; ?IsStereoEnabled@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10510U)));
    return target(self);
}

// RVA 0x10560; ?ReleaseLock@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10560U)));
    target(self);
}

// RVA 0x10720; ?MakeWindowAssociation@CDXGIFactory@@UEAAJPEAUHWND__@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_MakeWindowAssociation(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10720U)));
    return target(self, p0, p1);
}

// RVA 0x10918; ?CreateSwapChainImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainImpl(void* self, void* p0, void* p1, bool p2, void* p3, void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, bool, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10918U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x10CC4; ?CreateSwapChainValidate@CDXGIFactory@@IEAAXPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@_NPEAPEAX@Z; PDB internal.
inline void CDXGIFactory_CreateSwapChainValidate(void* self, void* p0, void* p1, void* p2, bool p3, void* p4) {
    using Fn = void (*)(void*, void*, void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10CC4U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x11138; ?AdjustEnumForHybrid@CDXGIFactory@@AEAAXXZ; PDB internal.
inline void CDXGIFactory_AdjustEnumForHybrid(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11138U)));
    target(self);
}

// RVA 0x11270; ??8?$DXGITrack@J@@QEAA_NJ@Z; PDB internal.
[[nodiscard]] inline bool DXGITrack_long__operator(void* self, std::int32_t p0) {
    using Fn = bool (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11270U)));
    return target(self, p0);
}

// RVA 0x1127C; ?IsFullscreenDDAAllowed@CDXGISwapChain@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFullscreenDDAAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1127CU)));
    return target(self);
}

// RVA 0x112E0; ??$IsFlipModel@$0A@@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFlipModel_0(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x112E0U)));
    return target(self);
}

// RVA 0x112F4; ?IsWindowedInternal@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsWindowedInternal(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x112F4U)));
    return target(self);
}

// RVA 0x11324; ?UseProxyFlip@CDXGISwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseProxyFlip(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11324U)));
    return target(self);
}

// RVA 0x11394; ?ChildDeviceInternal@CDXGISwapChain@@QEAAPEAUIUnknown@@PEAVCDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_ChildDeviceInternal(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11394U)));
    return target(self, p0);
}

// RVA 0x113F4; ?CreateSurfaceInternalExtended@CDXGISwapChain@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateSurfaceInternalExtended(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, std::uint32_t p7, void* p8, const void* p9, void* p10, bool p11) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x113F4U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11);
}

// RVA 0x114C4; ?CreateAdditionalBackBuffer@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateAdditionalBackBuffer(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x114C4U)));
    target(self, p0);
}

// RVA 0x11610; ?ResetBlitParameters@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_ResetBlitParameters(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11610U)));
    target(self);
}

// RVA 0x11688; ?ScenarioResizeBuffers@CDXGISwapChain@@IEAAJIPEBIPEBQEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioResizeBuffers(void* self, std::uint32_t p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11688U)));
    return target(self, p0, p1, p2);
}

// RVA 0x11A34; ?TransformDirtyRegions@CDXGISwapChain@@QEAAXAEAU_D3DKMT_DIRTYREGIONS@@PEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_TransformDirtyRegions(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11A34U)));
    target(self, p0, p1);
}

// RVA 0x11C50; ?ComposePartialPresentation@CDXGISwapChain@@QEAAJAEAU_D3DKMT_DIRTYREGIONS@@KAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ComposePartialPresentation(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, const void* p4, const void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11C50U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x11E94; ?IsBltRedirected@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsBltRedirected(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11E94U)));
    return target(self);
}

// RVA 0x11EB4; ?RotateBackBufferIdentities@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_RotateBackBufferIdentities(void* self, const void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11EB4U)));
    return target(self, p0, p1);
}

// RVA 0x11FF0; ?PresentImplCore@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@AEA_N44@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentImplCore(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, void* p5, void* p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11FF0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x145B0; ?ValidatePresent@CDXGISwapChain@@QEAAJPEBUSPresentArgs@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@PEAUIDXGIResource@@AEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ValidatePresent(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, const void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x145B0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x1490C; ?MakeWindowAssociation@CDXGISwapChain@@QEAAXI@Z; PDB internal.
inline void CDXGISwapChain_MakeWindowAssociation(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1490CU)));
    target(self, p0);
}

// RVA 0x1493C; ?IsMaximizedWindowedFullscreenEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedFullscreenEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1493CU)));
    return target(self);
}

// RVA 0x14AE0; ?UCBreakCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14AE0U)));
    target(self);
}

// RVA 0x14AE0; ?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ; PDB internal.
inline void CDXGISwapChain_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14AE0U)));
    target(self);
}

// RVA 0x150C4; ?FinalConstruct@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGISwapChain_FinalConstruct(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x150C4U)));
    target(self, p0);
}

// RVA 0x15644; ?IsCompositionBinding@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCompositionBinding(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15644U)));
    return target(self);
}

// RVA 0x15678; ?BindToDwm@CDXGISwapChain@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_BindToDwm(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15678U)));
    return target(self);
}

// RVA 0x15B7C; ?CreateProxiesAndActivateFlip@CDXGISwapChain@@IEAAXPEBI_N1@Z; PDB internal.
inline void CDXGISwapChain_CreateProxiesAndActivateFlip(void* self, const void* p0, bool p1, bool p2) {
    using Fn = void (*)(void*, const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15B7CU)));
    target(self, p0, p1, p2);
}

// RVA 0x15D0C; ?CreateBuffers@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBIPEBQEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_CreateBuffers(void* self, void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15D0CU)));
    target(self, p0, p1, p2);
}

// RVA 0x16FAC; ?InitDirectFlip@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitDirectFlip(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16FACU)));
    target(self);
}

// RVA 0x17170; ?FinalRelease@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17170U)));
    target(self);
}

// RVA 0x173E8; ?DestroyPrimarySurface@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyPrimarySurface(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x173E8U)));
    target(self);
}

// RVA 0x17428; ?DestroyFocusProxyWindow@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyFocusProxyWindow(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17428U)));
    target(self);
}

// RVA 0x17470; ?DestroyBackBuffers@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyBackBuffers(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17470U)));
    target(self);
}

// RVA 0x175AC; ?UnbindFromDwm@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_UnbindFromDwm(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x175ACU)));
    target(self);
}

// RVA 0x17730; ?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetBuffer(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17730U)));
    return target(self, p0, p1, p2);
}

// RVA 0x17870; ?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17870U)));
    return target(self, p0);
}

// RVA 0x17A00; ?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetLastPresentCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17A00U)));
    return target(self, p0);
}

// RVA 0x17AF0; ?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentDWM(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, std::uint32_t p4, const void* p5, void* p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, std::uint32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17AF0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x17DD0; ?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17DD0U)));
    return target(self, p0);
}

// RVA 0x180A0; ?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMultiplaneOverlayCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180A0U)));
    return target(self, p0);
}

// RVA 0x18120; ?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetHardwareProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18120U)));
    return target(self, p0);
}

// RVA 0x18150; ?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetResourceParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18150U)));
    return target(self, p0, p1);
}

// RVA 0x181A0; ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x181A0U)));
    target(self);
}

// RVA 0x181F0; ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x181F0U)));
    target(self);
}

// RVA 0x18240; ?DestroyOwnedBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_DestroyOwnedBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18240U)));
    target(p0);
}

// RVA 0x1829C; ?close@SafeHANDLE@@QEAAXXZ; PDB internal.
inline void SafeHANDLE_close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1829CU)));
    target(self);
}

// RVA 0x182E0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_2fb030a0edf33b70(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x182E0U)));
    return target(self);
}

// RVA 0x18338; ?Unlock@ObjectLock@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void ObjectLock_Unlock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18338U)));
    target(self);
}

// RVA 0x18434; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAAEAAC@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_8a0474fabb443e95(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18434U)));
    return target(self);
}

// RVA 0x18458; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IHKAAAE@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____51483292643d85a4(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18458U)));
    return target(p0);
}

// RVA 0x186E4; ?CopyTo@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAJPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComPtrBase_struct_IDXGIResource__CopyTo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x186E4U)));
    return target(self, p0);
}

// RVA 0x18788; ?NotifyAll@NotificationRegistry@@QEBAXXZ; PDB internal.
inline void NotificationRegistry_NotifyAll(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18788U)));
    target(self);
}

// RVA 0x187BC; ?InsertNotificationRecord@NotificationRegistry@@AEAAJPEAUNotificationRecord@1@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_InsertNotificationRecord(void* self, void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x187BCU)));
    return target(self, p0, p1);
}

// RVA 0x18860; ?RegisterEvent@NotificationRegistry@@QEAAJPEAX_NPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_RegisterEvent(void* self, void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18860U)));
    return target(self, p0, p1, p2);
}

// RVA 0x188A8; ?Notify@NotificationRecord@NotificationRegistry@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_Notify(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x188A8U)));
    return target(self);
}

// RVA 0x188DC; ?Unlock@?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAAXXZ; PDB internal.
inline void CComCritSecLock_class_ATL__CComCriticalSection__Unlock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x188DCU)));
    target(self);
}

// RVA 0x1895C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IIHKAACC@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@USAPIETWHelper@?1??EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_e1d72c1763e8f2c6(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1895CU)));
    return target(self, p0);
}

// RVA 0x1895C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_da660084af4938e2(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1895CU)));
    return target(self, p0);
}

// RVA 0x189A4; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IIHKAACC@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@USAPIETWHelper@?1??EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_65216e9bebc49365(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x189A4U)));
    return target(self);
}

// RVA 0x18DB8; ?GetDescImpl@CDXGIOutputBase@@KAJAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputBase_GetDescImpl(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18DB8U)));
    return target(p0, p1);
}

// RVA 0x18F30; ?ApplyCompatResolutionQuirking@@YAXPEAI0@Z; PE export.
inline void global_ApplyCompatResolutionQuirking(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18F30U)));
    target(p0, p1);
}

// RVA 0x19088; ?ExecuteObjectMain@CAtlComModule@ATL@@QEAAX_N@Z; PDB internal.
inline void CAtlComModule_ExecuteObjectMain(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19088U)));
    target(self, p0);
}

// RVA 0x192C4; ?Init@CComCriticalSection@ATL@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CComCriticalSection_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x192C4U)));
    return target(self);
}

// RVA 0x192EC; ?RemoveAll@?$CSimpleArray@GV?$CSimpleArrayEqualHelper@G@ATL@@@ATL@@QEAAXXZ; PDB internal.
inline void CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short____RemoveAll(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x192ECU)));
    target(self);
}

// RVA 0x194E8; ?RetrieveKMTHandle@@YAIPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_RetrieveKMTHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x194E8U)));
    return target(p0);
}

// RVA 0x19588; ?MaximizedWindowedFullscreenGame@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_MaximizedWindowedFullscreenGame() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19588U)));
    return target();
}

// RVA 0x196CC; ?QueryMaximizedWindowedModeFromGameConfigStore@@YA_NPEAUIGameConfigStore@ExecutionModel@@@Z; PDB internal.
[[nodiscard]] inline bool global_QueryMaximizedWindowedModeFromGameConfigStore(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x196CCU)));
    return target(p0);
}

// RVA 0x19790; ?DestroyMutex@CDXGIMutexInSeparateThread@@QEAAXXZ; PDB internal.
inline void CDXGIMutexInSeparateThread_DestroyMutex(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19790U)));
    target(self);
}

// RVA 0x197F4; ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAXXZ; PDB internal.
inline void ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__CleanupThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x197F4U)));
    target(self);
}

// RVA 0x197F4; ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAXXZ; PDB internal.
inline void ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__CleanupThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x197F4U)));
    target(self);
}

// RVA 0x19900; ?Set@AutoHRGN@@QEAAAEAV1@PEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline void* AutoHRGN_Set(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19900U)));
    return target(self, p0);
}

// RVA 0x19984; ?Combine@AutoHRGN@@QEAAHPEAUHRGN__@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t AutoHRGN_Combine(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19984U)));
    return target(self, p0, p1);
}

// RVA 0x19D74; ?New@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@SAPEAV1@PEAXPEAVCDXGIOutput@@P6AX10@Z@Z; PDB internal.
[[nodiscard]] inline void* CDXGIIUnknownNotifier_void__class_CDXGIOutput__New(void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19D74U)));
    return target(p0, p1, p2);
}

// RVA 0x19E00; ?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19E00U)));
    return target(self);
}

// RVA 0x19E50; ?ForgetThisPrimary@CDXGIOutput@@SAXPEAV1@PEAX@Z; PDB internal.
inline void CDXGIOutput_ForgetThisPrimary(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19E50U)));
    target(p0, p1);
}

// RVA 0x19F5C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADEC@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____e57a9b4f4debd469(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19F5CU)));
    return target(p0);
}

// RVA 0x19F8C; ?IsRemoteDevice@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsRemoteDevice() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19F8CU)));
    return target();
}

// RVA 0x1A0A8; ?IsWARP@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsWARP(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A0A8U)));
    return target(p0);
}

// RVA 0x1A120; ??3@YAXPEAX0@Z; PE export.
inline void global_operator_delete_2(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(p0, p1);
}

// RVA 0x1A120; ?DeviceCompletedHWNDFullscreenTransition@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXXZ; PE export.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_388c3019b317361a(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self);
}

// RVA 0x1A120; ?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ; PE export.
inline void CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__s_ba7baf54cb5cbbab(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self);
}

// RVA 0x1A120; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ; PE export.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self);
}

// RVA 0x1A120; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ; PE export.
inline void CMTUseCountedObject_class_CDXGISwapChain__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self);
}

// RVA 0x1A120; ?LUCBeginLayerDestruction@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ; PE export.
inline void CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D_ebba356295e18bef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self);
}

// RVA 0x1A120; ?ReleaseResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z; PE export.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_2df9a045005932cd(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self, p0);
}

// RVA 0x1A120; ?SetTransitionalPrimaryResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z; PE export.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_7daa07dda1ad4b04(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self, p0);
}

// RVA 0x1A120; ?UCBreakCyclicReferences@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXXZ; PE export.
inline void CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_0e088b5e97d0d2a8(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self);
}

// RVA 0x1A120; ?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ; PE export.
inline void CPublicUseCountWatcher_UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self);
}

// RVA 0x1A120; ?UCEstablishCyclicReferences@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXXZ; PE export.
inline void CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_ec96eca5ddff04d8(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self);
}

// RVA 0x1A120; ?Unmap@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@I@Z; PE export.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_b826b4fdb3af8953(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self, p0, p1);
}

// RVA 0x1A120; ?Unmap@CSourceBitsDIBSection@@UEAAXXZ; PE export.
inline void CSourceBitsDIBSection_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A120U)));
    target(self);
}

// RVA 0x1A278; ?GetConfigValueFromBuffer@@YAIPEBXK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_GetConfigValueFromBuffer(const void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A278U)));
    return target(p0, p1);
}

// RVA 0x1A2D0; ?ConvertToKMT@CDXGISwapChain@@SAXPEBUDXGI_MULTIPLANE_OVERLAY_ATTRIBUTES@@PEAU_D3DKMT_MULTIPLANE_OVERLAY_ATTRIBUTES3@@@Z; PDB internal.
inline void CDXGISwapChain_ConvertToKMT(const void* p0, void* p1) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A2D0U)));
    target(p0, p1);
}

// RVA 0x1A350; ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A350U)));
    return target();
}

// RVA 0x1A360; ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A360U)));
    return target();
}

// RVA 0x1A370; ?FlushDevice@CDXGIIndirectSwapChain@@AEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_FlushDevice(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A370U)));
    target(self);
}

// RVA 0x1A3EC; ?HResultFromNT@CDXGIIndirectSwapChain@@CAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_HResultFromNT(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A3ECU)));
    return target(p0);
}

// RVA 0x1A40C; ?ReleaseOwnershipImpl@CDXGIOutput@@QEAAX_N@Z; PDB internal.
inline void CDXGIOutput_ReleaseOwnershipImpl(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A40CU)));
    target(self, p0);
}

// RVA 0x1A630; ?UnregisterOcclusionStatus@CDXGIFactory@@UEAAXK@Z; PDB internal.
inline void CDXGIFactory_UnregisterOcclusionStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A630U)));
    target(self, p0);
}

// RVA 0x1A694; ?Unregister@NotificationRegistry@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_Unregister(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A694U)));
    return target(self, p0);
}

// RVA 0x1A6D4; ?PrepUser@CPrepWin32Sentinel@CDXGISwapChain@@AEAAJAEBUDXGI_OUTPUT_DESC@@PEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPrepWin32Sentinel_PrepUser(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A6D4U)));
    return target(self, p0, p1);
}

// RVA 0x1A740; ?PrepWin32AndReturnAddRefedOutput@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_NPEAPEAV3@@Z; PDB internal.
inline void CPrepWin32Sentinel_PrepWin32AndReturnAddRefedOutput(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, std::uint32_t p4, bool p5, void* p6) {
    using Fn = void (*)(void*, void*, const void*, void*, std::uint32_t, std::uint32_t, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A740U)));
    target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x1AA28; ?GetHMonitor@CDXGIOutput@@QEAAPEAUHMONITOR__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGIOutput_GetHMonitor(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA28U)));
    return target(self);
}

// RVA 0x1AA80; ?FindClosestMatchingModeDwm@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeDwm(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1AAE0; ?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetVBlankEvent(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AAE0U)));
    return target(self, p0);
}

// RVA 0x1ABBC; ?ApplyHighDPIAwareShim@@YAXPEAUHMONITOR__@@@Z; PDB internal.
inline void global_ApplyHighDPIAwareShim(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ABBCU)));
    target(p0);
}

// RVA 0x1AC24; ?ReleaseHybridFSSurfaces@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_ReleaseHybridFSSurfaces(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AC24U)));
    target(self);
}

// RVA 0x1ACF0; ?CreateFullscreenObjects@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateFullscreenObjects(void* self, void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, const void* p4) {
    using Fn = void (*)(void*, void*, const void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ACF0U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1AFF0; ?CreateDriverCompatiblePrimary@CDXGISwapChain@@IEAAPEAUIDXGIResource@@PEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@PEBI@Z; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_CreateDriverCompatiblePrimary(void* self, void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, const void* p6) {
    using Fn = void* (*)(void*, void*, const void*, std::uint32_t, std::uint32_t, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AFF0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x1B2DC; ?ResizeWindow@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@J@Z; PDB internal.
inline void CDXGISwapChain_ResizeWindow(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B2DCU)));
    target(self, p0, p1);
}

// RVA 0x1B344; ?ScenarioEnterOrLeaveFullscreen@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioEnterOrLeaveFullscreen(void* self, void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B344U)));
    return target(self, p0, p1);
}

// RVA 0x1B760; ?GetContainingOutputImpl@CDXGISwapChain@@QEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetContainingOutputImpl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B760U)));
    return target(self, p0);
}

// RVA 0x1B7E0; ?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetFullscreenState(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B7E0U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFullscreenState(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BAE8; ?GetFullscreenStateNonInvasive@CDXGISwapChain@@QEAAXPEAH@Z; PDB internal.
inline void CDXGISwapChain_GetFullscreenStateNonInvasive(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAE8U)));
    target(self, p0);
}

// RVA 0x1BB10; ?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetContainingOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB10U)));
    return target(self, p0);
}

// RVA 0x1BBBC; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_ee4f32b7fd7de83d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBBCU)));
    return target(self);
}

// RVA 0x1BC14; ?SetPrimarySurfacePrivateData@@YAXPEAUIDXGIResource@@IAEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
inline void global_SetPrimarySurfacePrivateData(void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC14U)));
    target(p0, p1, p2);
}

// RVA 0x1BC80; ?BuildBackBufferPrimaryDescs@CDXGISwapChain@@KAXPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBUDXGI_MODE_DESC1@@IAEAVCDDI_PRIMARY_DESC@@3@Z; PDB internal.
inline void CDXGISwapChain_BuildBackBufferPrimaryDescs(void* p0, void* p1, const void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = void (*)(void*, void*, const void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC80U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BDB8; ?flip_compatible@CDDI_PRIMARY_DESC@@QEBA_NAEBV1@@Z; PDB internal.
[[nodiscard]] inline bool CDDI_PRIMARY_DESC_flip_compatible(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDB8U)));
    return target(self, p0);
}

// RVA 0x1BEBC; ??8@YA_NAEBUDXGI_DDI_MODE_DESC@@0@Z; PDB internal.
[[nodiscard]] inline bool global_operator(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BEBCU)));
    return target(p0, p1);
}

// RVA 0x1BF84; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_8f98036642fdab12(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BF84U)));
    return target(self);
}

// RVA 0x1BFB0; ?RegisterOcclusionStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterOcclusionStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BFB0U)));
    return target(self, p0, p1);
}

// RVA 0x1C060; ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChain(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C060U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1C110; ?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWM(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C110U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1C2DC; ?LogCreateSwapChainDWMEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChainDWM@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainDWMEvent(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C2DCU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x1C3B0; ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChainDWM@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainEvent(void* self, const void* p0, void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C3B0U)));
    target(self, p0, p1, p2);
}

// RVA 0x1C4AC; ?DescToDesc1@CDXGISwapChain@@SAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z; PDB internal.
inline void CDXGISwapChain_DescToDesc1(const void* p0, void* p1, void* p2) {
    using Fn = void (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C4ACU)));
    target(p0, p1, p2);
}

// RVA 0x1C510; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024882___cla_0a431dc0f710b3fa(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C510U)));
    return target(self);
}

// RVA 0x1C534; ?Init@OcclusionModuleData@@QEAAXXZ; PDB internal.
inline void OcclusionModuleData_Init(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C534U)));
    target(self);
}

// RVA 0x1C5C4; ?BlitOcclusionWarn@CLazyModule@@QEAAXPEAVCDXGIFactory@@@Z; PDB internal.
inline void CLazyModule_BlitOcclusionWarn(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C5C4U)));
    target(self, p0);
}

// RVA 0x1CED4; ?CheckOcclusion@CDXGIFactory@@SAJPEAUHWND__@@0PEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CheckOcclusion(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CED4U)));
    return target(p0, p1, p2);
}

// RVA 0x1D330; ?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D330U)));
    return target(self, p0, p1);
}

// RVA 0x1D3C0; ?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AcquireBuffer(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D3C0U)));
    return target(self, p0, p1);
}

// RVA 0x1E2E0; ?what@exception@@UEBAPEBDXZ; PDB internal.
[[nodiscard]] inline const void* exception_what(const void* self) {
    using Fn = const void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E2E0U)));
    return target(self);
}

// RVA 0x203C0; ?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z; PDB internal.
inline void CDXGIOutputDuplication_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x203C0U)));
    target(self, p0);
}

// RVA 0x203F0; ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x203F0U)));
    return target(self, p0, p1);
}

// RVA 0x203F0; ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x203F0U)));
    return target(self, p0, p1);
}

// RVA 0x20460; ?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z; PDB internal.
inline void CDXGIBaseAdapter_RetireUsage(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20460U)));
    target(self, p0);
}

// RVA 0x20480; ?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
inline void CSourceBitsDIBSection_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20480U)));
    target(self, p0);
}

// RVA 0x20490; ?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
inline void CSourceBitsDIBSection_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20490U)));
    target(self, p0, p1);
}

// RVA 0x204F0; ?GetLockCount@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_GetLockCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x204F0U)));
    return target(self);
}

// RVA 0x20500; ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20500U)));
    return target(self);
}

// RVA 0x20500; ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@MEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20500U)));
    return target(self);
}

// RVA 0x20560; ?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIAdapter__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20560U)));
    return target(self);
}

// RVA 0x20560; ?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIFactory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20560U)));
    return target(self);
}

// RVA 0x20560; ?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGILightweightDevice__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20560U)));
    return target(self);
}

// RVA 0x20560; ?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20560U)));
    return target(self);
}

// RVA 0x20560; ?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutputDuplication__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20560U)));
    return target(self);
}

// RVA 0x20700; ?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20700U)));
    return target(self);
}

// RVA 0x20700; ?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20700U)));
    return target(self);
}

// RVA 0x20700; ?AddRef@InterfaceAndModuleRef@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t InterfaceAndModuleRef_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20700U)));
    return target(self);
}

// RVA 0x20730; ?CheckMultiplaneOverlaySupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_ce8a9a623fa40106(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20730U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x20760; ?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_POOL_DESC@@PEAPEAUIDXGISwapPool@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapPoolInternal(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20760U)));
    return target(self, p0, p1, p2);
}

// RVA 0x207B0; ?CreateSubresourceSurface@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAPEAUIDXGISurface2@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_ff28f5522eab36a3(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0, p1);
}

// RVA 0x207B0; ?GetContextResolver@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_7ac4b70c6233f501(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0);
}

// RVA 0x207B0; ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3__GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0);
}

// RVA 0x207B0; ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5__GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0);
}

// RVA 0x207B0; ?GetSharedHandle@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_066eadc0c6a14d65(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0);
}

// RVA 0x207B0; ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3__GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0);
}

// RVA 0x207B0; ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5__GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0);
}

// RVA 0x207B0; ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJPEAI@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3__GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0);
}

// RVA 0x207B0; ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJPEAI@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5__GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0);
}

// RVA 0x207B0; ?Map@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_4fa6c7b673cc0986(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x207B0; ?Map@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_9cf7e438fdb820cc(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0, p1);
}

// RVA 0x207B0; ?PresentMultiplaneOverlay@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_4487dc4aaf0bada6(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x207B0; ?SetEvictionPriority@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJI@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_6f9c5cd58562f0eb(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0);
}

// RVA 0x207B0; ?SetHardwareProtection@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@H@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_d9a163c386a1ec43(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self, p0, p1);
}

// RVA 0x207B0; ?Unmap@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_2a3cd40465134cfd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207B0U)));
    return target(self);
}

// RVA 0x207C0; ?GetCreationFlags@CDXGIFactory@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIFactory_GetCreationFlags(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207C0U)));
    return target(self);
}

// RVA 0x20830; ?GetHardwareProtectionCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAH0@Z; PDB internal.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_336482e477c9b9c2(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20830U)));
    target(self, p0, p1);
}

// RVA 0x208D0; ?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ; PE export.
[[nodiscard]] inline void* CDXGIAdapter_GetRdpAdapter(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208D0U)));
    return target(self);
}

// RVA 0x208D0; ?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__s_ff2d3d07c9f7c830(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208D0U)));
    return target(self);
}

// RVA 0x208D0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208D0U)));
    return target(self);
}

// RVA 0x208D0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChain__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208D0U)));
    return target(self);
}

// RVA 0x208D0; ?LUCCompleteLayerConstruction@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D_6013dbad9a6d6c3c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208D0U)));
    return target(self);
}

// RVA 0x208D0; ?PIXBeginCapture@@YAJIPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t global_PIXBeginCapture(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208D0U)));
    return target(p0, p1);
}

// RVA 0x208D0; ?PIXEndCapture@@YAJH@Z; PE export.
[[nodiscard]] inline std::int32_t global_PIXEndCapture(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208D0U)));
    return target(p0);
}

// RVA 0x208D0; ?PIXGetCaptureState@@YAIXZ; PE export.
[[nodiscard]] inline std::uint32_t global_PIXGetCaptureState() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208D0U)));
    return target();
}

// RVA 0x208D0; ?RotateResourceIdentities@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_d425e5b52deff769(void* self, void* p0, const void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x208E0; ?GetEvictionPriority@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_246fe3bfcf2b1dbf(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208E0U)));
    return target(self, p0);
}

// RVA 0x208E0; ?GetUsage@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_0358699f28aeeba9(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208E0U)));
    return target(self, p0);
}

// RVA 0x208F0; ?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIFactory_GetVidPnSourceId(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208F0U)));
    return target(self, p0);
}

// RVA 0x20D30; ?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D30U)));
    return target(self);
}

// RVA 0x20D30; ?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChain__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D30U)));
    return target(self);
}

// RVA 0x20D40; ?UCAddUse@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D_140e5f4a65a7f68b(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D40U)));
    return target(self);
}

// RVA 0x20D50; ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D50U)));
    return target();
}

// RVA 0x20D60; ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D60U)));
    return target();
}

// RVA 0x20D60; ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D60U)));
    return target();
}

// RVA 0x20D70; ??_FAutoHRGN@@QEAAXXZ; PDB internal.
inline void AutoHRGN__default_constructor_closure(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D70U)));
    target(self);
}

// RVA 0x20D90; ?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateFrameDuration(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D90U)));
    return target(self, p0);
}

// RVA 0x20DA0; ?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGILightweightDevice_GetKernelContextHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DA0U)));
    return target(self);
}

// RVA 0x20DB0; ?GetParent@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DB0U)));
    return target(self, p0, p1);
}

// RVA 0x20DB0; ?GetParent@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DB0U)));
    return target(self, p0, p1);
}

// RVA 0x20DE0; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DE0U)));
    return target();
}

// RVA 0x20DE0; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DE0U)));
    return target();
}

// RVA 0x20DE0; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DE0U)));
    return target();
}

// RVA 0x20DE0; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DE0U)));
    return target();
}

// RVA 0x20DE0; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DE0U)));
    return target();
}

// RVA 0x20DF0; ?AddRef@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGI2Display__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DF0U)));
    return target(self);
}

// RVA 0x20DF0; ?AddRef@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGI2Enumeration__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DF0U)));
    return target(self);
}

// RVA 0x20DF0; ?AddRef@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGI2Factory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DF0U)));
    return target(self);
}

// RVA 0x20DF0; ?AddRef@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_f536b13a4fd8890a(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DF0U)));
    return target(self);
}

// RVA 0x20E00; ?GetDesc@CDXGI2Display@@UEAAJPEAUDXGI2_PREVIEW_DISPLAY_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGI2Display_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20E00U)));
    return target(self, p0);
}

// RVA 0x31018; ?LogMultiSwapChainPresentEvent@CDXGITelemetryHelper@@QEAAXXZ; PDB internal.
inline void CDXGITelemetryHelper_LogMultiSwapChainPresentEvent(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31018U)));
    target(self);
}

// RVA 0x310BC; ?SetPreviousBackBufferInitialized@CDXGISwapChain@@IEAAXI@Z; PDB internal.
inline void CDXGISwapChain_SetPreviousBackBufferInitialized(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x310BCU)));
    target(self, p0);
}

// RVA 0x310EC; ?TransitionBackBuffer0ForProtection@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_TransitionBackBuffer0ForProtection(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x310ECU)));
    return target(self);
}

// RVA 0x31268; ?ConvertInvalidPresentCountToZero@CDXGISwapChain@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_ConvertInvalidPresentCountToZero(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31268U)));
    return target(self, p0);
}

// RVA 0x31294; ?SetFlipRedirected@CDXGISwapChain@@QEAAX_N@Z; PDB internal.
inline void CDXGISwapChain_SetFlipRedirected(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31294U)));
    target(self, p0);
}

// RVA 0x31434; ?IsDWMPlane@CDXGISwapChain@@AEBA_NI@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsDWMPlane(const void* self, std::uint32_t p0) {
    using Fn = bool (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31434U)));
    return target(self, p0);
}

// RVA 0x31530; ?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31530U)));
    return target(self, p0, p1);
}

// RVA 0x31560; ?UCEstablishCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31560U)));
    target(self);
}

// RVA 0x31560; ?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ; PDB internal.
inline void CDXGISwapChain_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31560U)));
    target(self);
}

// RVA 0x315A4; ?GetFrameStatisticsDWMImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsDWMImpl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x315A4U)));
    return target(self, p0);
}

// RVA 0x31680; ?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31680U)));
    return target(self, p0);
}

// RVA 0x31B10; ?GetSwapChain@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* CLazyModule_GetSwapChain(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31B10U)));
    return target(self, p0);
}

// RVA 0x31C28; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_20989e01904ae708(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31C28U)));
    return target(self);
}

// RVA 0x31C68; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_0b8b0a5de3dac1c9(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31C68U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_59b4e123dfadc517(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_a24d862c27842dbc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_494685a3e083f32b(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_6eed2d5d6d51fee1(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_4b4022f69f3fa872(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_bf970912e96871fe(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetColorSpace@CDXGISwapChain@@UEAAJW4DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS@@@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_cf72ce4f6cc48f23(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetDestSize@CDXGISwapChain@@UEAAJII@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_bdf09152f2528b00(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_dc23d1ebf722464a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetSourceSize@CDXGISwapChain@@UEAAJII@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_50f7ab8e7ec1bf8d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CB0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_e33f5e30797aaa3e(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CB0U)));
    return target(self);
}

// RVA 0x31CE4; ?SwapChainIndexToPresent@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__SwapChainIndexToPresent(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CE4U)));
    return target(self);
}

// RVA 0x31D18; ?Retrieve@CPrivateData@@QEBAXPEAX@Z; PDB internal.
inline void CPrivateData_Retrieve(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31D18U)));
    target(self, p0);
}

// RVA 0x31F1C; ?RotateBackBufferIdentities@?$CRotateBackBufferIdentities@UCDXGISwapChainWrapper@@@@QEAAJ_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper__RotateBackBufferIdentities(void* self, bool p0) {
    using Fn = std::int32_t (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31F1CU)));
    return target(self, p0);
}

// RVA 0x3215C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____0018e7210d9d8e7f(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3215CU)));
    return target(p0);
}

// RVA 0x321C4; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____ddb42e2198b37b45(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x321C4U)));
    return target(p0);
}

// RVA 0x32220; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____40043acae454ffa0(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32220U)));
    return target(p0);
}

// RVA 0x32278; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____e1c6cdd49e85e292(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32278U)));
    return target(p0);
}

// RVA 0x322C8; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____bec54200b2aceff7(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x322C8U)));
    return target(p0);
}

// RVA 0x32468; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_3026ed4bea6135eb(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32468U)));
    return target(self);
}

// RVA 0x324B4; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAD@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_6ea7817d8b94e45e(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x324B4U)));
    return target(self);
}

// RVA 0x32500; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAACH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_7ec2360c680c72fd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32500U)));
    return target(self);
}

// RVA 0x32544; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270490___cla_0e0fdaddf8857b5d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32544U)));
    return target(self);
}

// RVA 0x32580; ?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_AcquireNextFrame(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32580U)));
    return target(self, p0, p1, p2);
}

// RVA 0x32F18; ?ConvertNTStatusToHResult@CDXGIOutputDuplication@@AEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_ConvertNTStatusToHResult(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32F18U)));
    return target(self, p0);
}

// RVA 0x32F94; ?FinalRelease@CDXGIOutputDuplication@@QEAAXXZ; PDB internal.
inline void CDXGIOutputDuplication_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32F94U)));
    target(self);
}

// RVA 0x33120; ?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFrameDirtyRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33120U)));
    return target(self, p0, p1, p2);
}

// RVA 0x33310; ?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFrameMoveRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33310U)));
    return target(self, p0, p1, p2);
}

// RVA 0x33360; ?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFramePointerShape(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33360U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x33550; ?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33550U)));
    return target(self, p0, p1);
}

// RVA 0x3356C; ?Initialize@CDXGIOutputDuplication@@QEAAJPEAUIUnknown@@PEAVCDXGIBaseAdapter@@PEAVCDXGIOutput@@AEBUDXGI_OUTDUPL_DESC@@IPEBW4DXGI_FORMAT@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_Initialize(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, const void* p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3356CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x33D44; ?IsEqualObject@?$CComPtrBase@UIDXGISurface@@@ATL@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CComPtrBase_struct_IDXGISurface__IsEqualObject(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33D44U)));
    return target(self, p0);
}

// RVA 0x33E30; ?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_MapDesktopSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33E30U)));
    return target(self, p0);
}

// RVA 0x34000; ?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_ReleaseFrame(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34000U)));
    return target(self);
}

// RVA 0x342F0; ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIOutput__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x342F0U)));
    target(self);
}

// RVA 0x34310; ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIOutput__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34310U)));
    target(self);
}

// RVA 0x34330; ?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_UnMapDesktopSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34330U)));
    return target(self);
}

// RVA 0x34438; ?WarpBeginSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@@Z; PDB internal.
inline void CDXGIOutputDuplication_WarpBeginSystemMemoryCreation(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34438U)));
    target(self, p0);
}

// RVA 0x34474; ?WarpEndSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@J@Z; PDB internal.
inline void CDXGIOutputDuplication_WarpEndSystemMemoryCreation(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34474U)));
    target(self, p0, p1);
}

// RVA 0x34760; ?CreateMandatoryAcl@@YAJPEAXPEAPEAU_ACL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateMandatoryAcl(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34760U)));
    return target(p0, p1);
}

// RVA 0x34870; ?DxSecurityAttributesCreate@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z; PDB internal.
inline void global_DxSecurityAttributesCreate(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34870U)));
    target(p0);
}

// RVA 0x349D8; ?InitMutex@CDXGIMutexInSeparateThread@@QEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIMutexInSeparateThread_InitMutex(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x349D8U)));
    return target(self, p0);
}

// RVA 0x34B2C; ?InitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__InitThread(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34B2CU)));
    return target(self);
}

// RVA 0x34CAC; ?SetHandleIntegrityLevel@@YAJPEAX0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SetHandleIntegrityLevel(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34CACU)));
    return target(p0, p1);
}

// RVA 0x34E38; ?AtlComPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* ATL_AtlComPtrAssign(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34E38U)));
    return target(self, p0, p1);
}

// RVA 0x34E94; ?ETWWrite@CDXGIAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIAdapter_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34E94U)));
    target(self);
}

// RVA 0x34F40; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34F40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x350E0; ?InlineIsEqualUnknown@ATL@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_InlineIsEqualUnknown(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x350E0U)));
    return target(self, p0);
}

// RVA 0x35110; ?IsLda@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_IsLda(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35110U)));
    return target(self);
}

// RVA 0x35140; ?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_MismatchedVendorLda(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35140U)));
    return target(self);
}

// RVA 0x35230; ?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDestructionNotifier_RegisterDestructionCallback(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35230U)));
    return target(self, p0, p1, p2);
}

// RVA 0x352D0; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x352D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x352EC; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x352ECU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x355D0; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput5@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput5__SetPr_5e1c1d28ab3425e8(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x355D0U)));
    return target(self, p0, p1);
}

// RVA 0x35690; ?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDestructionNotifier_UnregisterDestructionCallback(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35690U)));
    return target(self, p0);
}

// RVA 0x359F0; ?next@OutputEnumerator@@QEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* OutputEnumerator_next(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x359F0U)));
    return target(self);
}

// RVA 0x35DD0; ??$CopyDMF@$00@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_1(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35DD0U)));
    target(p0, p1);
}

// RVA 0x35DE0; ??$CopyDMF@$01@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_2(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35DE0U)));
    target(p0, p1);
}

// RVA 0x35DF0; ??$CopyDMF@$02@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_3(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35DF0U)));
    target(p0, p1);
}

// RVA 0x35E10; ??$CopyDMF@$03@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_4(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35E10U)));
    target(p0, p1);
}

// RVA 0x35E30; ??$CopyDMF@$0A@@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_0(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35E30U)));
    target(p0, p1);
}

// RVA 0x35E40; ??$EqualDMF@$00@@YA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_1(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35E40U)));
    return target(p0, p1);
}

// RVA 0x35E50; ??$EqualDMF@$01@@YA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_2(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35E50U)));
    return target(p0, p1);
}

// RVA 0x35E60; ??$EqualDMF@$02@@YA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_3(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35E60U)));
    return target(p0, p1);
}

// RVA 0x35E80; ??$EqualDMF@$03@@YA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_4(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35E80U)));
    return target(p0, p1);
}

// RVA 0x35EA0; ??$EqualDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_0(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35EA0U)));
    return target(p0, p1);
}

// RVA 0x364E0; ??$Sample@$09@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_10(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x364E0U)));
    target(p0, p1);
}

// RVA 0x36590; ??$Sample@$0BI@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_24(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36590U)));
    target(p0, p1);
}

// RVA 0x36610; ??$Sample@$0BM@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_28(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36610U)));
    target(p0, p1);
}

// RVA 0x36610; ??$Sample@$0BN@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_29(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36610U)));
    target(p0, p1);
}

// RVA 0x36640; ??$Sample@$0FI@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_88(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36640U)));
    target(p0, p1);
}

// RVA 0x36690; ??$Sample@$0FJ@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_89(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36690U)));
    target(p0, p1);
}

// RVA 0x36720; ??$Sample@$0FH@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_87(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36720U)));
    target(p0, p1);
}

// RVA 0x36720; ??$Sample@$0FL@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_91(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36720U)));
    target(p0, p1);
}

// RVA 0x36780; ??$StretchScanline@$09$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36780U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36814; ??$StretchScanline@$09$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36814U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x368B0; ??$StretchScanline@$09$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x368B0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x368B0; ??$StretchScanline@$09$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x368B0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x3694C; ??$StretchScanline@$09$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3694CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x369E8; ??$StretchScanline@$09$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x369E8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36A84; ??$StretchScanline@$09$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36A84U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36A84; ??$StretchScanline@$09$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36A84U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36A84; ??$StretchScanline@$09$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36A84U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36B20; ??$StretchScanline@$09$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36B20U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36BBC; ??$StretchScanline@$0BI@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36BBCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36C50; ??$StretchScanline@$0BI@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36C50U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36D00; ??$StretchScanline@$0BI@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36D00U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36D00; ??$StretchScanline@$0BI@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36D00U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36DB0; ??$StretchScanline@$0BI@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36DB0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36E60; ??$StretchScanline@$0BI@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36E60U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36F10; ??$StretchScanline@$0BI@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36F10U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36FC0; ??$StretchScanline@$0BI@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36FC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36FC0; ??$StretchScanline@$0BI@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36FC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x36FC0; ??$StretchScanline@$0BI@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36FC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37070; ??$StretchScanline@$0BM@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37070U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37070; ??$StretchScanline@$0BN@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37070U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37104; ??$StretchScanline@$0BM@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37104U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37104; ??$StretchScanline@$0BM@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37104U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37104; ??$StretchScanline@$0BN@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37104U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37104; ??$StretchScanline@$0BN@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37104U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x371B4; ??$StretchScanline@$0BM@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x371B4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x371B4; ??$StretchScanline@$0BN@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x371B4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37264; ??$StretchScanline@$0BM@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37264U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37264; ??$StretchScanline@$0BM@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37264U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37264; ??$StretchScanline@$0BM@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37264U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37264; ??$StretchScanline@$0BN@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37264U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37264; ??$StretchScanline@$0BN@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37264U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37264; ??$StretchScanline@$0BN@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37264U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37314; ??$StretchScanline@$0BM@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37314U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37314; ??$StretchScanline@$0BN@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37314U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x373C4; ??$StretchScanline@$0BM@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x373C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x373C4; ??$StretchScanline@$0BN@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x373C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37474; ??$StretchScanline@$0BM@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37474U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37474; ??$StretchScanline@$0BN@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37474U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37524; ??$StretchScanline@$0FH@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37524U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37524; ??$StretchScanline@$0FH@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37524U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37524; ??$StretchScanline@$0FL@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37524U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37524; ??$StretchScanline@$0FL@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37524U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37634; ??$StretchScanline@$0FH@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37634U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37634; ??$StretchScanline@$0FH@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37634U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37634; ??$StretchScanline@$0FH@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37634U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37634; ??$StretchScanline@$0FL@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37634U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37634; ??$StretchScanline@$0FL@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37634U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37634; ??$StretchScanline@$0FL@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37634U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37744; ??$StretchScanline@$0FI@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37744U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x3782C; ??$StretchScanline@$0FI@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3782CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37930; ??$StretchScanline@$0FI@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37930U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37930; ??$StretchScanline@$0FI@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37930U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37A34; ??$StretchScanline@$0FI@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37A34U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37B38; ??$StretchScanline@$0FI@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37B38U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37C3C; ??$StretchScanline@$0FI@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37C3CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37D40; ??$StretchScanline@$0FI@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37D40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37D40; ??$StretchScanline@$0FI@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37D40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37D40; ??$StretchScanline@$0FI@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37D40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37E44; ??$StretchScanline@$0FJ@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37E44U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37ED8; ??$StretchScanline@$0FJ@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37ED8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37F74; ??$StretchScanline@$0FJ@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37F74U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x37F74; ??$StretchScanline@$0FJ@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37F74U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38010; ??$StretchScanline@$0FJ@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38010U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x380AC; ??$StretchScanline@$0FJ@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x380ACU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38148; ??$StretchScanline@$0FJ@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38148U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38148; ??$StretchScanline@$0FJ@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38148U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38148; ??$StretchScanline@$0FJ@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38148U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x381E4; ??$StretchScanline@$0FJ@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x381E4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38280; ??$StretchScanline@$0FH@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38280U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38280; ??$StretchScanline@$0FL@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38280U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38374; ??$StretchScanline@$0FH@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38374U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38374; ??$StretchScanline@$0FL@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38374U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38484; ??$StretchScanline@$0FH@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38484U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38484; ??$StretchScanline@$0FL@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38484U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38594; ??$StretchScanline@$0FH@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38594U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x38594; ??$StretchScanline@$0FL@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38594U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x386A4; ??$StretchScanline@$0FH@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x386A4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x386A4; ??$StretchScanline@$0FL@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x386A4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x387C0; ??$UnspecifiedDMF@$00@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_1(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x387C0U)));
    return target(p0);
}

// RVA 0x387D0; ??$UnspecifiedDMF@$01@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_2(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x387D0U)));
    return target(p0);
}

// RVA 0x387E0; ??$UnspecifiedDMF@$02@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_3(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x387E0U)));
    return target(p0);
}

// RVA 0x387F0; ??$UnspecifiedDMF@$03@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_4(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x387F0U)));
    return target(p0);
}

// RVA 0x38800; ??$UnspecifiedDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_0(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38800U)));
    return target(p0);
}

// RVA 0x38810; ??$WritePixel@$09@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_10(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38810U)));
    target(p0, p1);
}

// RVA 0x388C0; ??$WritePixel@$0BI@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_24(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x388C0U)));
    target(p0, p1);
}

// RVA 0x389B0; ??$WritePixel@$0BM@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_28(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x389B0U)));
    target(p0, p1);
}

// RVA 0x389B0; ??$WritePixel@$0BN@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_29(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x389B0U)));
    target(p0, p1);
}

// RVA 0x38A70; ??$WritePixel@$0FF@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_85(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38A70U)));
    target(p0, p1);
}

// RVA 0x38B10; ??$WritePixel@$0FG@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_86(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38B10U)));
    target(p0, p1);
}

// RVA 0x38BC0; ??$WritePixel@$0FH@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_87(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38BC0U)));
    target(p0, p1);
}

// RVA 0x38BC0; ??$WritePixel@$0FI@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_88(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38BC0U)));
    target(p0, p1);
}

// RVA 0x38BC0; ??$WritePixel@$0FL@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_91(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38BC0U)));
    target(p0, p1);
}

// RVA 0x38C80; ??$WritePixel@$0FJ@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_89(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38C80U)));
    target(p0, p1);
}

// RVA 0x39F14; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2005270524____c4dcc31ed7003331(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39F14U)));
    return target(p0);
}

// RVA 0x39F44; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADDF@@@V?$Valid@$0MABOADFM@@@V?$Valid@$0EABOADEM@@@V?$Valid@$0MABOADDJ@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____b7e8fc649f7f53c1(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39F44U)));
    return target(p0);
}

// RVA 0x39FB4; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____c1670dc5203f39b1(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39FB4U)));
    return target(p0);
}

// RVA 0x39FEC; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADDD@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADEB@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____7a9e1fbf806af1ac(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39FECU)));
    return target(p0);
}

// RVA 0x3B3E8; ??8CDXGIModeDesc@@QEBA_NAEBV0@@Z; PDB internal.
[[nodiscard]] inline bool CDXGIModeDesc_operator(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B3E8U)));
    return target(self, p0);
}

// RVA 0x3B44C; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAACI@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_27b71f8875aabfd4(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B44CU)));
    return target(self);
}

// RVA 0x3BA20; ?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_1__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BA20U)));
    return target(self, p0, p1);
}

// RVA 0x3BA40; ?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_2__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BA40U)));
    return target(self, p0, p1);
}

// RVA 0x3BAD0; ?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_3__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BAD0U)));
    return target(self, p0, p1);
}

// RVA 0x3BB60; ?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_4__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BB60U)));
    return target(self, p0, p1);
}

// RVA 0x3BBE0; ?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_0__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BBE0U)));
    return target(self, p0, p1);
}

// RVA 0x3BC28; ?ConvertingRotatingStretchBlt@@YAXPEAVCSourceBits@@PEAUIDXGIResource@@PEBUSUBRESOURCE_BLT_MAP@@PEAUIDXGIFactory@@@Z; PDB internal.
inline void global_ConvertingRotatingStretchBlt(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BC28U)));
    target(p0, p1, p2, p3);
}

// RVA 0x3D7D8; ?CreateInstance@?$CComObject@VCDXGIOutputDuplication@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutputDuplication__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D7D8U)));
    return target(p0);
}

// RVA 0x3D8CC; ?DestroyAllDuplicateOutputKernelContexts@CDXGIOutput@@QEAAXXZ; PDB internal.
inline void CDXGIOutput_DestroyAllDuplicateOutputKernelContexts(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D8CCU)));
    target(self);
}

// RVA 0x3D930; ?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutput1(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D930U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x3DC00; ?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DC00U)));
    return target(self, p0, p1);
}

// RVA 0x3DC40; ?FillModeDescFromDesktop@CDXGIOutput@@QEAAXAEAVCDXGIModeDesc@@K@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktop(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DC40U)));
    target(self, p0, p1);
}

// RVA 0x3DD30; ?FillModeDescFromDesktopWithQDC@CDXGIOutput@@QEAAXAEAUDXGI_MODE_DESC1@@I@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktopWithQDC(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DD30U)));
    target(self, p0, p1);
}

// RVA 0x3DFEC; ?FillModeDescFromRemoteDesktop@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromRemoteDesktop(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DFECU)));
    target(self, p0, p1);
}

// RVA 0x3E0B0; ?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingMode1(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E0B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3E160; ?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingMode(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E160U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3E320; ?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeFromDesktop(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E320U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3E3D4; ?FindClosestMatchingModeImpl@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeImpl(void* self, const void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E3D4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3EBFC; ?FindClosestMatchingModeValidate@CDXGIOutput@@QEAAXPEBXPEAX@Z; PDB internal.
inline void CDXGIOutput_FindClosestMatchingModeValidate(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EBFCU)));
    target(self, p0, p1);
}

// RVA 0x3ECD0; ?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
inline void CSourceBitsExistingDXGISurface_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3ECD0U)));
    target(self, p0);
}

// RVA 0x3EE00; ?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceData1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE00U)));
    return target(self, p0);
}

// RVA 0x3EE20; ?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE20U)));
    return target(self, p0);
}

// RVA 0x3F984; ?GetDisplaySurfaceDataForDIB@CDXGIOutput@@QEAAJPEAVCDXGISurfaceDIBSection@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceDataForDIB(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F984U)));
    return target(self, p0);
}

// RVA 0x3FD60; ?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FD60U)));
    return target(self, p0);
}

// RVA 0x3FEDC; ?GetFrameStatisticsImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsImpl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FEDCU)));
    return target(self, p0);
}

// RVA 0x3FFE0; ?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetGammaControl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FFE0U)));
    return target(self, p0);
}

// RVA 0x401A0; ?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetGammaControlCapabilities(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x401A0U)));
    return target(self, p0);
}

// RVA 0x408F0; ?GetMonitorRect@CDXGIOutput@@QEAAXPEAUtagRECT@@@Z; PDB internal.
inline void CDXGIOutput_GetMonitorRect(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x408F0U)));
    target(self, p0);
}

// RVA 0x409C0; ?GetOwnerDevice@CDXGIOutput@@AEAAJPEAPEAUIDXGIDeviceInternal3@@PEAPEAUILockOwner@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetOwnerDevice(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x409C0U)));
    return target(self, p0, p1);
}

// RVA 0x40B10; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x40B10; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x40B10; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x40C10; ?IsCompatibleWithDevice@@YA_NPEAUIUnknown@@PEAUIDXGIDeviceSubObject@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsCompatibleWithDevice(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40C10U)));
    return target(p0, p1);
}

// RVA 0x40D00; ?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
inline void CSourceBitsExistingDXGISurface_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40D00U)));
    target(self, p0, p1);
}

// RVA 0x40D50; ?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_ModifyGammaControl(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40D50U)));
    return target(self, p0, p1);
}

// RVA 0x40EBC; ?Pack@R8G8B8A8_UINT@@QEAAXIIII@Z; PDB internal.
inline void R8G8B8A8_UINT_Pack(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40EBCU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x40F40; ?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutputDuplication__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40F40U)));
    return target(self, p0, p1);
}

// RVA 0x40F60; ?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40F60U)));
    return target(self, p0, p1);
}

// RVA 0x40F60; ?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40F60U)));
    return target(self, p0, p1);
}

// RVA 0x40F80; ?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutputDuplication__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40F80U)));
    return target(self);
}

// RVA 0x40FF0; ?ReleaseOwnership@CDXGIOutput@@UEAAXXZ; PDB internal.
inline void CDXGIOutput_ReleaseOwnership(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40FF0U)));
    target(self);
}

// RVA 0x41000; ?ResolvingNonConvertingCopy@@YAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1PEBUSUBRESOURCE_BLT_MAP@@@Z; PDB internal.
inline void global_ResolvingNonConvertingCopy(void* p0, void* p1, void* p2, const void* p3) {
    using Fn = void (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41000U)));
    target(p0, p1, p2, p3);
}

// RVA 0x411F0; ?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetDisplaySurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x411F0U)));
    return target(self, p0);
}

// RVA 0x412F4; ?SetGamma@CDXGIOutput@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetGamma(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x412F4U)));
    return target(self, p0);
}

// RVA 0x41390; ?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetGammaControl(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41390U)));
    return target(self, p0);
}

// RVA 0x41560; ?SetHudSupported@CDXGIOutput@@QEBAX_N@Z; PDB internal.
inline void CDXGIOutput_SetHudSupported(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41560U)));
    target(self, p0);
}

// RVA 0x415F0; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___96ab26afe3a2fe34(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x415F0U)));
    return target(self, p0, p1);
}

// RVA 0x415F0; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___b25c83b6edb1088b(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x415F0U)));
    return target(self, p0, p1);
}

// RVA 0x41620; ?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_TakeOwnership(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41620U)));
    return target(self, p0, p1);
}

// RVA 0x41790; ?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ; PDB internal.
inline void CSourceBitsExistingDXGISurface_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41790U)));
    target(self);
}

// RVA 0x417C8; ?ValidModeDesc@@YA_NPEAUDXGI_MODE_DESC1@@PEAUIDXGIDeviceInternal3@@PEBDPEAUIDXGIFactory@@@Z; PDB internal.
[[nodiscard]] inline bool global_ValidModeDesc(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = bool (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x417C8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x418A0; ?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForVBlankOrObjects(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x418A0U)));
    return target(self, p0, p1);
}

// RVA 0x41F60; ?gammaToLinear@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_gammaToLinear(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F60U)));
    return target(p0);
}

// RVA 0x41F9C; ?linearToGamma@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_linearToGamma(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F9CU)));
    return target(p0);
}

// RVA 0x42318; ?toFloat32_AsUINT32Bits@float16@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t float16_toFloat32_AsUINT32Bits(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42318U)));
    return target(self);
}

// RVA 0x42874; ?SQMProfileEvent@@YAXKK@Z; PDB internal.
inline void global_SQMProfileEvent(std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42874U)));
    target(p0, p1);
}

// RVA 0x43090; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_3(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43090U)));
    target(p0);
}

// RVA 0x4309C; ?AcquireExclusiveModeMutex@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_AcquireExclusiveModeMutex(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4309CU)));
    return target(self);
}

// RVA 0x43150; ?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModuleT_class_CModule__AddCommonRGSReplacements(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43150U)));
    return target(self, p0);
}

// RVA 0x43178; ?AtlCallTermFunc@ATL@@YAXPEAU_ATL_MODULE70@1@@Z; PDB internal.
inline void ATL_AtlCallTermFunc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43178U)));
    target(self, p0);
}

// RVA 0x431EC; ?CheckDxgiDebugDll@@YAXXZ; PDB internal.
inline void global_CheckDxgiDebugDll() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x431ECU)));
    target();
}

// RVA 0x432C0; ?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z; PE export.
inline void global_DXGIDumpJournal(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x432C0U)));
    target(p0);
}

// RVA 0x43340; ?DXGIGetDebugInterface1Impl@@YAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DXGIGetDebugInterface1Impl(std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43340U)));
    return target(p0, p1, p2);
}

// RVA 0x4343C; ?DXGIOutputMessage@@YAXP6AXPEBD@ZIKKPEAX0@Z; PDB internal.
inline void global_DXGIOutputMessage(const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, const void* p5) {
    using Fn = void (*)(const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4343CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x434D0; ?DXGIRevertToSxS@@YAHXZ; PE export.
[[nodiscard]] inline std::int32_t global_DXGIRevertToSxS() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x434D0U)));
    return target();
}

// RVA 0x435DC; ?ETWRundown@CLazyModule@@QEAAXXZ; PDB internal.
inline void CLazyModule_ETWRundown(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x435DCU)));
    target(self);
}

// RVA 0x43928; ?ETWWrite@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43928U)));
    target(self);
}

// RVA 0x43B00; ?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_GetGITPtr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43B00U)));
    return target(self, p0);
}

// RVA 0x43D1C; ?RemoveGlobalDCompositionInfo@CLazyModule@@QEAAXPEAUHWND__@@PEAUIUnknown@@_N@Z; PDB internal.
inline void CLazyModule_RemoveGlobalDCompositionInfo(void* self, void* p0, void* p1, bool p2) {
    using Fn = void (*)(void*, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43D1CU)));
    target(self, p0, p1, p2);
}

// RVA 0x43EF4; ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z; PDB internal.
[[nodiscard]] inline void* CModule_SDKLoadLibraryW(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43EF4U)));
    return target(self, p0);
}

// RVA 0x440C4; ?SafeAddUse@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObjectRootEx_struct_ILockOwner__SafeAddUse(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x440C4U)));
    return target(self);
}

// RVA 0x441BC; ?UpdateGlobalDCompositionInfo@CLazyModule@@QEAAXPEAUHWND__@@PEAUIUnknown@@_N1@Z; PDB internal.
inline void CLazyModule_UpdateGlobalDCompositionInfo(void* self, void* p0, void* p1, bool p2, void* p3) {
    using Fn = void (*)(void*, void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x441BCU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x45830; ??$NodeIndexFromQueue@UID3D12Device@@@@YAIPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_NodeIndexFromQueue_struct_ID3D12Device(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45830U)));
    return target(p0);
}

// RVA 0x474E4; ??4SAdapterDesc@@QEAAAEAU0@AEBU0@@Z; PDB internal.
[[nodiscard]] inline void* SAdapterDesc_operator_2(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x474E4U)));
    return target(self, p0);
}

// RVA 0x4774C; ??R?$unique_usecntptr_deleter@UIDXGIResource@@@@QEBAXPEAUIDXGIResource@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_IDXGIResource__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4774CU)));
    target(self, p0);
}

// RVA 0x47900; ?AcquireResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_8a8779a09d14cb08(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47900U)));
    target(self, p0);
}

// RVA 0x47930; ?AddRef@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__s_6c1b54d15cc5386d(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47930U)));
    return target(self);
}

// RVA 0x47950; ?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47950U)));
    return target(self);
}

// RVA 0x479A0; ?AddRef@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D_65bdb80738c212e1(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x479A0U)));
    return target(self);
}

// RVA 0x479D4; ?AdjustPresentLimitSemaphore@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@AEAAXI@Z; PDB internal.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_20c65f2d3d2d746d(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x479D4U)));
    target(self, p0);
}

// RVA 0x47A50; ?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ApplicationPresentationMode(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47A50U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x47F40; ?CheckDirectFlipSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAUIDXGIResource@@0PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_71b4cfcbda82a7f9(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47F40U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x47FB0; ?CheckPresentDurationSupport@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_d530d36a81f755a2(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47FB0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x47FE0; ?CloseAdapters@CDXGIFactory@@AEAAXAEAU_D3DKMT_ENUMADAPTERS2@@P6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z; PDB internal.
inline void CDXGIFactory_CloseAdapters(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47FE0U)));
    target(self, p0, p1);
}

// RVA 0x4821C; ?CommandListSubmitted@SPerQueueTypeData@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAAXXZ; PDB internal.
inline void SPerQueueTypeData_CommandListSubmitted(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4821CU)));
    target(self);
}

// RVA 0x48350; ?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateDecodeSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48350U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x48508; ?CreateDisplaySwapChainInternal@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateDisplaySwapChainInternal(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48508U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x486E4; ?CreateIndirectSwapChainImpl@CDXGIFactory@@AEAAJPEAUIDXGIDevice@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateIndirectSwapChainImpl(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x486E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x48800; ?CreateInstance@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@SAXAEBUTConstructorArgs@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__s_63435ec82a467346(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48800U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x488EC; ?CreateInstance@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x488ECU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x489C0; ?CreateInstance@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@SAXAEBUTConstructorArgs@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D_3db401851d730a42(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x489C0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x48A9C; ?CreateInstance@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@SAXAEBUTConstructorArgs@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@PEAX1AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_f5629f677e7ff325(const void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = void (*)(const void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48A9CU)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x48B60; ?CreateSharedHandle@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_f90c0dd0f592bb2d(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48B60U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x48BB0; ?CreateSurfaceInternal@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_71206a647aeda246(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, std::uint32_t p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48BB0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0x48C1C; ?CreateSurfaceInternalExtended@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAUIDXGISwapBufferInternal@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_607fd21bc3a35f3b(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, std::uint32_t p7, void* p8, const void* p9, void* p10) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48C1CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0x49590; ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChain_2(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49590U)));
    return target(self, p0, p1, p2);
}

// RVA 0x49730; ?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDDA(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49730U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x49860; ?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCoreWindow(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49860U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x49A00; ?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwnd(void* self, void* p0, void* p1, const void* p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49A00U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x49B54; ?CreateSwapChainForHwndImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwndImpl(void* self, void* p0, void* p1, bool p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49B54U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4A2C4; ?Delete@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A2C4U)));
    target(p0);
}

// RVA 0x4A2F0; ?Delete@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@SAXPEAV1@@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D_bbf2b9dd77dc1512(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A2F0U)));
    target(p0);
}

// RVA 0x4A2F0; ?UCDestroy@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__s_b5f4ae92b9e34a35(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A2F0U)));
    target(self);
}

// RVA 0x4A320; ?DestroyTrackedFence@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_INTERNAL_TRACKED_FENCE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_83062593e62d8cc9(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A320U)));
    return target(self, p0);
}

// RVA 0x4A340; ?DriverSupportsOverlays@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_b11406a1161d041b(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A340U)));
    return target(self);
}

// RVA 0x4A360; ?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_DumpObject(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A360U)));
    return target(self, p0);
}

// RVA 0x4A6E0; ?DumpProducer@CDXGIFactory@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_DumpProducer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A6E0U)));
    return target(self);
}

// RVA 0x4A8E8; ?ETWWrite@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A8E8U)));
    target(self);
}

// RVA 0x4AF3C; ?EnumAdapterFromHandle@CDXGIFactory@@QEAAJIPEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapterFromHandle(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AF3CU)));
    return target(self, p0, p1);
}

// RVA 0x4AF90; ?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumWarpAdapter(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AF90U)));
    return target(self, p0, p1);
}

// RVA 0x4B090; ?EscapeCB@@YAJPEAXPEBU_D3DDDICB_ESCAPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EscapeCB(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B090U)));
    return target(p0, p1);
}

// RVA 0x4B200; ?Flush@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_522039aa341a32b6(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B200U)));
    return target(self, p0);
}

// RVA 0x4BAA0; ?GetDesc@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_4c5578cff956b8cd(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BAA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4BB20; ?GetDesc@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_9d990d3638ed704f(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB20U)));
    return target(self, p0);
}

// RVA 0x4BB90; ?GetDevice@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_5ffb1f2e5fec7d90(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB90U)));
    return target(self, p0, p1);
}

// RVA 0x4BBB0; ?GetDevice@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BBB0U)));
    return target(self, p0, p1);
}

// RVA 0x4BBB0; ?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BBB0U)));
    return target(self, p0, p1);
}

// RVA 0x4BBB0; ?GetParent@?QIDXGIIndirectSwapChain@@CDXGIIndirectSwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain__GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BBB0U)));
    return target(self, p0, p1);
}

// RVA 0x4BBD0; ?GetDeviceRemovedReason@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_5096ef4fbca6e5a6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BBD0U)));
    return target(self);
}

// RVA 0x4BBF0; ?GetFlipExSemaphoreHandle@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_26a18611d51394ea(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BBF0U)));
    return target(self);
}

// RVA 0x4BC80; ?GetGammaCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_47614f1151a19f80(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BC80U)));
    return target(self, p0);
}

// RVA 0x4BDE0; ?GetMultiplaneOverlayCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_d107435f9199244a(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BDE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4BE10; ?GetMultiplaneOverlayGroupCaps@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_13346b1d1580dd47(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BE10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C170; ?GetParent@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_d65906af0ae726de(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C170U)));
    return target(self, p0, p1);
}

// RVA 0x4C1A0; ?GetPrivateData@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_1d39359cdba918ed(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C1A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C240; ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C240U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C240; ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C240U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C340; ?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C340U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C350; ?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C350U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C360; ?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetSharedResourceAdapterLuid(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C360U)));
    return target(self, p0, p1);
}

// RVA 0x4C400; ?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z; PDB internal.
inline void CDXGIFactory_GetSummaryInfoQueueMessageID(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C400U)));
    target(self, p0);
}

// RVA 0x4C410; ?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetWindowAssociation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C410U)));
    return target(self, p0);
}

// RVA 0x4C558; ?Init@CDXGISurfaceDIBSection@@QEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISurfaceDIBSection_Init(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C558U)));
    return target(self, p0, p1);
}

// RVA 0x4CAF0; ?IsWindowCloaked@@YAHPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWindowCloaked(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CAF0U)));
    return target(p0);
}

// RVA 0x4CB38; ?IsWindowTransparent@@YAHPEAUHWND__@@PEAUtagWINDOWINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWindowTransparent(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CB38U)));
    return target(p0, p1);
}

// RVA 0x4CC10; ?IsXBOX@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_a4a5774ff62b5969(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC10U)));
    return target(self);
}

// RVA 0x4CC30; ?LOEnter@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_LOEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC30U)));
    target(self);
}

// RVA 0x4CC50; ?LOLeave@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_LOLeave(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC50U)));
    target(self);
}

// RVA 0x4CC70; ?LOTryEnter@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_LOTryEnter(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC70U)));
    return target(self);
}

// RVA 0x4CCAC; ?OnAltEnter@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_OnAltEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CCACU)));
    target(self);
}

// RVA 0x4D5A0; ?OpenSharedResource1@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_8bc64bc94cf1ee2c(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D5A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4D650; ?OpenSharedResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_b7d996bfba250b15(void* self, void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D650U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4D700; ?Present@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_b08c1bcc338f6f5b(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D700U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x4D75C; ?PresentExtended@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAAJPEBUDXGI_PRESENTSURFACE@@PEBQEAUIDXGIResource@@IPEAU3@PEAXIIPEAHPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_a24a7f38310b64f2(void* self, const void* p0, const void* p1, std::uint32_t p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D75CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x4DE7C; ?QueryHybridDiscreteList@@YAHPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_QueryHybridDiscreteList(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DE7CU)));
    return target(p0, p1);
}

// RVA 0x4DF10; ?QueryHybridVetoList@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_QueryHybridVetoList() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DF10U)));
    return target();
}

// RVA 0x4DF40; ?QueryInterface@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__s_e300c588bac479de(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DF40U)));
    return target(self, p0, p1);
}

// RVA 0x4DF40; ?QueryInterface@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D_a8a0bca6d081223a(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DF40U)));
    return target(self, p0, p1);
}

// RVA 0x4DF60; ?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DF60U)));
    return target(self, p0, p1);
}

// RVA 0x4DF80; ?QueryInterface@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_3814f2023dbbdd79(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DF80U)));
    return target(self, p0, p1);
}

// RVA 0x4DFA0; ?QueryInterface@InterfaceAndModuleRef@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t InterfaceAndModuleRef_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DFA0U)));
    return target(self, p0, p1);
}

// RVA 0x4DFE0; ?Release@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__s_4a6a59a9c43fc56a(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DFE0U)));
    return target(self);
}

// RVA 0x4E000; ?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E000U)));
    return target(self);
}

// RVA 0x4E100; ?Release@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D_2cbd42da4b74d3b6(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E100U)));
    return target(self);
}

// RVA 0x4E1D0; ?Release@?$TComObject@V?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_0016e71425a46567(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E1D0U)));
    return target(self);
}

// RVA 0x4E220; ?Release@InterfaceAndModuleRef@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t InterfaceAndModuleRef_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E220U)));
    return target(self);
}

// RVA 0x4E254; ?ReleaseSurfaces@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@QEAAXPEBQEAUIDXGIResource@@IPEAU2@@Z; PDB internal.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_5870a59e6b6f0dc5(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E254U)));
    target(self, p0, p1, p2);
}

// RVA 0x4E320; ?RemoveDevice@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXJ@Z; PDB internal.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_d951b0feb591b4d2(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E320U)));
    target(self, p0);
}

// RVA 0x4E33C; ?ReparentOutputs@@YAXPEAUSAdapterDesc@@0@Z; PDB internal.
inline void global_ReparentOutputs(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E33CU)));
    target(p0, p1);
}

// RVA 0x4E430; ?ResolveSharedResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_ee81e944185d8af9(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E430U)));
    target(self, p0);
}

// RVA 0x4E440; ?ReturnCreatedResource@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@AEAAJJPEAUIUnknown@@PEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@_NAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_72bcf005146ff7aa(void* self, std::int32_t p0, void* p1, void* p2, void* p3, bool p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, bool, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E440U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x4E550; ?SetDisplayMode@?$CD3D12DeviceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_7eb470817f6ca575(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E550U)));
    return target(self, p0);
}

// RVA 0x4E5B0; ?SetPrivateData@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_4f3cbb4cadbc1be1(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E5B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E640; ?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E640U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E660; ?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E660U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E67C; ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E67CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4E960; ?SetPrivateDataInterface@?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3_7c0c5e4bf9eae2ec(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E960U)));
    return target(self, p0, p1);
}

// RVA 0x4E980; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter3@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter3__SetP_5af32508684501f4(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E980U)));
    return target(self, p0, p1);
}

// RVA 0x4E9B0; ?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__Set_693474253f7df377(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E9B0U)));
    return target(self, p0, p1);
}

// RVA 0x4E9E0; ?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E9E0U)));
    return target(self, p0, p1);
}

// RVA 0x4EA0C; ?TryCreateWatchdogThread@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_TryCreateWatchdogThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EA0CU)));
    target(self);
}

// RVA 0x4EB00; ?UCAddUse@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__s_7ef04d37534ba62f(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB00U)));
    return target(self);
}

// RVA 0x4EB20; ?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB20U)));
    target(self);
}

// RVA 0x4EB20; ?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChain@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChain__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB20U)));
    target(self);
}

// RVA 0x4EB20; ?UCDestroy@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D_20d4eb5177209ea9(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB20U)));
    target(self);
}

// RVA 0x4EB30; ?UCReleaseUse@?$CDelegatingUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__s_a7fd58953a7ce549(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB30U)));
    return target(self);
}

// RVA 0x4EB50; ?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB50U)));
    return target(self);
}

// RVA 0x4EB80; ?UCReleaseUse@?$CUseCountedObject@V?$CD3D12ResourceTemplate@UID3D12Device@@UID3D12DeviceTest@@UID3D12GraphicsCommandList@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12ResourceTemplate_struct_ID3D12Device__struct_ID3D_700f87823158c8f5(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB80U)));
    return target(self);
}

// RVA 0x4F518; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0CGDAAF@@@V?$Valid@$0CGDAAI@@@V?$Valid@$0IACGDAAB@@@V?$Valid@$0IACGDAAF@@@V?$Valid@$0IACGDAAH@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_2502661___clas_560873eba259b540(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F518U)));
    return target(p0);
}

// RVA 0x4F568; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147467263____cc351d34b6c851e5(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F568U)));
    return target(p0);
}

// RVA 0x4F5A8; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IHKAAAG@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____d3ff2f9180b46f8a(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F5A8U)));
    return target(p0);
}

// RVA 0x4F604; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____db27d68395b9b9ed(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F604U)));
    return target(p0);
}

// RVA 0x4F658; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2005270523____aef8cb7b301dfbda(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F658U)));
    return target(p0);
}

// RVA 0x4F8D8; ??4?$CComPtrEx@VCDXGIOutput@@@@QEAAPEAVCDXGIOutput@@PEAV1@@Z; PDB internal.
[[nodiscard]] inline void* CComPtrEx_class_CDXGIOutput__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F8D8U)));
    return target(self, p0);
}

// RVA 0x4F91C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_00c25500b1182abc(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F91CU)));
    return target(self, p0);
}

// RVA 0x4F91C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_0fea2e03de2e5a59(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F91CU)));
    return target(self, p0);
}

// RVA 0x4F91C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_725a0aa7ed3fefc0(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F91CU)));
    return target(self, p0);
}

// RVA 0x4F91C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_eb5685f0764d02d3(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F91CU)));
    return target(self, p0);
}

// RVA 0x4F91C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_d320e9e0132d49c7(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F91CU)));
    return target(self, p0);
}

// RVA 0x4F91C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_e1fae42899b43cff(void* self, std::int32_t p0) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F91CU)));
    return target(self, p0);
}

// RVA 0x4F91C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline const void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_dfd2c62b68752a78(void* self, std::int32_t p0) {
    using Fn = const void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F91CU)));
    return target(self, p0);
}

// RVA 0x4F91C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline const void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_caefa9bce405e6bb(void* self, std::int32_t p0) {
    using Fn = const void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F91CU)));
    return target(self, p0);
}

// RVA 0x4F91C; ??4?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@USAPIETWHelper@?1??SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z@@@QEAA?AV0@J@Z; PDB internal.
[[nodiscard]] inline const void* DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_6e99812b55f0f63f(void* self, std::int32_t p0) {
    using Fn = const void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F91CU)));
    return target(self, p0);
}

// RVA 0x4F960; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@USAPIETWHelper@?1??PresentBuffer@CDXGISwapChain@@UEAAJIII@Z@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_f142320521b97e32(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F960U)));
    return target(self);
}

// RVA 0x4F9D8; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_b2b4459938059ba8(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F9D8U)));
    return target(self);
}

// RVA 0x4FA44; ?AcquireBufferDecode@CDXGISwapChain@@QEAAJPEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireBufferDecode(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FA44U)));
    return target(self, p0, p1);
}

// RVA 0x4FABC; ?AcquireNextIndirectBuffer@CDXGISwapChain@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireNextIndirectBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FABCU)));
    return target(self);
}

// RVA 0x4FBA0; ?AddAppCompatHighDPIAwareRegKey@@YAXXZ; PDB internal.
inline void global_AddAppCompatHighDPIAwareRegKey() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FBA0U)));
    target();
}

// RVA 0x4FDBC; ?AddUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_AddUseBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FDBCU)));
    target(p0);
}

// RVA 0x4FE3C; ?AppPreventedFlip@CDXGISwapChain@@QEBAXXZ; PDB internal.
inline void CDXGISwapChain_AppPreventedFlip(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE3CU)));
    target(self);
}

// RVA 0x4FF28; ?Attach@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CComPtrBase_struct_IDXGIResource__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FF28U)));
    target(self, p0);
}

// RVA 0x4FF64; ?Blt@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1K@Z; PDB internal.
inline void CDXGISwapChainWrapper_Blt(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FF64U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x4FFE4; ?BltRegion@CDXGISwapChain@@QEAAXPEAUIDXGIResource@@0PEBUSUBRESOURCE_BLT_MAP@@PEAUHRGN__@@PEBUtagPOINT@@@Z; PDB internal.
inline void CDXGISwapChain_BltRegion(void* self, void* p0, void* p1, const void* p2, void* p3, const void* p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FFE4U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x50200; ?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50200U)));
    return target(self, p0, p1, p2);
}

// RVA 0x502B4; ?CheckMonitorPowerAndVidPnOwnership@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMonitorPowerAndVidPnOwnership(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x502B4U)));
    return target(self);
}

// RVA 0x502F0; ?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMultiplaneOverlaySupport(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x502F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x504E4; ?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@QEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH11@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMultiplaneOverlaySupportInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x504E4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x50958; ?CopyFrontToBack@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CopyFrontToBack(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50958U)));
    return target(self);
}

// RVA 0x509E4; ?CreateFocusProxyWindow@CDXGISwapChain@@QEAAXAEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_CreateFocusProxyWindow(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x509E4U)));
    target(self, p0);
}

// RVA 0x50A44; ?CreateHybridFSSurfaces@CDXGISwapChain@@AEAAJIIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateHybridFSSurfaces(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50A44U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x51218; ?CreatePresentViaGdiTempSurface@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_CreatePresentViaGdiTempSurface(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51218U)));
    target(self);
}

// RVA 0x51368; ?CreateProxyFlipHelper@CDXGISwapChain@@AEAAJPEBUDXGI_SURFACE_DESC@@IIIIIPEAXPEBIPEAPEAUIDXGIResource@@_N4@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateProxyFlipHelper(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, void* p6, const void* p7, void* p8, bool p9, bool p10) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51368U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0x516C8; ?DeviceInternalPresent@CDXGISwapChain@@IEAAJPEBUDXGI_PRESENTSURFACE@@PEBQEAUIDXGIResource@@IPEAU3@PEAXII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_DeviceInternalPresent(void* self, const void* p0, const void* p1, std::uint32_t p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x516C8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x51794; ?EmulateScalingNone@CDXGISwapChain@@QEAAXAEAU_D3DKMT_PRESENT@@AEAU_D3DKMT_DIRTYREGIONS@@AEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_EmulateScalingNone(void* self, void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51794U)));
    target(self, p0, p1, p2);
}

// RVA 0x51AA0; ?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z; PDB internal.
inline void CDXGISwapChain_EmulateXBOXBehavior(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51AA0U)));
    target(self, p0);
}

// RVA 0x51B6C; ?ExplicitSynch@CDXGISwapChain@@IEAAXI@Z; PDB internal.
inline void CDXGISwapChain_ExplicitSynch(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51B6CU)));
    target(self, p0);
}

// RVA 0x51D70; ?FLOAT_to_SRGB@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_FLOAT_to_SRGB(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51D70U)));
    return target(p0);
}

// RVA 0x51DB4; ?FlipHybridPrimary@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@IPEAU_D3DKMT_PRESENT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_FlipHybridPrimary(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51DB4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52470; ?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetBackgroundColor(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52470U)));
    return target(self, p0);
}

// RVA 0x524C4; ?GetChildDeviceRemovedReason@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetChildDeviceRemovedReason(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x524C4U)));
    return target(self, p0);
}

// RVA 0x525F0; ?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x525F0U)));
    return target(self, p0);
}

// RVA 0x52614; ?GetContainedOutputHwnd@@YAJPEAUHWND__@@PEAVCDXGIFactory@@AEBV?$CComPtr@VCDXGIAdapter@@@ATL@@PEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetContainedOutputHwnd(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52614U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x52700; ?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCoreWindow(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52700U)));
    return target(self, p0, p1);
}

// RVA 0x52760; ?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetCurrentBackBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52760U)));
    return target(self);
}

// RVA 0x527B0; ?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCurrentCommandQueue(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x527B0U)));
    return target(self, p0, p1);
}

// RVA 0x52820; ?GetCurrentProxySurface@CDXGISwapChain@@IEAAPEAUIDXGIResource@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetCurrentProxySurface(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52820U)));
    return target(self);
}

// RVA 0x52850; ?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDestSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52850U)));
    return target(self, p0, p1);
}

// RVA 0x52930; ?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52930U)));
    return target(self, p0);
}

// RVA 0x52960; ?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsPartner(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52960U)));
    return target(self, p0);
}

// RVA 0x529A0; ?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsTest(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x529A0U)));
    return target(self, p0);
}

// RVA 0x529E0; ?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFullscreenDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x529E0U)));
    return target(self, p0);
}

// RVA 0x52AB0; ?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetHwnd(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52AB0U)));
    return target(self, p0);
}

// RVA 0x52B00; ?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMatrixTransform(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52B00U)));
    return target(self, p0);
}

// RVA 0x52C10; ?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMaximumFrameLatency(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52C10U)));
    return target(self, p0);
}

// RVA 0x52CF8; ?GetMonitorRect@CDXGISwapChain@@IEBAHPEAUHWND__@@PEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMonitorRect(const void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52CF8U)));
    return target(self, p0, p1);
}

// RVA 0x52E38; ?GetMultiplaneOverlayPriority@CDXGISwapChain@@IEAAXPEAH0@Z; PDB internal.
inline void CDXGISwapChain_GetMultiplaneOverlayPriority(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52E38U)));
    target(self, p0, p1);
}

// RVA 0x52EA0; ?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52EA0U)));
    return target(self, p0, p1);
}

// RVA 0x52FE0; ?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetRotation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52FE0U)));
    return target(self, p0);
}

// RVA 0x530A0; ?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetSourceRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x530A0U)));
    return target(self, p0);
}

// RVA 0x53170; ?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetSourceSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53170U)));
    return target(self, p0, p1);
}

// RVA 0x53290; ?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetTargetRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53290U)));
    return target(self, p0);
}

// RVA 0x53360; ?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_HasProxyFrontBufferSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53360U)));
    return target(self);
}

// RVA 0x53374; ?IncreaseBufferCountForeFSE@CDXGISwapChain@@QEAAXAEAI@Z; PDB internal.
inline void CDXGISwapChain_IncreaseBufferCountForeFSE(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53374U)));
    target(self, p0);
}

// RVA 0x533C8; ?InternalUCQueryInterface@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@ATL@@KAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InternalUCQueryInterface(void* p0, const void* p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x533C8U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x534D0; ?IsIndirectUsingPrimaries@CDXGISwapChain@@AEAA_NPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsIndirectUsingPrimaries(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x534D0U)));
    return target(self, p0);
}

// RVA 0x535C4; ?IsRectInSize@@YA_NPEBUtagRECT@@II@Z; PDB internal.
[[nodiscard]] inline bool global_IsRectInSize(const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = bool (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x535C4U)));
    return target(p0, p1, p2);
}

// RVA 0x53624; ?IsRedirected@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsRedirected(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53624U)));
    return target(self);
}

// RVA 0x53660; ?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_IsTemporaryMonoSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53660U)));
    return target(self);
}

// RVA 0x53698; ?IsTemporaryMonoSupportedImpl@CDXGISwapChain@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_IsTemporaryMonoSupportedImpl(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53698U)));
    return target(self);
}

// RVA 0x536C0; ?PrepareIndirectPresent@CDXGISwapChain@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PrepareIndirectPresent(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x536C0U)));
    return target(self, p0);
}

// RVA 0x537F0; ?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentBuffer(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x537F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53A30; ?PresentViaGDI@CDXGISwapChain@@QEAAJPEBUtagRECT@@I0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentViaGDI(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53A30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53C34; ?ProxyFlipBufferIndex@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ProxyFlipBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53C34U)));
    return target(self);
}

// RVA 0x53C70; ?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53C70U)));
    return target(self, p0, p1);
}

// RVA 0x53C8C; ?ReCreateSwapchainBufferForProtection@CDXGISwapChain@@IEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ReCreateSwapchainBufferForProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53C8CU)));
    return target(self, p0);
}

// RVA 0x53ECC; ?RecreateWindowedBuffers@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_RecreateWindowedBuffers(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53ECCU)));
    target(self);
}

// RVA 0x542F4; ?Release@?$CComPtrBase@UIDXGIDeviceInternal3@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIDeviceInternal3__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x542F4U)));
    target(self);
}

// RVA 0x542F4; ?Release@?$CComPtrBase@UIDXGIIndirectSwapChain@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIIndirectSwapChain__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x542F4U)));
    target(self);
}

// RVA 0x542F4; ?Release@?$CComPtrBase@UIDXGILightweightDevice@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGILightweightDevice__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x542F4U)));
    target(self);
}

// RVA 0x54320; ?ReleaseLastIndirectBuffer@CDXGISwapChain@@AEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ReleaseLastIndirectBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54320U)));
    return target(self, p0, p1);
}

// RVA 0x54370; ?ReleaseUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_ReleaseUseBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54370U)));
    target(p0);
}

// RVA 0x547A0; ?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x547A0U)));
    return target(self, p0);
}

// RVA 0x548BC; ?RestoreDesktopMode@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@@Z; PDB internal.
inline void CPrepWin32Sentinel_RestoreDesktopMode(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x548BCU)));
    target(self, p0);
}

// RVA 0x5493C; ?ScenarioResizeTarget@CDXGISwapChain@@IEAAJPEBUDXGI_MODE_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5493CU)));
    return target(self, p0);
}

// RVA 0x54EA0; ?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetBackgroundColor(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54EA0U)));
    return target(self, p0);
}

// RVA 0x54F80; ?SetBltRedirected@CDXGISwapChain@@IEAAX_N0@Z; PDB internal.
inline void CDXGISwapChain_SetBltRedirected(void* self, bool p0, bool p1) {
    using Fn = void (*)(void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54F80U)));
    target(self, p0, p1);
}

// RVA 0x54FCC; ?SetBltRedirected@CDXGISwapChain@@IEAAX_N@Z; PDB internal.
inline void CDXGISwapChain_SetBltRedirected_2(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54FCCU)));
    target(self, p0);
}

// RVA 0x55184; ?SetDecodeBuffer@CDXGISwapChain@@IEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CDXGISwapChain_SetDecodeBuffer(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55184U)));
    target(self, p0);
}

// RVA 0x55260; ?SetDestSize@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetDestSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55260U)));
    return target(self, p0, p1);
}

// RVA 0x553D0; ?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetHardwareProtection(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x553D0U)));
    return target(self, p0);
}

// RVA 0x554C0; ?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPresentDuration(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x554C0U)));
    return target(self, p0);
}

// RVA 0x55520; ?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetSourceRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55520U)));
    return target(self, p0);
}

// RVA 0x55620; ?SetSourceSize@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetSourceSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55620U)));
    return target(self, p0, p1);
}

// RVA 0x55770; ?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetTargetRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55770U)));
    return target(self, p0);
}

// RVA 0x55864; ?SetupIndirectSwapChain@CDXGISwapChain@@AEAAJHPEAVCDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetupIndirectSwapChain(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55864U)));
    return target(self, p0, p1);
}

// RVA 0x55B4C; ?ShouldTerminateOnIndirectStall@CDXGISwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_ShouldTerminateOnIndirectStall(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55B4CU)));
    return target(self);
}

// RVA 0x55BEC; ?StretchBlt@CDXGISwapChain@@AEAAJPEAUHDC__@@0PEBUtagRECT@@IAEBU3@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_StretchBlt(void* self, void* p0, void* p1, const void* p2, std::uint32_t p3, const void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55BECU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x55F70; ?SwapBuffers@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SwapBuffers(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55F70U)));
    return target(self, p0, p1);
}

// RVA 0x56068; ?SynchronizeCurrentDisplayProperties@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_SynchronizeCurrentDisplayProperties(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56068U)));
    target(self);
}

// RVA 0x561B0; ?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x561B0U)));
    target(self);
}

// RVA 0x561D0; ?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x561D0U)));
    target(self);
}

// RVA 0x561F0; ?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x561F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56220; ?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56220U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56244; ?UpdateEmulatedFrameStatistics@CDXGISwapChain@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_UpdateEmulatedFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56244U)));
    return target(self, p0);
}

// RVA 0x56370; ?UpdatePrintScreenHandling@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_UpdatePrintScreenHandling(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56370U)));
    target(self);
}

// RVA 0x56478; ?UseCrossAdapterFlip@CDXGISwapChain@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseCrossAdapterFlip(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56478U)));
    return target(self);
}

// RVA 0x574D0; ?Init@VideoMemoryBudgetModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t VideoMemoryBudgetModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x574D0U)));
    return target(self);
}

// RVA 0x57590; ?IsStereoEnabledInternal@StereoModuleData@@SA_NXZ; PDB internal.
[[nodiscard]] inline bool StereoModuleData_IsStereoEnabledInternal() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57590U)));
    return target();
}

// RVA 0x575EC; ?IsValidWindowMessage@NotificationRecord@NotificationRegistry@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_IsValidWindowMessage(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x575ECU)));
    return target(self);
}

// RVA 0x57640; ?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterOcclusionStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57640U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57700; ?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z; PDB internal.
inline void CDXGIFactory_RegisterStereoStatusWinRTDisplayPropertiesCB(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57700U)));
    target(self, p0, p1);
}

// RVA 0x57770; ?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterStereoStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57770U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57810; ?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_RegisterVideoMemoryBudgetChangeNotificationEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57810U)));
    return target(self, p0, p1);
}

// RVA 0x579B0; ?RegisterWindowMessageA@NotificationRegistry@@QEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_RegisterWindowMessageA(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x579B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57A00; ?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z; PDB internal.
inline void CDXGIFactory_SetStereoEnabled(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57A00U)));
    target(self, p0);
}

// RVA 0x57B00; ?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z; PDB internal.
inline void CDXGIAdapter_UnregisterHardwareContentProtectionTeardownStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B00U)));
    target(self, p0);
}

// RVA 0x57B90; ?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z; PDB internal.
inline void CDXGIFactory_UnregisterStereoStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B90U)));
    target(self, p0);
}

// RVA 0x57BF0; ?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_UnregisterStereoStatusWinRTDisplayPropertiesCB(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57BF0U)));
    target(self);
}

// RVA 0x57C30; ?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z; PDB internal.
inline void CDXGIAdapter_UnregisterVideoMemoryBudgetChangeNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57C30U)));
    target(self, p0);
}

// RVA 0x583E8; ?Create@CDXGIIndirectSwapChain@@AEAAXPEBU_SECURITY_ATTRIBUTES@@KPEBGKPEAPEAUIDXGIResource@@PEAX@Z; PDB internal.
inline void CDXGIIndirectSwapChain_Create(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x583E8U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5866C; ?CreateForAdapter@CDXGILightweightDevice@@SAXPEAUIDXGIAdapter@@PEAPEAUIDXGILightweightDevice@@@Z; PDB internal.
inline void CDXGILightweightDevice_CreateForAdapter(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5866CU)));
    target(p0, p1);
}

// RVA 0x58758; ?CreateInstance@?$CComObject@VCDXGILightweightDevice@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGILightweightDevice__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58758U)));
    return target(p0);
}

// RVA 0x589FC; ?DXGICreateLightweightDeviceForAdapter@@YAJPEAUIDXGIAdapter@@PEAPEAUIDXGILightweightDevice@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DXGICreateLightweightDeviceForAdapter(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x589FCU)));
    return target(p0, p1);
}

// RVA 0x58A50; ?FinalConstruct@CDXGIIndirectSwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_FinalConstruct(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58A50U)));
    target(self, p0);
}

// RVA 0x58B48; ?FinalRelease@CDXGIIndirectSwapChain@@QEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58B48U)));
    target(self);
}

// RVA 0x58C30; ?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGILightweightDevice_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58C30U)));
    return target(self);
}

// RVA 0x58CE0; ?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetGlobalMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58CE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x58D00; ?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58D00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x58D1C; ?GetMetaDataInternal@CDXGIIndirectSwapChain@@AEAAJIPEAXPEAI_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetMetaDataInternal(void* self, std::uint32_t p0, void* p1, void* p2, bool p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58D1CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x58DE4; ?InitThunks@CDXGIIndirectSwapChain@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_InitThunks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58DE4U)));
    return target(self);
}

// RVA 0x58F18; ?Open@CDXGIIndirectSwapChain@@AEAAXPEAXKHPEBG0K@Z; PDB internal.
inline void CDXGIIndirectSwapChain_Open(void* self, void* p0, std::uint32_t p1, std::int32_t p2, const void* p3, void* p4, std::uint32_t p5) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::int32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58F18U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x591A0; ?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGILightweightDevice__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x591A0U)));
    return target(self, p0, p1);
}

// RVA 0x591C0; ?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGILightweightDevice__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x591C0U)));
    return target(self);
}

// RVA 0x59230; ?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59230U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x59334; ?SetForOutput@CDXGIIndirectSwapChain@@QEAAJPEAUIDXGIOutput@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetForOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59334U)));
    return target(self, p0, p1);
}

// RVA 0x593E0; ?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetGlobalMetaData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x593E0U)));
    return target(self, p0, p1);
}

// RVA 0x593F0; ?SetMetaData@CDXGIIndirectSwapChain@@QEAAJIPEAX_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetMetaData(void* self, std::uint32_t p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x593F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x594B0; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x594B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x594B0; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x594B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x594B0; ?SetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x594B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x594CC; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory5@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory5__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x594CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x594CC; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___489697e8e60145c9(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x594CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x594CC; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___eda45c36a695d888(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x594CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x597C0; ?StopIndirectDisplaySession@CDXGIIndirectSwapChain@@QEAAXPEAUIDXGIOutput@@PEAUIUnknown@@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_StopIndirectDisplaySession(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x597C0U)));
    target(self, p0, p1);
}

// RVA 0x59840; ?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59840U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5988C; ?LogCreateSwapChainDDAEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChainDWM1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainDDAEvent(void* self, const void* p0, void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5988CU)));
    target(self, p0, p1, p2);
}

// RVA 0x59AB4; ?LogCreateSwapChainForCoreWindowEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCoreWindowEvent(void* self, const void* p0, void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59AB4U)));
    target(self, p0, p1, p2);
}

// RVA 0x5A178; ?CreateDXGI2FactoryImpl@@YAJPEAPEAUIDXGI2PreviewFactory@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGI2FactoryImpl(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A178U)));
    return target(p0);
}

// RVA 0x5A1D0; ?CreateDisplayEnumeration@CDXGI2Factory@@UEAAJIPEAPEAUIDXGI2PreviewDisplayEnumeration@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGI2Factory_CreateDisplayEnumeration(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A1D0U)));
    return target(self, p0, p1);
}

// RVA 0x5A230; ?CreateDisplaySwapChain@CDXGI2Factory@@UEAAJPEAUIUnknown@@PEAUIDXGI2PreviewDisplay@@PEBUDXGI2_PREVIEW_SWAPCHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGI2Factory_CreateDisplaySwapChain(void* self, void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A230U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5A52C; ?CreateInstance@?$CComObject@VCDXGI2Display@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGI2Display__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A52CU)));
    return target(p0);
}

// RVA 0x5A61C; ?CreateInstance@?$CComObject@VCDXGI2Enumeration@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGI2Enumeration__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A61CU)));
    return target(p0);
}

// RVA 0x5A718; ?CreateInstance@?$CComObject@VCDXGI2Factory@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGI2Factory__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A718U)));
    return target(p0);
}

// RVA 0x5A808; ?Disable@CDXGI2Display@@QEAAXXZ; PDB internal.
inline void CDXGI2Display_Disable(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A808U)));
    target(self);
}

// RVA 0x5A894; ?Enable@CDXGI2Display@@QEAAXXZ; PDB internal.
inline void CDXGI2Display_Enable(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A894U)));
    target(self);
}

// RVA 0x5A928; ?FinalConstruct@CDXGI2Enumeration@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGI2Enumeration_FinalConstruct(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A928U)));
    return target(self);
}

// RVA 0x5AA70; ?GetCount@CDXGI2Enumeration@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGI2Enumeration_GetCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AA70U)));
    return target(self);
}

// RVA 0x5AAA0; ?GetItem@CDXGI2Enumeration@@UEAAJIPEAPEAUIDXGI2PreviewDisplay@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGI2Enumeration_GetItem(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AAA0U)));
    return target(self, p0, p1);
}

// RVA 0x5AB50; ?GetPowerState@CDXGI2Display@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGI2Display_GetPowerState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AB50U)));
    return target(self);
}

// RVA 0x5ABE0; ?HmdDisplayControl@@YAJPEAU_D3DKMT_HMD_DISPLAY_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HmdDisplayControl(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ABE0U)));
    return target(p0);
}

// RVA 0x5AE30; ?QueryInterface@?$CComObject@VCDXGI2Display@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGI2Display__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE30U)));
    return target(self, p0, p1);
}

// RVA 0x5AE50; ?QueryInterface@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGI2Enumeration__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE50U)));
    return target(self, p0, p1);
}

// RVA 0x5AE70; ?QueryInterface@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGI2Factory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE70U)));
    return target(self, p0, p1);
}

// RVA 0x5AE90; ?Release@?$CComObject@VCDXGI2Display@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGI2Display__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE90U)));
    return target(self);
}

// RVA 0x5AF00; ?Release@?$CComObject@VCDXGI2Enumeration@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGI2Enumeration__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AF00U)));
    return target(self);
}

// RVA 0x5AF00; ?Release@?$CComObject@VCDXGI2Factory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGI2Factory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AF00U)));
    return target(self);
}

// RVA 0x5AF70; ?UpdateModeAndSource@CDXGI2Display@@QEAAXXZ; PDB internal.
inline void CDXGI2Display_UpdateModeAndSource(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AF70U)));
    target(self);
}

// RVA 0x5B0D0; ?WaitForVBlank@CDXGI2Display@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGI2Display_WaitForVBlank(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B0D0U)));
    return target(self);
}

// RVA 0x5B474; ?CreateProxyWindow@ProxyWindow@@QEAAXAEBUtagRECT@@@Z; PDB internal.
inline void ProxyWindow_CreateProxyWindow(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B474U)));
    target(self, p0);
}

// RVA 0x5B508; ?CreateProxyWindowImpl@ProxyWindow@@AEAAXAEBUtagRECT@@@Z; PDB internal.
inline void ProxyWindow_CreateProxyWindowImpl(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B508U)));
    target(self, p0);
}

// RVA 0x5B670; ?InitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__InitThread(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B670U)));
    return target(self);
}

// RVA 0x5B770; ?ShouldExitThread@ProxyWindow@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ProxyWindow_ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B770U)));
    return target(self);
}

// RVA 0x5B780; ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@KAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__WorkerThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B780U)));
    return target(p0);
}

// RVA 0x5B780; ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@KAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__WorkerThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B780U)));
    return target(p0);
}

// RVA 0x5B84C; ?GetUnderlyingHwnd@@YAPEAUHWND__@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline void* global_GetUnderlyingHwnd(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B84CU)));
    return target(p0);
}

// RVA 0x5B9D4; ?RegDWORD@@YA_NPEAUHKEY__@@PEBDPEAK@Z; PDB internal.
[[nodiscard]] inline bool global_RegDWORD(void* p0, const void* p1, void* p2) {
    using Fn = bool (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B9D4U)));
    return target(p0, p1, p2);
}

} // namespace windissect_calls
